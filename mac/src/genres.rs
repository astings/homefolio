//! App Store genres by bundle identifier, asked from Apple's public lookup on request only.

use serde_json::Value;
use std::{collections::BTreeMap, process::Command};

// Identifiers per request. A response is about 10 KB per app.
const BATCH: usize = 50;

// Called before any process starts. A test build stops here instead.
fn network_guard() {
    #[cfg(test)]
    panic!("tests must not reach the network");
}

/// The storefront country of a macOS locale such as "en_FR" or "fr_FR@currency=EUR": the two
/// letters after the underscore, in lowercase. "us" when there are none.
pub(crate) fn region(locale: &str) -> String {
    let code = locale.split_once('_').map_or("", |(_, rest)| rest);
    let code = code
        .split(|c: char| !c.is_ascii_alphanumeric())
        .next()
        .unwrap_or_default();
    if code.len() == 2 && code.bytes().all(|b| b.is_ascii_alphabetic()) {
        code.to_ascii_lowercase()
    } else {
        "us".into()
    }
}

/// Whether a bundle identifier may go into a request: 1 to 155 ASCII letters, digits, `.`,
/// `-` and `_`. Nothing else is ever sent.
pub(crate) fn sendable(id: &str) -> bool {
    (1..=155).contains(&id.len())
        && id
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'-' | b'_'))
}

/// The genre of each asked identifier in a lookup response, "" where Apple lists none.
/// `None` when the text is not a lookup response.
pub(crate) fn parse(json: &str, asked: &[String]) -> Option<BTreeMap<String, String>> {
    let root: Value = serde_json::from_str(json).ok()?;
    let results = root.as_object()?.get("results")?.as_array()?;
    let mut genres: BTreeMap<_, _> = asked.iter().map(|id| (id.clone(), String::new())).collect();
    for result in results {
        let text = |key| result.get(key).and_then(Value::as_str);
        let (Some(id), Some(genre)) = (text("bundleId"), text("primaryGenreName")) else {
            continue;
        };
        if let Some(found) = genres.get_mut(id)
            && found.is_empty()
        {
            let genre: String = genre.chars().filter(|c| !c.is_control()).collect();
            let genre: String = genre.trim().chars().take(32).collect();
            *found = genre.trim_end().to_owned();
        }
    }
    Some(genres)
}

/// Ask Apple's public lookup for the genres of `ids`, 50 at a time, one request after the
/// other. Blocks. Returns what arrived and whether every request was answered. A request
/// carries the identifiers and the Mac's storefront country, and nothing else.
pub(crate) fn fetch(ids: &[String]) -> (BTreeMap<String, String>, bool) {
    network_guard();
    let country = Command::new("/usr/bin/defaults")
        .args(["read", "-g", "AppleLocale"])
        .output()
        .ok()
        .filter(|output| output.status.success())
        .map_or_else(
            || "us".into(),
            |output| region(&String::from_utf8_lossy(&output.stdout)),
        );
    let ids: Vec<_> = ids.iter().filter(|id| sendable(id)).cloned().collect();
    let mut country = country.as_str();
    let mut genres = BTreeMap::new();
    for batch in ids.chunks(BATCH) {
        // Apple refuses a country that is no storefront, so a refusal is asked once more
        // with "us", which the later requests keep.
        let answer = ask(batch, country).or_else(|| {
            (country != "us").then(|| country = "us");
            ask(batch, country)
        });
        match answer {
            Some(found) => genres.extend(found),
            None => return (genres, false),
        }
    }
    (genres, true)
}

// One request. Separate arguments, no shell. Each value follows its own `name=`, so curl
// reads none of it as an option or a file.
fn ask(batch: &[String], country: &str) -> Option<BTreeMap<String, String>> {
    let output = Command::new("/usr/bin/curl")
        .args(["-sS", "--fail", "--max-time", "20", "--proto", "=https"])
        .args(["--get", "https://itunes.apple.com/lookup"])
        .args(["--data-urlencode", &format!("bundleId={}", batch.join(","))])
        .args(["--data-urlencode", &format!("country={country}")])
        .output()
        .ok()
        .filter(|output| output.status.success())?;
    parse(&String::from_utf8_lossy(&output.stdout), batch)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn region_is_the_country_of_the_mac_locale() {
        for (locale, country) in [
            ("en_FR", "fr"),
            ("fr_FR@currency=EUR", "fr"),
            ("zh-Hans_CN", "cn"),
            ("en_US_POSIX", "us"),
            ("en_GB\n", "gb"),
            ("en_001", "us"),
            ("en_FRA", "us"),
            ("en_É1", "us"),
            ("en", "us"),
            ("", "us"),
        ] {
            assert_eq!(region(locale), country, "{locale:?}");
        }
    }

    #[test]
    fn parse_answers_each_asked_identifier_and_nothing_else() {
        let asked = [
            "example.notes",
            "example.settings",
            "example.long",
            "example.blank",
        ]
        .map(String::from);
        let json = r#"{"resultCount": 6, "results": [
            {"bundleId": "example.notes", "primaryGenreName": " Productivity\n", "trackName": "Notes"},
            {"bundleId": "example.other", "primaryGenreName": "Games"},
            {"bundleId": "example.long", "primaryGenreName": "A\u0007 genre name that runs well past the cap"},
            {"bundleId": "example.blank", "primaryGenreName": " \t "},
            {"bundleId": "EXAMPLE.SETTINGS", "primaryGenreName": "Utilities"},
            {"bundleId": "example.notes", "primaryGenreName": "Second"},
            {"primaryGenreName": "Music"},
            "noise"
        ]}"#;
        let genres = parse(json, &asked).unwrap();
        let expected = [
            ("example.blank", ""),
            ("example.long", "A genre name that runs well past"),
            ("example.notes", "Productivity"),
            ("example.settings", ""),
        ];
        assert!(
            genres
                .iter()
                .map(|(id, genre)| (id.as_str(), genre.as_str()))
                .eq(expected)
        );
        assert_eq!(genres["example.long"].chars().count(), 32);

        let none = parse(r#"{"resultCount": 0, "results": []}"#, &asked).unwrap();
        assert_eq!(none.len(), 4);
        assert!(none.values().all(String::is_empty));
        for bad in [
            "",
            "<html>",
            "[]",
            r#"{"resultCount": 0}"#,
            r#"{"results": 3}"#,
        ] {
            assert_eq!(parse(bad, &asked), None, "{bad}");
        }
    }

    #[test]
    fn only_plain_identifiers_are_sendable() {
        let longest = "a".repeat(155);
        for id in ["example.notes", "Example-App_2.beta", "a", &longest] {
            assert!(sendable(id), "{id}");
        }
        let long = "a".repeat(156);
        for id in [
            "",
            &long,
            "example notes",
            "example,notes",
            "example.notes&country=us",
            "example/notes",
            "exämple.notes",
            "@example",
            "example\n",
        ] {
            assert!(!sendable(id), "{id:?}");
        }
    }

    #[test]
    #[should_panic(expected = "tests must not reach the network")]
    fn a_lookup_stops_before_any_process_in_a_test() {
        fetch(&["example.notes".into()]);
    }
}
