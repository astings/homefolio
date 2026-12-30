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

/// What one request came to.
enum Answer {
    /// A lookup response: the genre of each asked identifier, "" where Apple lists none.
    Genres(BTreeMap<String, String>),
    /// An answer that is no lookup response. Apple sends one, with HTTP 400, for a country
    /// that is no storefront.
    Refused,
    /// The request did not complete: no network, a timeout, a response over the size cap.
    Failed,
}

/// Ask Apple's public lookup for the genres of `ids`, 50 at a time, one request after the
/// other. Blocks. Returns what arrived and whether every request was answered. A request
/// carries the identifiers and a storefront country, the Mac's or "us", and nothing else.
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
    lookup(ids, &country, |batch, country| {
        match request(batch, country).output() {
            // Without --fail an HTTP error exits 0 too, and its body is no lookup response.
            Ok(output) if output.status.success() => {
                parse(&String::from_utf8_lossy(&output.stdout), batch)
                    .map_or(Answer::Refused, Answer::Genres)
            }
            _ => Answer::Failed,
        }
    })
}

// The batches, the retry and the second pass, over any function that makes one request.
fn lookup(
    ids: &[String],
    country: &str,
    mut ask: impl FnMut(&[String], &str) -> Answer,
) -> (BTreeMap<String, String>, bool) {
    let ids: Vec<_> = ids.iter().filter(|id| sendable(id)).cloned().collect();
    let mut country = country;
    let mut genres = BTreeMap::new();
    // Identifiers that a store other than the US one did not know.
    let mut misses = Vec::new();
    let mut complete = true;
    for batch in ids.chunks(BATCH) {
        let mut answer = ask(batch, country);
        // Apple refuses a country that is no storefront, so a refusal is asked once more
        // with "us", which the later requests keep. A failed request is not asked again.
        if matches!(answer, Answer::Refused) && country != "us" {
            country = "us";
            answer = ask(batch, country);
        }
        let Answer::Genres(found) = answer else {
            complete = false;
            break;
        };
        if country != "us" {
            let unknown = found.iter().filter(|(_, genre)| genre.is_empty());
            misses.extend(unknown.map(|(id, _)| id.clone()));
        }
        genres.extend(found);
    }
    // An app sold only in the US store is unknown elsewhere, so the misses are asked there.
    let mut unasked = misses.as_slice();
    while complete && !unasked.is_empty() {
        let (batch, rest) = unasked.split_at(BATCH.min(unasked.len()));
        match ask(batch, "us") {
            Answer::Genres(found) => {
                genres.extend(found);
                unasked = rest;
            }
            _ => complete = false,
        }
    }
    // A miss the US store was not asked about is left out, so the next lookup asks it again.
    // ponytail: a miss in both stores is kept as "" until genres.plist is deleted or the user
    // types a category. Date the entries and ask again after a while if stale misses matter.
    for id in unasked {
        genres.remove(id);
    }
    (genres, complete)
}

