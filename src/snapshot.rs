use crate::{Cell, Error, Layout, List, PlacementId, Position, grid};
use plist::{Dictionary, Value};
use std::collections::{BTreeMap, BTreeSet};

/// The App Library and the shelf are drawn as plain lists of this width, without a capacity.
pub const SIDE_COLUMNS: usize = 2;

/// Original decoded data and placement identities. Installed apps that are on no page start in
/// the App Library list. They never appear in the phone layout unless moved to a page.
pub struct Snapshot {
    source: Value,
    pub(super) original: Layout,
    items: Vec<Placement>,
    limits: Limits,
    // Records made up for App Library entries, which have none in the icon state.
    library: Vec<Value>,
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
        Self::parse_named(source, &BTreeMap::new())
    }

    /// As `parse`, with display names by bundle identifier for apps that are on no page.
    pub fn parse_named(source: Value, names: &BTreeMap<String, String>) -> Result<Self, Error> {
        let root = source.as_dictionary().ok_or(Error::InvalidField("root"))?;
        let limits = Limits::parse(root)?;
        let inventory = array(root, "inventory")?;
        let lists = array(root, "iconState")?;
        if lists.len() < 2 {
            return Err(Error::InvalidField("iconState"));
        }
        let mut original = Layout::new();
        let mut items = Vec::new();
        for (index, list) in lists.iter().enumerate() {
            read_list(top_level(index), list, &mut original, &mut items)?;
        }
        let mut placed = BTreeSet::new();
        for list in lists {
            identifiers(list, &mut placed);
        }
        let mut unplaced: Vec<_> = inventory
            .iter()
            .filter_map(|app| {
                let app = app.as_dictionary()?;
                let id = app.get("CFBundleIdentifier")?.as_string()?;
                let hidden = app
                    .get("SBAppTags")
                    .and_then(Value::as_array)
                    .is_some_and(|tags| tags.iter().any(|tag| tag.as_string() == Some("hidden")));
                (!id.is_empty() && !hidden && !placed.contains(id)).then_some(id)
            })
            .collect();
        unplaced.sort_by_cached_key(|id| names.get(*id).map_or(*id, String::as_str).to_lowercase());
        unplaced.dedup();
        let mut library = Vec::new();
        let mut ids = Vec::new();
        for id in unplaced {
            let mut record = Dictionary::new();
            record.insert("bundleIdentifier".into(), id.into());
            if let Some(name) = names.get(id) {
                record.insert("displayName".into(), name.as_str().into());
            }
            ids.push(PlacementId(items.len()));
            items.push(Placement {
                original: Position {
                    list: List::Library,
                    index: library.len(),
                },
                kind: Kind::App,
            });
            library.push(record.into());
        }
        original.insert(List::Library, ids);
        original.insert(List::Shelf, Vec::new());
        let mut snapshot = Self {
            source,
            original,
            items,
            limits,
            library,
        };
        // Pages are stored padded, so every free cell has a gap entry.
        snapshot.original = snapshot.settle(&snapshot.original)?;
        Ok(snapshot)
    }

    pub fn source(&self) -> &Value {
        &self.source
    }

    pub fn original(&self) -> &Layout {
        &self.original
    }

    pub fn movable(&self, id: PlacementId) -> bool {
        self.items
            .get(id.0)
            .is_some_and(|item| matches!(item.kind, Kind::App | Kind::Folder | Kind::Widget(..)))
    }

    pub fn widget(&self, id: PlacementId) -> bool {
        self.items
            .get(id.0)
            .is_some_and(|item| matches!(item.kind, Kind::Widget(..)))
    }

    /// Width and height in cells. (1, 1) for anything that is not a widget, and for a gap.
    pub fn size(&self, id: PlacementId) -> (usize, usize) {
        match self.items.get(id.0).map(|item| item.kind) {
            Some(Kind::Widget(width, height)) => (width, height),
            _ => (1, 1),
        }
    }

    /// Reported columns and rows, including the dock and folder limits.
    pub fn grid(&self, list: List) -> (usize, usize) {
        match list {
            List::Dock => (self.limits.dock, 1),
            List::Folder(..) => self.limits.folder,
            List::Page(_) => (self.limits.columns, self.limits.rows),
            // Nominal. These lists grow without limit.
            List::Library | List::Shelf => (SIDE_COLUMNS, 1),
        }
    }

    /// The complete original record, including any unknown keys and original folder contents.
    pub fn record(&self, id: PlacementId) -> Option<&Value> {
        let position = self.items.get(id.0)?.original;
        if position.list == List::Library {
            return self.library.get(position.index);
        }
        let lists = self.source.as_dictionary()?["iconState"].as_array()?;
        let list = match position.list {
            List::Dock => &lists[0],
            List::Page(page) => &lists[page + 1],
            List::Folder(folder, page) => {
                &self.record(folder)?.as_dictionary()?["iconLists"].as_array()?[page]
            }
            List::Library | List::Shelf => return None,
        };
        list.as_array()?.get(position.index)
    }

    /// Verify a complete proposal against this snapshot before committing any changes.
    pub fn validate(&self, layout: &Layout) -> Result<(), Error> {
        // Pages are numbered from 0 without holes, and at least one remains. Every other list
        // keeps the original keys.
        let pages = layout
            .keys()
            .filter(|list| matches!(list, List::Page(_)))
            .count();
        if let Some(page) = (0..pages.max(1))
            .map(List::Page)
            .find(|list| !layout.contains_key(list))
        {
            return Err(Error::InvalidList(page));
        }
        for &list in self.original.keys() {
            if !matches!(list, List::Page(_)) && !layout.contains_key(&list) {
                return Err(Error::InvalidList(list));
            }
        }
        let mut seen = vec![false; self.items.len()];
        for (&list, ids) in layout {
            if !matches!(list, List::Page(_)) && !self.original.contains_key(&list) {
                return Err(Error::InvalidList(list));
            }
            for (index, &id) in ids.iter().enumerate() {
                let position = Position { list, index };
                if id.is_gap() {
                    if !matches!(list, List::Page(_)) {
                        return Err(Error::InvalidPosition(position));
                    }
                    continue;
                }
                let item = self.items.get(id.0).ok_or(Error::Unknown(id))?;
                if seen[id.0] {
                    return Err(Error::Duplicate(id));
                }
                seen[id.0] = true;
                if list == List::Library && !matches!(item.kind, Kind::App) {
                    return Err(Error::InvalidPosition(position));
                }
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
                } else if matches!(item.kind, Kind::Widget(..)) {
                    // A widget moves as one intact record. Its settings are never rewritten.
                    if !matches!(list, List::Page(_) | List::Shelf) {
                        return Err(Error::UnsupportedWidget(position));
                    }
                } else if matches!(item.kind, Kind::Fixed) {
                    // An unrecognized record keeps its slot: on a page its cell and its index
                    // among the page's items, checked below, elsewhere its index. Its page may
                    // move as a whole.
                    let from = item.original;
                    let kept = match (from.list, list) {
                        (List::Page(_), List::Page(_)) => true,
                        _ => from.list == list && from.index == index,
                    };
                    if !kept {
                        return Err(Error::Fixed(id));
                    }
                }
            }
            let cells = self.cells(list, ids);
            if cells.len() < ids.len() {
                return Err(Error::Overflow(list));
            }
            if matches!(list, List::Page(_)) {
                for &id in ids {
                    if matches!(
                        self.items.get(id.0).map(|item| item.kind),
                        Some(Kind::Fixed)
                    ) && self.home(id) != spot(&cells, ids, id)
                    {
                        return Err(Error::Fixed(id));
                    }
                }
            }
        }
        if let Some(index) = seen.iter().position(|&present| !present) {
            return Err(Error::Missing(PlacementId(index)));
        }
        Ok(())
    }

    /// Validate, then store every page padded with gaps. Layouts that draw the same settle equal.
    pub(super) fn settle(&self, layout: &Layout) -> Result<Layout, Error> {
        self.validate(layout)?;
        let mut next = layout.clone();
        for (&list, ids) in next.iter_mut() {
            if matches!(list, List::Page(_)) {
                let (columns, rows) = self.grid(list);
                let placed: Vec<_> = ids
                    .iter()
                    .copied()
                    .zip(self.cells(list, ids))
                    .filter(|(id, _)| !id.is_gap())
                    .collect();
                *ids = grid::pad(columns, rows, &placed);
            }
        }
        Ok(next)
    }

    // The original spot of a record that started on a page.
    pub(super) fn home(&self, id: PlacementId) -> Option<(usize, usize, usize)> {
        let list = self.items.get(id.0)?.original.list;
        let ids = self.original.get(&list)?;
        spot(&self.cells(list, ids), ids, id)
    }

    pub(super) fn materialize(&self, layout: &Layout) -> Value {
        let mut result = self.source.clone();
        let lists = result.as_dictionary_mut().unwrap()["iconState"]
            .as_array_mut()
            .unwrap();
        // The dock, then one list per page in the layout. An empty page is an empty list.
        *lists = std::iter::once(List::Dock)
            .chain(
                layout
                    .keys()
                    .copied()
                    .filter(|l| matches!(l, List::Page(_))),
            )
            .map(|list| self.render_list(layout, list))
            .collect();
        result
    }

    fn render_list(&self, layout: &Layout, list: List) -> Value {
        let mut values = Vec::new();
        for &id in layout[&list].iter().filter(|id| !id.is_gap()) {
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

/// The top-left cell of `id` in a page list, and its index among the page's items in reading
/// order. Settling sorts a page in reading order, so that is the index it is written at.
pub(super) fn spot(
    cells: &[Cell],
    ids: &[PlacementId],
    id: PlacementId,
) -> Option<(usize, usize, usize)> {
    let cell = cells.get(ids.iter().position(|&other| other == id)?)?;
    let rank = ids
        .iter()
        .zip(cells)
        .filter(|(other, c)| !other.is_gap() && (c.row, c.column) < (cell.row, cell.column))
        .count();
    Some((cell.row, cell.column, rank))
}

// Every app identifier that already has a record on the dock, a page or in a folder.
fn identifiers<'a>(value: &'a Value, found: &mut BTreeSet<&'a str>) {
    match value {
        Value::Array(items) => items.iter().for_each(|item| identifiers(item, found)),
        Value::Dictionary(record) => {
            for (key, value) in record {
                match value.as_string() {
                    Some(id) if key == "bundleIdentifier" || key == "displayIdentifier" => {
                        found.insert(id);
                    }
                    _ => identifiers(value, found),
                }
            }
        }
        _ => {}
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
    folder: (usize, usize),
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
            folder: (
                size("homeScreenIconFolderColumns")?,
                size("homeScreenIconFolderRows")?,
            ),
            columns: size("homeScreenIconColumns")?,
            rows: size("homeScreenIconRows")?,
        })
    }
}

impl Snapshot {
    /// One cell per entry, first-fit in list order with each gap as one cell. Stops at the first
    /// entry that does not fit. The App Library and the shelf take one cell per item.
    pub(super) fn cells(&self, list: List, ids: &[PlacementId]) -> Vec<Cell> {
        if matches!(list, List::Library | List::Shelf) {
            return (0..ids.len()).map(side).collect();
        }
        let (columns, rows) = self.grid(list);
        grid::pack(columns, rows, ids.iter().map(|&id| self.size(id)))
    }
}

/// The App Library and shelf cell at `index`. These lists grow without limit.
pub(super) fn side(index: usize) -> Cell {
    Cell {
        row: index / SIDE_COLUMNS,
        column: index % SIDE_COLUMNS,
        width: 1,
        height: 1,
    }
}
