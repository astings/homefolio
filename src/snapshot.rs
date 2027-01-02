use crate::{Cell, Error, Layout, List, Pins, PlacementId, Position, grid};
use plist::{Dictionary, Value};
use std::collections::{BTreeMap, BTreeSet};

/// The App Library and the shelf are drawn as plain lists of this width, without a capacity.
pub const SIDE_COLUMNS: usize = 2;

/// Original decoded data and placement identities. Installed apps that are on no page start in
/// the App Library list. They never appear in the phone layout unless moved to a page.
#[derive(Clone)]
pub struct Snapshot {
    source: Value,
    pub(super) original: Layout,
    items: Vec<Placement>,
    limits: Limits,
    // Records made up for App Library entries, which have none in the icon state.
    library: Vec<Value>,
    /// Folders created by the draft, numbered after `items`. Never reused or forgotten.
    pub(super) created: usize,
}

#[derive(Clone)]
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
            created: 0,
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

    // A created folder is a folder without a record.
    fn kind(&self, id: PlacementId) -> Option<Kind> {
        match self.items.get(id.0) {
            Some(item) => Some(item.kind),
            None => (id.0 < self.items.len() + self.created).then_some(Kind::Folder),
        }
    }

    /// Placements read from the source. Created folders are numbered from here.
    pub(super) fn originals(&self) -> usize {
        self.items.len()
    }

    pub fn movable(&self, id: PlacementId) -> bool {
        matches!(
            self.kind(id),
            Some(Kind::App | Kind::Folder | Kind::Widget(..))
        )
    }

    pub fn widget(&self, id: PlacementId) -> bool {
        matches!(self.kind(id), Some(Kind::Widget(..)))
    }

    /// App icons in the original dock, pages and folders, including display-only records.
    pub fn placed_apps(&self) -> impl Iterator<Item = (PlacementId, &str)> {
        crate::positions(&self.original)
            .filter(|(_, pos)| pos.list != List::Library)
            .filter_map(|(id, _)| Some((id, self.app_identifier(id)?)))
    }

    /// The cells to fix on each page so that the phone keeps its gaps, as the cell's number in
    /// reading order. iOS packs every icon that is not fixed, so only the icons after a page's
    /// first gap are. Only an app has an identifier to fix. A page with a folder, a widget or a
    /// clip after a gap, or with that app twice, gets nothing and packs on the phone.
    pub fn pins(&self, layout: &Layout) -> BTreeMap<usize, Pins> {
        let mut pages = BTreeMap::new();
        for (&list, ids) in layout {
            let List::Page(page) = list else { continue };
            let Some(last) = ids.iter().rposition(|id| !id.is_gap()) else {
                continue;
            };
            let Some(first) = ids[..last].iter().position(|id| id.is_gap()) else {
                continue;
            };
            let cells = self.cells(list, ids);
            let apps: Vec<_> = ids
                .iter()
                .map(|&id| (!id.is_gap()).then(|| self.app_identifier(id)).flatten())
                .collect();
            let fixed: Option<Pins> = (first..=last)
                .filter(|&index| !ids[index].is_gap())
                .map(|index| {
                    let app = apps[index].filter(|app| {
                        apps.iter().filter(|other| **other == Some(*app)).count() == 1
                    })?;
                    let cell = cells.get(index)?;
                    let number = cell.row * self.limits.columns + cell.column;
                    Some((app.to_owned(), number as u64))
                })
                .collect();
            if let Some(fixed) = fixed {
                pages.insert(page, fixed);
            }
        }
        pages
    }

    /// The same phone with these cells fixed on its original pages. The phone reports a page's
    /// icons in order and never their cells, so gaps sent earlier are put back here: the fixed
    /// icons first, the others in the first free cells. A page that does not take its cells, or
    /// whose order they would change, stays packed.
    pub fn pinned(mut self, pins: &BTreeMap<usize, Pins>) -> Self {
        for (&page, fixed) in pins {
            let list = List::Page(page);
            let Some(ids) = self.original.get(&list) else {
                continue;
            };
            let ids: Vec<_> = ids.iter().copied().filter(|id| !id.is_gap()).collect();
            let (columns, rows) = self.grid(list);
            let spot = |id| self.app_identifier(id).and_then(|app| fixed.get(app));
            let mut placed: Vec<(PlacementId, Cell)> = Vec::new();
            let mut fits = true;
            for &id in &ids {
                if let Some(&number) = spot(id) {
                    let cell = grid::at(columns, number as usize, self.size(id));
                    fits &= grid::free(columns, rows, &placed, &cell);
                    placed.push((id, cell));
                }
            }
            for &id in ids.iter().filter(|&&id| spot(id).is_none()) {
                match grid::first_fit(columns, rows, &placed, 0, self.size(id)) {
                    Some(cell) => placed.push((id, cell)),
                    None => fits = false,
                }
            }
            if !fits {
                continue;
            }
            let padded = grid::pad(columns, rows, &placed);
            if padded.iter().filter(|id| !id.is_gap()).eq(ids.iter()) {
                self.original.insert(list, padded);
            }
        }
        self
    }

    pub(super) fn app_identifier(&self, id: PlacementId) -> Option<&str> {
        if self.widget(id) || self.folder(id) {
            return None;
        }
        let record = self.record(id)?.as_dictionary()?;
        if record.contains_key("webClipURL")
            || record.get("iconType").and_then(Value::as_string) == Some("webClip")
        {
            return None;
        }
        ["displayIdentifier", "bundleIdentifier"]
            .into_iter()
            .find_map(|key| record.get(key)?.as_string().filter(|s| !s.is_empty()))
    }

    /// An original or created folder, whether or not it is in a layout now.
    pub(super) fn folder(&self, id: PlacementId) -> bool {
        matches!(self.kind(id), Some(Kind::Folder))
    }

    /// Width and height in cells. (1, 1) for anything that is not a widget, and for a gap.
    pub fn size(&self, id: PlacementId) -> (usize, usize) {
        match self.kind(id) {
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

    /// The original record's non-empty `displayName`.
    pub(super) fn name(&self, id: PlacementId) -> Option<&str> {
        self.record(id)?
            .as_dictionary()?
            .get("displayName")?
            .as_string()
            .filter(|name| !name.is_empty())
    }

    /// The complete original record, including any unknown keys and original folder contents.
    /// `None` for a created folder.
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
        for list in [List::Dock, List::Library, List::Shelf] {
            if !layout.contains_key(&list) {
                return Err(Error::InvalidList(list));
            }
        }
        let present: BTreeSet<_> = layout.values().flatten().collect();
        let mut seen = vec![false; self.items.len() + self.created];
        for (&list, ids) in layout {
            // Folder pages belong to a known folder and are numbered from 0 without holes. A
            // folder that is gone (dissolved or emptied) holds nothing.
            if let List::Folder(folder, page) = list {
                let follows = page == 0 || layout.contains_key(&List::Folder(folder, page - 1));
                if !self.folder(folder) || !follows {
                    return Err(Error::InvalidList(list));
                }
                if !present.contains(&folder) && !ids.is_empty() {
                    return Err(Error::Missing(folder));
                }
            }
            for (index, &id) in ids.iter().enumerate() {
                let position = Position { list, index };
                if id.is_gap() {
                    if !matches!(list, List::Page(_)) {
                        return Err(Error::InvalidPosition(position));
                    }
                    continue;
                }
                let kind = self.kind(id).ok_or(Error::Unknown(id))?;
                if seen[id.0] {
                    return Err(Error::Duplicate(id));
                }
                seen[id.0] = true;
                if list == List::Library && !matches!(kind, Kind::App) {
                    return Err(Error::InvalidPosition(position));
                }
                if matches!(kind, Kind::Folder) {
                    if matches!(list, List::Folder(..)) {
                        return Err(Error::NestedFolder(id));
                    }
                    if !layout.iter().any(|(key, children)| {
                        matches!(key, List::Folder(parent, _) if *parent == id)
                            && !children.is_empty()
                    }) {
                        return Err(Error::EmptyFolder(id));
                    }
                } else if matches!(kind, Kind::Widget(..)) {
                    // A widget moves as one intact record. Its settings are never rewritten.
                    if !matches!(list, List::Page(_) | List::Shelf) {
                        return Err(Error::UnsupportedWidget(position));
                    }
                } else if matches!(kind, Kind::Fixed) {
                    // An unrecognized record keeps its slot: on a page its cell and its index
                    // among the page's items, checked below, elsewhere its index. Its page may
                    // move as a whole.
                    let from = self.items[id.0].original;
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
                    if matches!(self.kind(id), Some(Kind::Fixed))
                        && self.home(id) != spot(&cells, ids, id)
                    {
                        return Err(Error::Fixed(id));
                    }
                }
            }
        }
        // Every original placement but a folder is present. Folders may go once empty.
        if let Some(index) = (0..self.items.len())
            .find(|&index| !seen[index] && !matches!(self.items[index].kind, Kind::Folder))
        {
            return Err(Error::Missing(PlacementId(index)));
        }
        Ok(())
    }

    /// Validate, then store every page padded with gaps. Layouts that draw the same settle equal.
    pub(super) fn settle(&self, layout: &Layout) -> Result<Layout, Error> {
        self.validate(layout)?;
        let mut next = layout.clone();
        let present: BTreeSet<_> = layout.values().flatten().collect();
        next.retain(
            |list, _| !matches!(list, List::Folder(folder, _) if !present.contains(folder)),
        );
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

    /// `names` override folder names. A created folder without one is named "Folder".
    pub(super) fn materialize(
        &self,
        layout: &Layout,
        names: &BTreeMap<PlacementId, String>,
    ) -> Value {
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
            .map(|list| self.render_list(layout, names, list))
            .collect();
        result
    }

    fn render_list(
        &self,
        layout: &Layout,
        names: &BTreeMap<PlacementId, String>,
        list: List,
    ) -> Value {
        let mut values = Vec::new();
        for &id in layout[&list].iter().filter(|id| !id.is_gap()) {
            let mut item = self.record(id).cloned().unwrap_or_else(|| {
                Dictionary::from_iter([
                    ("displayName", Value::from("Folder")),
                    ("listType", "folder".into()),
                ])
                .into()
            });
            if self.folder(id) {
                let record = item.as_dictionary_mut().unwrap();
                if let Some(name) = names.get(&id) {
                    record.insert("displayName".into(), name.as_str().into());
                }
                let pages = (0..)
                    .map(|page| List::Folder(id, page))
                    .take_while(|page| layout.contains_key(page))
                    .map(|page| self.render_list(layout, names, page))
                    .collect();
                record.insert("iconLists".into(), Value::Array(pages));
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

#[derive(Clone)]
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