// One request. Separate arguments, no shell and no curl configuration file. Each value
// follows its own `name=`, so curl reads none of it as an option or a file.
fn request(batch: &[String], country: &str) -> Command {
    let mut curl = Command::new("/usr/bin/curl");
    curl.args(["-q", "-sS", "--max-time", "20", "--proto", "=https"])
        .args(["--max-filesize", "4000000"])
        .args(["--get", "https://itunes.apple.com/lookup"])
        .args(["--data-urlencode", &format!("bundleId={}", batch.join(","))])
        .args(["--data-urlencode", &format!("country={country}")]);
    curl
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

    fn apps(count: usize) -> Vec<String> {
        (0..count).map(|n| format!("example.app{n:03}")).collect()
    }

    // A lookup response for `batch` from a store that knows `known`.
    fn answer(batch: &[String], known: &[(&str, &str)]) -> Answer {
        let genre = |id: &String| known.iter().find(|(app, _)| app == id).map_or("", |k| k.1);
        let genres = batch.iter().map(|id| (id.clone(), genre(id).to_owned()));
        Answer::Genres(genres.collect())
    }

    type Calls = Vec<(Vec<String>, String)>;

    // Run a lookup against `store` and return its result with every request it made.
    fn run(
        ids: &[String],
        country: &str,
        mut store: impl FnMut(usize, &[String], &str) -> Answer,
    ) -> ((BTreeMap<String, String>, bool), Calls) {
        let mut calls = Calls::new();
        let result = lookup(ids, country, |batch, country| {
            calls.push((batch.to_vec(), country.to_owned()));
            store(calls.len() - 1, batch, country)
        });
        (result, calls)
    }

    #[test]
    fn a_refusal_is_asked_once_more_with_us_and_a_failure_never() {
        let ids = apps(60);
        let (first, second) = ids.split_at(BATCH);
        let all: Vec<_> = ids.iter().map(|id| (id.as_str(), "Games")).collect();

        // The country is no storefront: the batch is asked again with "us", which stays.
        let ((genres, complete), calls) = run(&ids, "xx", |_, batch, country| match country {
            "us" => answer(batch, &all),
            _ => Answer::Refused,
        });
        let expected = [(first, "xx"), (first, "us"), (second, "us")]
            .map(|(batch, country)| (batch.to_vec(), country.to_owned()));
        assert_eq!(calls, expected);
        assert!(complete);
        assert_eq!(genres.len(), 60);
        assert!(genres.values().all(|genre| genre == "Games"));

        // "us" refused has nothing else to try.
        let ((genres, complete), calls) = run(&ids, "us", |_, _, _| Answer::Refused);
        assert_eq!(calls, [(first.to_vec(), "us".to_owned())]);
        assert!(genres.is_empty() && !complete);
        // Refused with "us" as well: two requests, then it stops.
        let (_, calls) = run(&ids, "xx", |_, _, _| Answer::Refused);
        assert_eq!(calls.len(), 2);

        // A request that could not complete is not sent again, whatever the country.
        for country in ["fr", "us"] {
            let ((genres, complete), calls) = run(&ids, country, |_, _, _| Answer::Failed);
            assert_eq!(calls, [(first.to_vec(), country.to_owned())]);
            assert!(genres.is_empty() && !complete);
        }
        // What arrived before the failure is kept.
        let ((genres, complete), calls) = run(&ids, "us", |n, batch, _| match n {
            0 => answer(batch, &all),
            _ => Answer::Failed,
        });
        assert_eq!(calls.len(), 2);
        assert!(!complete);
        assert!(genres.keys().eq(first));
    }

    #[test]
    fn apps_unknown_in_the_mac_store_are_asked_once_more_in_the_us_store() {
        let ids = apps(3);
        let [a, b, c] = [0, 1, 2].map(|n| ids[n].as_str());
        let stores = |_, batch: &[String], country: &str| match country {
            "fr" => answer(batch, &[(a, "Games")]),
            _ => answer(batch, &[(b, "News")]),
        };
        let ((genres, complete), calls) = run(&ids, "fr", stores);
        let misses = ids[1..].to_vec();
        assert_eq!(
            calls,
            [(ids.clone(), "fr".to_owned()), (misses, "us".to_owned())]
        );
        assert!(complete);
        let found = [(a, "Games"), (b, "News"), (c, "")];
        assert!(
            genres
                .iter()
                .map(|(id, genre)| (id.as_str(), genre.as_str()))
                .eq(found)
        );
        // The US store is asked once: a miss there has no second pass.
        let ((genres, complete), calls) = run(&ids, "us", stores);
        assert_eq!(calls, [(ids.clone(), "us".to_owned())]);
        assert!(complete);
        assert_eq!(genres[a], "");

        // The misses go in batches too. When the second pass cannot complete, the misses it
        // did not ask are left out, so they are asked next time.
        let ids = apps(120);
        let ((genres, complete), calls) = run(&ids, "fr", |_, batch, _| answer(batch, &[]));
        let sizes: Vec<_> = calls.iter().map(|(batch, _)| batch.len()).collect();
        assert_eq!(sizes, [50, 50, 20, 50, 50, 20]);
        assert!(calls[..3].iter().all(|(_, country)| country == "fr"));
        assert!(calls[3..].iter().all(|(_, country)| country == "us"));
        assert!(complete);
        assert_eq!(genres.len(), 120);
        for stop in [Answer::Failed, Answer::Refused] {
            let mut stop = Some(stop);
            let ((genres, complete), calls) = run(&ids, "fr", |n, batch, _| match n {
                4 => stop.take().unwrap(),
                _ => answer(batch, &[]),
            });
            assert_eq!(calls.len(), 5);
            assert!(!complete);
            assert!(genres.keys().eq(&ids[..50]));
        }
        // A first pass that fails leaves out the misses of its earlier batches as well.
        let known = [(ids[0].as_str(), "Games")];
        let ((genres, complete), calls) = run(&ids, "fr", |n, batch, _| match n {
            0 => answer(batch, &known),
            _ => Answer::Failed,
        });
        assert_eq!(calls.len(), 2);
        assert!(!complete);
        assert!(genres.keys().eq(&ids[..1]));
    }

    #[test]
    fn a_request_carries_only_sendable_identifiers_and_the_country() {
        let mut ids = apps(51);
        ids.splice(
            1..1,
            ["example notes", "", "example.notes&country=us", "-o"].map(String::from),
        );
        let ((genres, _), calls) = run(&ids, "fr", |_, batch, _| answer(batch, &[]));
        for (batch, country) in &calls {
            assert!((1..=BATCH).contains(&batch.len()));
            assert!(batch.iter().all(|id| sendable(id) && ids.contains(id)));
            assert!(["fr", "us"].contains(&country.as_str()));
        }
        // "-o" is plain enough to send. It follows `bundleId=`, so curl reads no option.
        assert_eq!(genres.len(), 52);

        let batch = ["example.notes", "-o"].map(String::from);
        let curl = request(&batch, "fr");
        assert_eq!(curl.get_program(), "/usr/bin/curl");
        let args: Vec<_> = curl.get_args().map(|arg| arg.to_str().unwrap()).collect();
        let expected = [
            "-q",
            "-sS",
            "--max-time",
            "20",
            "--proto",
            "=https",
            "--max-filesize",
            "4000000",
            "--get",
            "https://itunes.apple.com/lookup",
            "--data-urlencode",
            "bundleId=example.notes,-o",
            "--data-urlencode",
            "country=fr",
        ];
        assert_eq!(args, expected);
    }

    #[test]
    #[should_panic(expected = "tests must not reach the network")]
    fn a_lookup_stops_before_any_process_in_a_test() {
        fetch(&["example.notes".into()]);
    }
}
