use plist::{Dictionary, Value};
use std::collections::BTreeSet;

mod usb;

type Result<T> = std::result::Result<T, &'static str>;

struct Snapshot {
    state: Value,
    metrics: Dictionary,
    inventory: Vec<Value>,
}

fn field<'a>(item: &'a Value, key: &str) -> Option<&'a Value> {
    item.as_dictionary()?.get(key)
}

fn text<'a>(item: &'a Value, key: &str) -> Option<&'a str> {
    field(item, key)?.as_string().filter(|s| !s.is_empty())
}

#[derive(Default)]
struct Counts<'a> {
    apps: Vec<&'a str>,
    folders: usize,
    folder_pages: usize,
    widgets: Vec<&'a Value>,
    stacks: usize,
    selected: usize,
    clips: usize,
    unknown: Vec<&'a Value>,
}

impl<'a> Counts<'a> {
    fn scan(&mut self, items: &'a [Value], in_folder: bool) -> Result<()> {
        for item in items {
            let kind = text(item, "iconType");
            let lists = field(item, "iconLists").and_then(Value::as_array);
            if field(item, "gridSize").is_some()
                || text(item, "elementType") == Some("widget")
                || field(item, "elements").is_some()
            {
                self.widgets.push(item);
                if field(item, "elements")
                    .and_then(Value::as_array)
                    .is_some_and(|v| v.len() > 1)
                {
                    self.stacks += 1;
                }
                if text(item, "userSelectedElementIdentifier").is_some() {
                    self.selected += 1;
                }
            } else if text(item, "listType") == Some("folder")
                || lists.is_some_and(|v| !v.is_empty())
            {
                if in_folder {
                    return Err("Unexpected nested folder");
                }
                self.folders += 1;
                for page in lists.ok_or("Invalid folder contents")? {
                    self.folder_pages += 1;
                    self.scan(page.as_array().ok_or("Invalid folder page")?, true)?;
                }
            } else if kind == Some("webClip") || field(item, "webClipURL").is_some() {
                self.clips += 1;
            } else if let Some(id) = text(item, "bundleIdentifier") {
                self.apps.push(id);
            } else {
                self.unknown.push(item);
            }
        }
        Ok(())
    }
}

impl Snapshot {
    fn report_layout(&self) -> Result<Counts<'_>> {
        let metric = |key| match self.metrics.get(key) {
            Some(Value::Integer(n)) => n.to_string(),
            Some(Value::Real(n)) => n.to_string(),
            _ => "?".into(),
        };
        println!(
            "grid={}x{} dock_limit={} folder_grid={}x{}",
            metric("homeScreenIconColumns"),
            metric("homeScreenIconRows"),
            metric("homeScreenIconDockMaxCount"),
            metric("homeScreenIconFolderColumns"),
            metric("homeScreenIconFolderRows")
        );
        let lists = self
            .state
            .as_array()
            .ok_or("Expected format 2 icon lists")?;
        if lists.len() < 2 {
            return Err("Missing dock or Home Screen pages");
        }
        let mut counts = Counts::default();
        let mut sizes = Vec::new();
        for (index, list) in lists.iter().enumerate() {
            let items = list.as_array().ok_or("Invalid dock or page")?;
            sizes.push(items.len());
            let (folders, widgets) = (counts.folders, counts.widgets.len());
            counts.scan(items, false)?;
            if index > 0 {
                println!(
                    "page={index} folders={} widgets={}",
                    counts.folders - folders,
                    counts.widgets.len() - widgets
                );
            }
        }
        println!("dock={} pages={:?}", sizes[0], &sizes[1..]);
        let sized = |size| {
            counts
                .widgets
                .iter()
                .filter(|w| text(w, "gridSize") == Some(size))
                .count()
        };
        println!(
            "small={} medium={} large={} selection_ids={}",
            sized("small"),
            sized("medium"),
            sized("large"),
            counts.selected
        );
        Ok(counts)
    }

    fn report_and_sample(&self) -> Result<Vec<&str>> {
        let counts = self.report_layout()?;
        let mut placed: BTreeSet<_> = counts.apps.iter().copied().collect();
        println!(
            "bundle_entries={} distinct={} folders={} folder_pages={}",
            counts.apps.len(),
            placed.len(),
            counts.folders,
            counts.folder_pages
        );
        let mut inventory = BTreeSet::new();
        let mut placeholders = BTreeSet::new();
        let (mut hidden, mut categories) = (0, 0);
        for app in &self.inventory {
            let id = text(app, "CFBundleIdentifier").ok_or("Missing inventory identifier")?;
            inventory.insert(id);
            if field(app, "SBAppTags")
                .and_then(Value::as_array)
                .is_some_and(|tags| tags.iter().any(|tag| tag.as_string() == Some("hidden")))
            {
                hidden += 1;
            }
            if ["IsPlaceholder", "IsDemotedApp"]
                .iter()
                .any(|k| field(app, k).and_then(Value::as_boolean) == Some(true))
            {
                placeholders.insert(id);
            }
            categories += usize::from(text(app, "LSApplicationCategoryType").is_some());
        }
        let matched: Vec<_> = counts
            .unknown
            .iter()
            .filter_map(|v| text(v, "displayIdentifier"))
            .filter(|id| inventory.contains(id))
            .collect();
        println!(
            "widgets={} stacks={} web_clips={} unknown={}",
            counts.widgets.len(),
            counts.stacks,
            counts.clips,
            counts.unknown.len() - matched.len()
        );
        println!(
            "display_only_matches={} placeholder_matches={}",
            matched.len(),
            matched
                .iter()
                .filter(|id| placeholders.contains(**id))
                .count()
        );
        let mut sample: Vec<_> = placed.iter().take(6).copied().collect();
        sample.extend(matched.first().copied());
        placed.extend(matched);
        println!(
            "inventory={} absent_from_layout={} absent_from_inventory={}",
            inventory.len(),
            inventory.difference(&placed).count(),
            placed.difference(&inventory).count()
        );
        println!(
            "hidden_tag={hidden} placeholder={} category_field={categories}",
            placeholders.len()
        );
        Ok(sample)
    }
}

#[tokio::main(flavor = "current_thread")]
async fn main() -> Result<()> {
    match std::env::args_os().skip(1).collect::<Vec<_>>().as_slice() {
        [] => {
            println!("Synthetic fixture (offline)");
            let data =
                Value::from_reader_xml(&include_bytes!("../../../tests/fixtures/phone.plist")[..])
                    .map_err(|_| "Invalid fixture")?;
            let mut data = data.into_dictionary().ok_or("Invalid fixture root")?;
            Snapshot {
                state: data.remove("iconState").ok_or("Missing fixture layout")?,
                metrics: data
                    .remove("metrics")
                    .and_then(Value::into_dictionary)
                    .ok_or("Missing metrics")?,
                inventory: data
                    .remove("inventory")
                    .and_then(Value::into_array)
                    .ok_or("Missing inventory")?,
            }
            .report_and_sample()?;
            Ok(())
        }
        [arg] if arg == "--usb" => usb::probe().await,
        _ => Err("Usage: probe [--usb]"),
    }
}
