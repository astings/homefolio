use crate::{Error, Layout, List, PlacementId, Position};
use plist::{Dictionary, Value};

/// Original decoded data and placement identities. Inventory entries never create placements.
pub struct Snapshot {
    source: Value,
    pub(super) original: Layout,
    items: Vec<Placement>,
    limits: Limits,
}

struct Placement {
    original: Position,
    kind: Kind,
}

#[derive(Clone, Copy)]
enum Kind {
    App,
    Folder,
    Widget(usize, usize),
    Fixed,
}

impl Snapshot {
    /// Parse the combined metrics, iconState and inventory from the offline fixture.
    pub fn parse(source: Value) -> Result<Self, Error> {
        let root = source.as_dictionary().ok_or(Error::InvalidField("root"))?;
        let limits = Limits::parse(root)?;
        array(root, "inventory")?;
        let lists = array(root, "iconState")?;
        if lists.len() < 2 {
            return Err(Error::InvalidField("iconState"));
        }
        let mut original = Layout::new();
        let mut items = Vec::new();
        for (index, list) in lists.iter().enumerate() {
            read_list(top_level(index), list, &mut original, &mut items)?;
        }
        let snapshot = Self {
            source,
            original,
            items,
            limits,
        };
        snapshot.validate(&snapshot.original)?;
        Ok(snapshot)
    }

    pub fn source(&self) -> &Value {
        &self.source
    }

    pub(super) fn original_position(&self, id: PlacementId) -> Position {
        self.items[id.0].original
    }

    /// The complete original record, including any unknown keys and original folder contents.
    pub fn record(&self, id: PlacementId) -> Option<&Value> {
        let position = self.items.get(id.0)?.original;
        let lists = self.source.as_dictionary()?["iconState"].as_array()?;
        let list = match position.list {
            List::Dock => &lists[0],
            List::Page(page) => &lists[page + 1],
            List::Folder(folder, page) => {
                &self.record(folder)?.as_dictionary()?["iconLists"].as_array()?[page]
            }
        };
        list.as_array()?.get(position.index)
    }

    /// Verify a complete proposal against this snapshot before committing any changes.
    pub fn validate(&self, layout: &Layout) -> Result<(), Error> {
        for &list in self.original.keys() {
            if !layout.contains_key(&list) {
                return Err(Error::InvalidList(list));
            }
        }
        let mut seen = vec![false; self.items.len()];
        for (&list, ids) in layout {
            if !self.original.contains_key(&list) {
                return Err(Error::InvalidList(list));
            }
            for (index, &id) in ids.iter().enumerate() {
                let item = self.items.get(id.0).ok_or(Error::Unknown(id))?;
                if seen[id.0] {
                    return Err(Error::Duplicate(id));
                }
                seen[id.0] = true;
                if matches!(item.kind, Kind::Folder) {
                    if matches!(list, List::Folder(..)) {
                        return Err(Error::NestedFolder(id));
                    }
                    if !layout.iter().any(|(key, children)| {
                        matches!(key, List::Folder(parent, _) if *parent == id)
                            && !children.is_empty()
                    }) {
                        return Err(Error::EmptyFolder(id));
                    }
                } else if matches!(item.kind, Kind::Fixed | Kind::Widget(..))
                    && item.original != (Position { list, index })
                {
                    return Err(Error::Fixed(id));
                }
            }
            let fits = match list {
                List::Dock => ids.len() <= self.limits.dock,
                List::Folder(..) => ids.len() <= self.limits.folder,
                List::Page(_) => self
                    .limits
                    .page_fits(ids.iter().map(|id| self.items[id.0].kind)),
            };
            if !fits {
                return Err(Error::Overflow(list));
            }
        }
        if let Some(index) = seen.iter().position(|&present| !present) {
            return Err(Error::Missing(PlacementId(index)));
        }
        Ok(())
    }

    pub(super) fn materialize(&self, layout: &Layout) -> Value {
        let mut result = self.source.clone();
        let lists = result.as_dictionary_mut().unwrap()["iconState"]
            .as_array_mut()
            .unwrap();
        for (index, list) in lists.iter_mut().enumerate() {
            *list = self.render_list(layout, top_level(index));
        }
        result
    }

    fn render_list(&self, layout: &Layout, list: List) -> Value {
        let mut values = Vec::new();
        for &id in &layout[&list] {
            let mut item = self.record(id).unwrap().clone();
            if matches!(self.items[id.0].kind, Kind::Folder) {
                let pages = item.as_dictionary_mut().unwrap()["iconLists"]
                    .as_array_mut()
                    .unwrap();
                for (page, children) in pages.iter_mut().enumerate() {
                    *children = self.render_list(layout, List::Folder(id, page));
                }
            }
            values.push(item);
        }
        Value::Array(values)
    }
}

