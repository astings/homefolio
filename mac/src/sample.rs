use super::{Editor, art};
use gpui::Context;
use homefolio::{Draft, Snapshot};
use plist::{Dictionary, Value};
use std::time::Duration;

pub fn load() -> Draft {
    let mut fixture =
        Value::from_reader_xml(&include_bytes!("../../tests/fixtures/phone.plist")[..])
            .expect("bundled phone fixture");
    let source = fixture.as_dictionary_mut().unwrap();
    // Extra invented placements make full and distant pages reproducible without a phone.
    for (page, names) in [
        "Camera Music Journal Weather Pulse Clock Photos Podcasts",
        "Mail Notes Studio Compass Books Files Messages Focus",
        "Sketch Ink Canvas Palette Contrast Serif Print Type Shapes Frame Scene Brush",
        "Trail Atlas Camps Tide Summit Lookout Forest River Ocean Ridge Trailhead Sunrise Sail Rain Peaks Bridge Nature Garden Flare Walk Beach Islands Cave Timber",
        "Vault Archive Inbox Receipts Budget Ledger Lists Timer",
        "Tune Strings Chords Piano Sound Mixer Beats Tempo Radio Vinyl",
        "Bistro Tea Recipe Bakery Pantry Market Picnic Coffee Dinner",
        "Orbit Stars Constellations Moon Telescope Solar Sky Lantern",
    ].iter().enumerate() {
        let pages = source.get_mut("iconState").unwrap().as_array_mut().unwrap();
        if pages.len() == page + 1 {
            pages.push(Value::Array(Vec::new()));
        }
        let mut inventory = Vec::new();
        for name in names.split_whitespace() {
            let bundle = format!("example.{}", name.to_lowercase());
            let mut item = Dictionary::new();
            item.insert("bundleIdentifier".into(), bundle.clone().into());
            item.insert("displayName".into(), name.into());
            pages[page + 1].as_array_mut().unwrap().push(item.into());
            let mut app = Dictionary::new();
            app.insert("CFBundleIdentifier".into(), bundle.into());
            inventory.push(Value::Dictionary(app));
        }
        if let Some(name) = match page {
            2 => Some("Design"),
            4 => Some("Business"),
            5 => Some("Entertainment"),
            _ => None,
        } {
            let items = pages[page+1].as_array_mut().unwrap();
            let children = items.split_off(items.len()-2);
            let mut folder = Dictionary::new();
            folder.insert("listType".into(),"folder".into());
            folder.insert("displayName".into(),name.into());
            folder.insert("iconLists".into(),Value::Array(vec![Value::Array(children)]));
            items.push(folder.into());
        }
        source.get_mut("inventory").unwrap().as_array_mut().unwrap().extend(inventory);
    }
    // Installed apps with no icon yet. They start in the App Library.
    let mut names =
        std::collections::BTreeMap::from([("example.unplaced".to_owned(), "Parcel".to_owned())]);
    for name in "Harbor Ledger Quill Relay Voyage Meadow Kite".split_whitespace() {
        let bundle = format!("example.{}", name.to_lowercase());
        let mut app = Dictionary::new();
        app.insert("CFBundleIdentifier".into(), bundle.clone().into());
        source
            .get_mut("inventory")
            .unwrap()
            .as_array_mut()
            .unwrap()
            .push(app.into());
        names.insert(bundle, name.to_owned());
    }
    Draft::new(Snapshot::parse_named(fixture, &names).expect("valid demo"))
}

/// An invented phone for tests: an empty dock, then one list of records per page.
#[cfg(test)]
pub fn phone(columns: u8, rows: u8, pages: Vec<Vec<Value>>) -> Draft {
    let metrics = [
        ("homeScreenIconColumns", columns),
        ("homeScreenIconRows", rows),
        ("homeScreenIconDockMaxCount", 4),
        ("homeScreenIconFolderColumns", 3),
        ("homeScreenIconFolderRows", 3),
    ]
    .map(|(key, size)| (key, Value::from(u64::from(size))));
    let mut lists = vec![Value::Array(Vec::new())];
    lists.extend(pages.into_iter().map(Value::Array));
    let source = Dictionary::from_iter([
        ("metrics", Value::Dictionary(Dictionary::from_iter(metrics))),
        ("iconState", Value::Array(lists)),
        ("inventory", Value::Array(Vec::new())),
    ]);
    Draft::new(Snapshot::parse(source.into()).expect("valid test phone"))
}

/// A record named `name` for `phone`: an app under "bundleIdentifier", a protected
/// display-only record under "displayIdentifier".
#[cfg(test)]
pub fn record(key: &str, name: &str) -> Value {
    Dictionary::from_iter([
        (key, format!("example.{}", name.to_lowercase())),
        ("displayName", name.to_owned()),
    ])
    .into()
}

/// One page: Alpha, Bravo, a protected record, Charlie, Delta.
#[cfg(test)]
pub fn protected_page() -> Draft {
    let app = |name| record("bundleIdentifier", name);
    let fixed = record("displayIdentifier", "Fixed");
    let page = vec![
        app("Alpha"),
        app("Bravo"),
        fixed,
        app("Charlie"),
        app("Delta"),
    ];
    phone(4, 6, vec![page])
}

#[cfg(test)]
pub fn folder(name: &str, apps: Vec<Value>) -> Value {
    Dictionary::from_iter([
        ("listType", Value::from("folder")),
        ("displayName", name.into()),
        ("iconLists", Value::Array(vec![Value::Array(apps)])),
    ])
    .into()
}

pub fn load_icons(cx: &mut Context<Editor>) {
    cx.spawn(async move |this, cx| {
        loop {
            cx.background_executor()
                .timer(Duration::from_millis(85))
                .await;
            let loaded = this.update(cx, |editor, cx| {
                if editor.connection.live() {
                    return false;
                }
                let next = editor
                    .visible()
                    .into_iter()
                    .chain(editor.draft.layout().values().flatten().copied())
                    .find(|id| {
                        !id.is_gap()
                            && !editor.icons.contains_key(id)
                            && (editor.draft.snapshot().movable(*id)
                                || editor.name(*id) == "Timetable")
                            && !editor.is_folder(*id)
                            && editor.name(*id) != "Lantern"
                    });
                let Some(id) = next else { return false };
                let image = art::icon(editor.name(id));
                editor.icons.insert(id, image);
                cx.notify();
                true
            });
            if !matches!(loaded, Ok(true)) {
                break;
            }
        }
    })
    .detach();
}