fn top_level(index: usize) -> List {
    if index == 0 {
        List::Dock
    } else {
        List::Page(index - 1)
    }
}

fn array<'a>(dict: &'a Dictionary, key: &'static str) -> Result<&'a [Value], Error> {
    dict.get(key)
        .and_then(Value::as_array)
        .map(Vec::as_slice)
        .ok_or(Error::InvalidField(key))
}

fn read_list(
    list: List,
    raw: &Value,
    layout: &mut Layout,
    items: &mut Vec<Placement>,
) -> Result<(), Error> {
    let mut ids = Vec::new();
    let raw = raw.as_array().ok_or(Error::InvalidList(list))?;
    for (index, item) in raw.iter().enumerate() {
        let pos = Position { list, index };
        let record = item.as_dictionary().ok_or(Error::InvalidPosition(pos))?;
        let id = PlacementId(items.len());
        let kind = classify(record, pos)?;
        ids.push(id);
        items.push(Placement {
            original: pos,
            kind,
        });
        if matches!(kind, Kind::Folder) {
            if matches!(list, List::Folder(..)) {
                return Err(Error::NestedFolder(id));
            }
            for (page, children) in array(record, "iconLists")?.iter().enumerate() {
                read_list(List::Folder(id, page), children, layout, items)?;
            }
        }
    }
    layout.insert(list, ids);
    Ok(())
}

fn classify(record: &Dictionary, pos: Position) -> Result<Kind, Error> {
    let text = |key| record.get(key).and_then(Value::as_string);
    let has = |keys: &[&str]| keys.iter().any(|key| record.contains_key(key));
    let widget = has(&["gridSize", "elements", "containerBundleIdentifier"])
        || text("elementType") == Some("widget");
    if text("listType") == Some("folder") {
        if widget || has(&["bundleIdentifier", "webClipURL", "iconType"]) {
            return Err(Error::InvalidPosition(pos));
        }
        return Ok(Kind::Folder);
    }
    if widget {
        if !matches!(pos.list, List::Page(_)) {
            return Err(Error::UnsupportedWidget(pos));
        }
        return match text("gridSize") {
            Some("small") => Ok(Kind::Widget(2, 2)),
            Some("medium") => Ok(Kind::Widget(4, 2)),
            Some("large") => Ok(Kind::Widget(4, 4)),
            _ => Err(Error::UnsupportedWidget(pos)),
        };
    }
    if text("bundleIdentifier").is_some_and(|s| !s.is_empty())
        && !has(&[
            "iconType",
            "listType",
            "iconLists",
            "elementType",
            "webClipURL",
        ])
    {
        Ok(Kind::App)
    } else {
        Ok(Kind::Fixed)
    }
}

struct Limits {
    dock: usize,
    folder: usize,
    columns: usize,
    rows: usize,
}

impl Limits {
    fn parse(root: &Dictionary) -> Result<Self, Error> {
        let metrics = root
            .get("metrics")
            .and_then(Value::as_dictionary)
            .ok_or(Error::InvalidField("metrics"))?;
        let size = |key| {
            metrics
                .get(key)
                .and_then(Value::as_unsigned_integer)
                .and_then(|n| u8::try_from(n).ok())
                .filter(|&n| n > 0)
                .map(usize::from)
                .ok_or(Error::InvalidField(key))
        };
        Ok(Self {
            dock: size("homeScreenIconDockMaxCount")?,
            folder: size("homeScreenIconFolderColumns")? * size("homeScreenIconFolderRows")?,
            columns: size("homeScreenIconColumns")?,
            rows: size("homeScreenIconRows")?,
        })
    }

    // shortcut: first-fit packing simulates the fixture, revisit when physical cells are observable.
    fn page_fits(&self, items: impl Iterator<Item = Kind>) -> bool {
        let mut cells = vec![false; self.rows * self.columns];
        for kind in items {
            let (width, height) = match kind {
                Kind::Widget(w, h) => (w, h),
                _ => (1, 1),
            };
            let rows = |start| (0..height).map(move |row| start + row * self.columns);
            let Some(start) = (0..cells.len()).find(|&start| {
                start % self.columns + width <= self.columns
                    && start / self.columns + height <= self.rows
                    && rows(start).all(|offset| !cells[offset..offset + width].contains(&true))
            }) else {
                return false;
            };
            for offset in rows(start) {
                cells[offset..offset + width].fill(true);
            }
        }
        true
    }
}
