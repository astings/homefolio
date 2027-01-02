//! Draft edits use icon lists. Page lists also hold gap entries, one per free cell, so that
//! first-fit packing of a page list gives every item its cell.

use plist::Value;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

mod grid;
pub mod proposals;
pub mod recovery;
mod snapshot;
mod swap;
pub mod usb;
pub use snapshot::{SIDE_COLUMNS, Snapshot};

/// Cells fixed on one page, by app identifier, as the cell's number in reading order.
pub type Pins = BTreeMap<String, u64>;

/// An occurrence in one snapshot, independent of its label, bundle or current position.
#[derive(Clone, Copy, Debug, Deserialize, Eq, Ord, PartialEq, PartialOrd, Serialize)]
pub struct PlacementId(usize);

impl PlacementId {
    /// An empty cell in a page list. Never a real placement.
    pub const GAP: PlacementId = PlacementId(usize::MAX);

    pub fn is_gap(self) -> bool {
        self == Self::GAP
    }
}

/// Page numbers and indexes are zero-based. Folder pages follow the folder's placement ID.
#[derive(Clone, Copy, Debug, Deserialize, Eq, Ord, PartialEq, PartialOrd, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum List {
    Dock,
    Page(usize),
    Folder(PlacementId, usize),
    /// Installed apps that are on no page. Moving an app here takes it off the Home Screen.
    Library,
    /// Parking space while editing. It is not part of the phone's layout.
    Shelf,
}

pub type Layout = BTreeMap<List, Vec<PlacementId>>;

/// Approximate visual location, distinct from the index in the ordered icon list.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Cell {
    pub row: usize,
    pub column: usize,
    pub width: usize,
    pub height: usize,
}

#[derive(Clone, Copy, Debug, Deserialize, Eq, Ord, PartialEq, PartialOrd, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Position {
    pub list: List,
    pub index: usize,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Change {
    pub id: PlacementId,
    pub from: Position,
    pub to: Position,
}

#[derive(Debug, Eq, PartialEq)]
pub enum Error {
    InvalidField(&'static str),
    InvalidList(List),
    InvalidPosition(Position),
    UnsupportedWidget(Position),
    Unknown(PlacementId),
    Missing(PlacementId),
    Duplicate(PlacementId),
    Fixed(PlacementId),
    NestedFolder(PlacementId),
    EmptyFolder(PlacementId),
    Overflow(List),
}

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::InvalidField(key) => write!(f, "Missing or invalid {key}"),
            Self::InvalidList(list) => write!(f, "Missing or invalid list {list:?}"),
            Self::InvalidPosition(pos) => write!(f, "Invalid placement at {pos:?}"),
            Self::UnsupportedWidget(pos) => write!(f, "Unsupported widget at {pos:?}"),
            Self::Unknown(id) => write!(f, "Unknown placement {id:?}"),
            Self::Missing(id) => write!(f, "Missing placement {id:?}"),
            Self::Duplicate(id) => write!(f, "Duplicate placement {id:?}"),
            Self::Fixed(id) => write!(f, "Move would displace protected item {id:?}"),
            Self::NestedFolder(id) => write!(f, "Cannot nest folder {id:?}"),
            Self::EmptyFolder(id) => write!(f, "Folder {id:?} would be empty"),
            Self::Overflow(list) => write!(f, "Items do not fit in {list:?}"),
        }
    }
}

impl std::error::Error for Error {}

/// A folder change relative to the original snapshot, for review.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum FolderEdit {
    Created {
        id: PlacementId,
        name: String,
    },
    Renamed {
        id: PlacementId,
        from: String,
        to: String,
    },
    Removed {
        id: PlacementId,
        name: String,
    },
}

/// What a layout needs besides its lists to be restored into another draft of the same
/// snapshot: created folders by their id in the layout, and renamed original folders.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct Folders {
    pub created: BTreeMap<PlacementId, String>,
    pub renamed: BTreeMap<PlacementId, String>,
}

const FOLDER: &str = "Folder";

// Trimmed, non-empty and at most 60 characters.
fn folder_name(name: &str) -> Result<String, Error> {
    let name = name.trim();
    if name.is_empty() || name.chars().count() > 60 {
        return Err(Error::InvalidField("name"));
    }
    Ok(name.to_owned())
}

// Folder names that differ from the record: every created folder's, renamed originals'.
type Names = BTreeMap<PlacementId, String>;

#[derive(Clone)]
pub struct Draft {
    snapshot: Snapshot,
    layout: Layout,
    names: Names,
    revision: u64,
    undo: Vec<(Layout, Names)>,
    redo: Vec<(Layout, Names)>,
}

impl Draft {
    pub fn new(snapshot: Snapshot) -> Self {
        Self {
            layout: snapshot.original.clone(),
            snapshot,
            names: Names::new(),
            revision: 0,
            undo: Vec::new(),
            redo: Vec::new(),
        }
    }

    pub fn snapshot(&self) -> &Snapshot {
        &self.snapshot
    }

    pub fn layout(&self) -> &Layout {
        &self.layout
    }

    /// Advances even when undo or reset returns to a previously reviewed layout.
    pub fn revision(&self) -> u64 {
        self.revision
    }

    /// One cell per entry. Except on pages, also one append target at the next free cell if
    /// space remains.
    pub fn slots(&self, list: List) -> Vec<Cell> {
        self.layout
            .get(&list)
            .map_or_else(Vec::new, |ids| self.cells(list, ids))
    }

    /// Cells for any list of this draft's ids, gaps included. Used to draw a proposed layout.
    pub fn cells(&self, list: List, ids: &[PlacementId]) -> Vec<Cell> {
        let mut cells = self.snapshot.cells(list, ids);
        match list {
            List::Page(_) => {}
            List::Library | List::Shelf => cells.push(snapshot::side(ids.len())),
            List::Dock | List::Folder(..) => {
                let (columns, rows) = self.snapshot.grid(list);
                let placed: Vec<_> = cells.iter().map(|&c| (PlacementId::GAP, c)).collect();
                cells.extend(grid::first_fit(columns, rows, &placed, 0, (1, 1)));
            }
        }
        cells
    }

    /// Move one item under the move rule. A failed or unchanged move keeps both history stacks.
    pub fn move_item(&mut self, id: PlacementId, to: Position) -> Result<(), Error> {
        self.move_items(&[id], to)
    }

    /// The single place that turns a move into a layout. See the rules in the free-grid design.
    fn proposal(
        &self,
        ids: &[PlacementId],
        to: Position,
        anchor: Option<(usize, usize)>,
    ) -> Result<Layout, Error> {
        let target = self
            .layout
            .get(&to.list)
            .ok_or(Error::InvalidList(to.list))?;
        if to.index > target.len() {
            return Err(Error::InvalidPosition(to));
        }
        if ids.iter().any(|id| id.is_gap()) {
            return Err(Error::Unknown(PlacementId::GAP));
        }
        let snapshot = &self.snapshot;
        if let Some(&id) = ids.iter().find(|&&id| !snapshot.movable(id)) {
            return Err(Error::Fixed(id));
        }
        let page = matches!(to.list, List::Page(_));
        let entry = target.get(to.index).copied();
        let other = entry.filter(|id| !id.is_gap() && !ids.contains(id));
        let mut work = Work::new(self);
        match (ids, other) {
            (_, Some(other)) if page && !snapshot.movable(other) => {
                return Err(Error::Fixed(other));
            }
            ([id], _) if page && snapshot.widget(*id) && entry.is_some() => {
                let cell = self.slots(to.list)[to.index];
                let anchor = anchor.unwrap_or((cell.row, cell.column));
                work.drop_widget(*id, to, anchor)?;
            }
            ([id], Some(other)) if !matches!(to.list, List::Library | List::Shelf) => {
                if page && snapshot.widget(other) {
                    return Err(Error::UnsupportedWidget(to));
                }
                let from = work.place(*id).ok_or(Error::Unknown(*id))?;
                let into = work.place(other).ok_or(Error::Unknown(other))?;
                work.set(from, other);
                work.set(into, *id);
            }
            _ if page => {
                let (columns, rows) = snapshot.grid(to.list);
                let start = self
                    .slots(to.list)
                    .get(to.index)
                    .map_or(0, |cell| cell.row * columns + cell.column);
                ids.iter().for_each(|&id| work.take(id));
                let placed = work.pages.get_mut(&to.list).expect("page");
                for &id in ids {
                    let cell = grid::first_fit(columns, rows, placed, start, snapshot.size(id))
                        .ok_or(Error::Overflow(to.list))?;
                    placed.push((id, cell));
                }
            }
            ([id], None)
                if to.index == target.len() && !matches!(to.list, List::Library | List::Shelf) =>
            {
                work.take(*id);
                work.lists.get_mut(&to.list).expect("list").push(*id);
            }
            _ => {
                ids.iter().for_each(|&id| work.take(id));
                let list = work.lists.get_mut(&to.list).expect("list");
                if to.index > list.len() {
                    return Err(Error::InvalidPosition(to));
                }
                list.splice(to.index..to.index, ids.iter().copied());
            }
        }
        Ok(work.finish())
    }

    /// The layout `move_items` would commit. The board reads landing cells from it.
    pub fn proposed(&self, ids: &[PlacementId], to: Position) -> Result<Layout, Error> {
        self.snapshot.settle(&self.proposal(ids, to, None)?)
    }

    /// Preview only the difference from the current draft. No history is changed.
    pub fn preview_move(&self, ids: &[PlacementId], to: Position) -> Result<Vec<Change>, Error> {
        Ok(changes(
            &self.snapshot,
            &self.layout,
            &self.proposed(ids, to)?,
        ))
    }

    /// Move the selection under the move rule, as a single undoable change.
    pub fn move_items(&mut self, ids: &[PlacementId], to: Position) -> Result<(), Error> {
        self.replace_layout(self.proposal(ids, to, None)?)
    }

    /// The layout `insert_items` would commit.
    pub fn proposed_insert(&self, ids: &[PlacementId], before: Position) -> Result<Layout, Error> {
        self.snapshot.settle(&self.insertion(ids, before)?)
    }

    /// Insert apps or folders in front of the entry at `before`, as a single undoable change.
    /// For "after X" pass the entry following X; `before.index` may equal the list length.
    /// The movers leave first. On a page they take that cell and the items from there on shift
    /// one cell forward in reading order until a free cell absorbs them. Cells of widgets and
    /// protected records are skipped and never move. In other lists they are spliced in.
    pub fn insert_items(&mut self, ids: &[PlacementId], before: Position) -> Result<(), Error> {
        self.replace_layout(self.insertion(ids, before)?)
    }

    fn insertion(&self, ids: &[PlacementId], before: Position) -> Result<Layout, Error> {
        let target = self
            .layout
            .get(&before.list)
            .ok_or(Error::InvalidList(before.list))?;
        if before.index > target.len() {
            return Err(Error::InvalidPosition(before));
        }
        if ids.is_empty() || ids.iter().any(|id| id.is_gap()) {
            return Err(Error::Unknown(PlacementId::GAP));
        }
        let snapshot = &self.snapshot;
        if let Some(&id) = ids.iter().find(|&&id| !snapshot.movable(id)) {
            return Err(Error::Fixed(id));
        }
        if ids.iter().any(|&id| snapshot.size(id) != (1, 1)) {
            return Err(Error::UnsupportedWidget(before));
        }
        let mut work = Work::new(self);
        ids.iter().for_each(|&id| work.take(id));
        let List::Page(_) = before.list else {
            // The first entry from `before` on that stays, or the end.
            let next = target[before.index..].iter().find(|id| !ids.contains(id));
            let list = work.lists.get_mut(&before.list).expect("list");
            let index = next.map_or(list.len(), |next| {
                list.iter().position(|id| id == next).expect("kept")
            });
            list.splice(index..index, ids.iter().copied());
            return Ok(work.finish());
        };
        let (columns, rows) = snapshot.grid(before.list);
        let start = self
            .slots(before.list)
            .get(before.index)
            .map_or(columns * rows, |cell| cell.row * columns + cell.column);
        let placed = work.pages.get_mut(&before.list).expect("page");
        let mut carry: std::collections::VecDeque<_> = ids.iter().copied().collect();
        for number in start..columns * rows {
            let Some(&id) = carry.front() else { break };
            let unit = grid::at(columns, number, (1, 1));
            match placed
                .iter_mut()
                .find(|(_, cell)| grid::overlaps(cell, &unit))
            {
                None => placed.push((id, unit)),
                Some((other, cell)) => {
                    if !snapshot.movable(*other) || (cell.width, cell.height) != (1, 1) {
                        continue;
                    }
                    carry.push_back(std::mem::replace(other, id));
                }
            }
            carry.pop_front();
        }
        if !carry.is_empty() {
            return Err(Error::Overflow(before.list));
        }
        Ok(work.finish())
    }

    /// Move one page item by whole cells under the same rules. Past the left or right
    /// edge it goes to the neighbouring page, same row, far column.
    pub fn nudge(&mut self, id: PlacementId, rows: isize, columns: isize) -> Result<(), Error> {
        let here = self.position(id).ok_or(Error::Unknown(id))?;
        let Position { list, index } = here;
        let List::Page(page) = list else {
            return Err(Error::InvalidPosition(here));
        };
        let cell = self.slots(list)[index];
        let (width, height) = (cell.width, cell.height);
        let (grid_columns, grid_rows) = self.snapshot.grid(list);
        let row = cell
            .row
            .checked_add_signed(rows)
            .filter(|row| row + height <= grid_rows);
        let row = row.ok_or(Error::InvalidPosition(here))?;
        let (page, column) = match cell.column.checked_add_signed(columns) {
            None => (
                page.checked_sub(1).ok_or(Error::InvalidPosition(here))?,
                grid_columns - width,
            ),
            Some(column) if column + width > grid_columns => (page + 1, 0),
            Some(column) => (page, column),
        };
        self.move_to_cell(&[id], List::Page(page), row, column)
    }

    /// The layout `move_to_cell` would commit.
    pub fn proposed_at(
        &self,
        ids: &[PlacementId],
        page: List,
        row: usize,
        column: usize,
    ) -> Result<Layout, Error> {
        self.snapshot
            .settle(&self.proposal_at(ids, page, row, column)?)
    }

    /// Move the selection to a page cell under the move rule. A single widget puts its top-left
    /// there, clamped inside the page, even when the cell is under the widget itself.
    pub fn move_to_cell(
        &mut self,
        ids: &[PlacementId],
        page: List,
        row: usize,
        column: usize,
    ) -> Result<(), Error> {
        self.replace_layout(self.proposal_at(ids, page, row, column)?)
    }

    fn proposal_at(
        &self,
        ids: &[PlacementId],
        page: List,
        row: usize,
        column: usize,
    ) -> Result<Layout, Error> {
        if !matches!(page, List::Page(_)) {
            return Err(Error::InvalidList(page));
        }
        // The entry whose footprint holds the cell: a gap, an item's top-left or a cover.
        let unit = Cell {
            row,
            column,
            width: 1,
            height: 1,
        };
        let index = self
            .slots(page)
            .iter()
            .position(|c| grid::overlaps(c, &unit))
            .ok_or(Error::InvalidList(page))?;
        let to = Position { list: page, index };
        self.proposal(ids, to, Some((row, column)))
    }

    /// Repack one page first-fit in reading order. Protected records keep their cells and order.
    pub fn close_gaps(&mut self, page: usize) -> Result<(), Error> {
        let list = List::Page(page);
        let ids = self.layout.get(&list).ok_or(Error::InvalidList(list))?;
        let items: Vec<_> = ids
            .iter()
            .copied()
            .filter(|&id| self.snapshot.movable(id))
            .collect();
        let mut next = self.layout.clone();
        next.insert(list, self.packed_page(page, &items)?);
        self.replace_layout(next)
    }

    /// The padded list of `page` with `items` packed first-fit in this order around the page's
    /// protected records. Each record keeps its cell and its index among the page's items, so
    /// the items before it must fit before its cell. `Err(Fixed(id))` when they cannot.
    pub fn packed_page(
        &self,
        page: usize,
        items: &[PlacementId],
    ) -> Result<Vec<PlacementId>, Error> {
        let list = List::Page(page);
        let ids = self.layout.get(&list).ok_or(Error::InvalidList(list))?;
        let (columns, rows) = self.snapshot.grid(list);
        let cells = self.slots(list);
        // Protected records in reading order, which is their order in the padded list.
        let fixed: Vec<_> = ids
            .iter()
            .copied()
            .zip(cells.iter().copied())
            .filter(|(id, _)| !id.is_gap() && !self.snapshot.movable(*id))
            .collect();
        let mut order: Vec<Option<PlacementId>> = items.iter().copied().map(Some).collect();
        // None stands for the next protected record.
        for &(id, _) in &fixed {
            let (_, _, rank) = snapshot::spot(&cells, ids, id).expect("on page");
            if rank > order.len() {
                return Err(Error::Fixed(id));
            }
            order.insert(rank, None);
        }
        let number = |cell: &Cell| cell.row * columns + cell.column;
        let mut placed = fixed.clone();
        let (mut start, mut next) = (0, fixed.iter());
        let mut limit = next.next();
        for entry in order {
            let Some(id) = entry else {
                let (_, cell) = limit.expect("record");
                start = number(cell) + 1;
                limit = next.next();
                continue;
            };
            let cell = grid::first_fit(columns, rows, &placed, start, self.snapshot.size(id))
                .ok_or(Error::Overflow(list))?;
            if let Some((record, before)) = limit
                && number(&cell) > number(before)
            {
                return Err(Error::Fixed(*record));
            }
            placed.push((id, cell));
        }
        Ok(grid::pad(columns, rows, &placed))
    }

    /// Validate a proposed arrangement of this snapshot's placements without changing history.
    /// Page lists may be unpadded or sparsely padded. They are compared padded.
    pub fn preview_layout(&self, next: &Layout) -> Result<Vec<Change>, Error> {
        Ok(changes(
            &self.snapshot,
            &self.layout,
            &self.snapshot.settle(next)?,
        ))
    }

    /// Commit the complete arrangement as one undoable edit. It may hold folders this draft
    /// created, even ones undone since, but no other unknown placement.
    pub fn replace_layout(&mut self, next: Layout) -> Result<(), Error> {
        self.commit(next, self.names.clone())
    }

    // The one place that records history. Names undo with the layout.
    fn commit(&mut self, next: Layout, names: Names) -> Result<(), Error> {
        let next = self.snapshot.settle(&next)?;
        if next != self.layout || names != self.names {
            let layout = std::mem::replace(&mut self.layout, next);
            self.undo
                .push((layout, std::mem::replace(&mut self.names, names)));
            self.redo.clear();
            self.revision += 1;
        }
        Ok(())
    }

    fn position(&self, id: PlacementId) -> Option<Position> {
        positions(&self.layout).find_map(|(other, position)| (other == id).then_some(position))
    }

    /// Put `ids` (apps from anywhere) in a new folder at the place of the first, as one edit.
    /// The others leave gaps on pages and close up ordered lists. The apps fill the folder's
    /// pages in this order. A blank name becomes "Folder".
    pub fn create_folder(&mut self, ids: &[PlacementId], name: &str) -> Result<PlacementId, Error> {
        Ok(self.create_folders(&[(ids.to_vec(), name.to_owned())])?[0])
    }

    /// Several `create_folder`s, in order, as one edit.
    pub fn create_folders(
        &mut self,
        groups: &[(Vec<PlacementId>, String)],
    ) -> Result<Vec<PlacementId>, Error> {
        let first = self.snapshot.originals() + self.snapshot.created;
        let made: Vec<_> = (first..first + groups.len()).map(PlacementId).collect();
        let (columns, rows) = self.snapshot.grid(List::Folder(PlacementId::GAP, 0));
        let mut names = self.names.clone();
        let mut seen = BTreeSet::new();
        let mut work = Work::new(self);
        for ((ids, name), &folder) in groups.iter().zip(&made) {
            let name = if name.trim().is_empty() { FOLDER } else { name };
            names.insert(folder, folder_name(name)?);
            if ids.is_empty() {
                return Err(Error::Unknown(PlacementId::GAP));
            }
            for &id in ids {
                let position = self.position(id).ok_or(Error::Unknown(id))?;
                if !seen.insert(id) {
                    return Err(Error::Duplicate(id));
                }
                if self.snapshot.folder(id) {
                    return Err(Error::NestedFolder(id));
                }
                if self.snapshot.widget(id) {
                    return Err(Error::UnsupportedWidget(position));
                }
                if !self.snapshot.movable(id) {
                    return Err(Error::Fixed(id));
                }
            }
            let place = work.place(ids[0]).ok_or(Error::Unknown(ids[0]))?;
            if let Place::Index(list @ (List::Folder(..) | List::Library), index) = place {
                return Err(Error::InvalidPosition(Position { list, index }));
            }
            work.set(place, folder);
            ids[1..].iter().for_each(|&id| work.take(id));
            for (page, apps) in ids.chunks(columns * rows).enumerate() {
                work.lists.insert(List::Folder(folder, page), apps.to_vec());
            }
        }
        let next = work.finish();
        self.snapshot.created += made.len();
        let result = self.commit(next, names);
        if result.is_err() {
            self.snapshot.created -= made.len();
        }
        result.map(|()| made)
    }

    /// Rename an original or created folder that is in the layout, as one edit.
    pub fn rename_folder(&mut self, id: PlacementId, name: &str) -> Result<(), Error> {
        if self.folder_pages(id) == 0 {
            return Err(Error::Unknown(id));
        }
        let mut names = self.names.clone();
        self.set_name(&mut names, id, folder_name(name)?);
        self.commit(self.layout.clone(), names)
    }

    // An original folder's own name is no override.
    fn set_name(&self, names: &mut Names, id: PlacementId, name: String) {
        if self.snapshot.name(id) == Some(name.as_str()) {
            names.remove(&id);
        } else {
            names.insert(id, name);
        }
    }

    /// The current name of a folder in the layout.
    pub fn folder_name(&self, id: PlacementId) -> Option<&str> {
        if self.folder_pages(id) == 0 {
            return None;
        }
        self.names
            .get(&id)
            .map(String::as_str)
            .or_else(|| self.snapshot.name(id))
            .or(Some(FOLDER))
    }

    /// An original or created folder, whether or not it is in the layout now.
    pub fn is_folder(&self, id: PlacementId) -> bool {
        self.snapshot.folder(id)
    }

    /// The folder's page count, 0 when it is not in the layout.
    pub fn folder_pages(&self, id: PlacementId) -> usize {
        self.layout
            .range(List::Folder(id, 0)..=List::Folder(id, usize::MAX))
            .count()
    }

    /// Take the apps out of a folder, as one edit. On a page the first takes the folder's cell
    /// and the rest the next empty cells in reading order, then any earlier ones. In the dock
    /// they take its index while there is room. What does not fit goes to the end of the shelf.
    pub fn dissolve_folder(&mut self, id: PlacementId) -> Result<(), Error> {
        let pages = self.folder_pages(id);
        if pages == 0 {
            return Err(Error::Unknown(id));
        }
        let apps: Vec<_> = (0..pages)
            .flat_map(|page| self.layout[&List::Folder(id, page)].iter().copied())
            .collect();
        if let Some(&fixed) = apps.iter().find(|&&app| !self.snapshot.movable(app)) {
            return Err(Error::Fixed(fixed));
        }
        let mut work = Work::new(self);
        work.lists
            .retain(|list, _| !matches!(list, List::Folder(folder, _) if *folder == id));
        let place = work.place(id).ok_or(Error::Unknown(id))?;
        let (first, rest) = apps.split_first().expect("a folder holds an app");
        work.set(place, *first);
        let over: Vec<_> = match place {
            Place::Cell(list, cell) => {
                let (columns, rows) = self.snapshot.grid(list);
                let start = cell.row * columns + cell.column;
                let placed = work.pages.get_mut(&list).expect("page");
                let mut over = Vec::new();
                for &app in rest {
                    match grid::first_fit(columns, rows, placed, start, (1, 1))
                        .or_else(|| grid::first_fit(columns, rows, placed, 0, (1, 1)))
                    {
                        Some(cell) => placed.push((app, cell)),
                        None => over.push(app),
                    }
                }
                over
            }
            Place::Index(list, index) => {
                let ids = work.lists.get_mut(&list).expect("list");
                let room = match list {
                    List::Dock => self.snapshot.grid(list).0.saturating_sub(ids.len()),
                    _ => rest.len(),
                };
                let (fit, over) = rest.split_at(room.min(rest.len()));
                ids.splice(index + 1..index + 1, fit.iter().copied());
                over.to_vec()
            }
        };
        work.lists
            .get_mut(&List::Shelf)
            .expect("shelf")
            .extend(over);
        self.replace_layout(work.finish())
    }

    /// Folder changes from the original, by id: originals renamed or removed, then created.
    pub fn folder_edits(&self) -> Vec<FolderEdit> {
        let originals = self.snapshot.originals();
        (0..originals + self.snapshot.created)
            .map(PlacementId)
            .filter(|&id| self.snapshot.folder(id))
            .filter_map(|id| {
                let original = self.snapshot.name(id).unwrap_or(FOLDER).to_owned();
                match (id.0 < originals, self.folder_name(id)) {
                    (true, None) => Some(FolderEdit::Removed { id, name: original }),
                    (true, Some(name)) => {
                        self.names.contains_key(&id).then(|| FolderEdit::Renamed {
                            id,
                            from: original,
                            to: name.to_owned(),
                        })
                    }
                    (false, Some(name)) => Some(FolderEdit::Created {
                        id,
                        name: name.to_owned(),
                    }),
                    (false, None) => None,
                }
            })
            .collect()
    }

    /// The created folders in the layout and every renamed original, to save with the layout.
    pub fn folders(&self) -> Folders {
        let originals = self.snapshot.originals();
        let (renamed, created) = self
            .names
            .iter()
            .map(|(&id, name)| (id, name.clone()))
            .partition(|(id, _)| id.0 < originals);
        let mut folders = Folders { created, renamed };
        folders.created.retain(|&id, _| self.folder_pages(id) > 0);
        folders
    }

    /// Replace the layout and folder names with a saved `layout` and its `folders`, as one
    /// edit. Created folders get new ids in this draft, so a saved layout from another draft
    /// of the same snapshot fits.
    pub fn restore_folders(&mut self, layout: Layout, folders: &Folders) -> Result<(), Error> {
        let originals = self.snapshot.originals();
        let first = originals + self.snapshot.created;
        if let Some(&id) = folders.created.keys().find(|id| id.0 < originals) {
            return Err(Error::Unknown(id));
        }
        let fresh: BTreeMap<_, _> = folders
            .created
            .keys()
            .copied()
            .zip((first..).map(PlacementId))
            .collect();
        let map = |id: PlacementId| match id.is_gap() || id.0 < originals {
            true => Ok(id),
            false => fresh.get(&id).copied().ok_or(Error::Unknown(id)),
        };
        let mut next = Layout::new();
        for (list, ids) in layout {
            let list = match list {
                List::Folder(folder, page) => List::Folder(map(folder)?, page),
                other => other,
            };
            next.insert(list, ids.into_iter().map(map).collect::<Result<_, _>>()?);
        }
        let mut names = Names::new();
        for (&id, name) in &folders.renamed {
            if id.0 >= originals || !self.snapshot.folder(id) {
                return Err(Error::Unknown(id));
            }
            self.set_name(&mut names, id, folder_name(name)?);
        }
        for (id, name) in &folders.created {
            names.insert(fresh[id], folder_name(name)?);
        }
        self.snapshot.created += fresh.len();
        let result = self.commit(next, names);
        if result.is_err() {
            self.snapshot.created -= fresh.len();
        }
        result
    }

    /// The changes `restore_folders` would make, without changing this draft.
    pub fn preview_folders(
        &self,
        layout: &Layout,
        folders: &Folders,
    ) -> Result<Vec<Change>, Error> {
        // ponytail: clones the whole draft per call; cache the result if a view previews often.
        let mut scratch = self.clone();
        scratch.restore_folders(layout.clone(), folders)?;
        Ok(changes(&self.snapshot, &self.layout, &scratch.layout))
    }

    /// Something to undo or redo. Replacing the draft would lose it.
    pub fn has_history(&self) -> bool {
        !self.undo.is_empty() || !self.redo.is_empty()
    }

    pub fn undo(&mut self) -> bool {
        let Some((layout, names)) = self.undo.pop() else {
            return false;
        };
        let current = (
            std::mem::replace(&mut self.layout, layout),
            std::mem::replace(&mut self.names, names),
        );
        self.redo.push(current);
        self.revision += 1;
        true
    }

    pub fn redo(&mut self) -> bool {
        let Some((layout, names)) = self.redo.pop() else {
            return false;
        };
        let current = (
            std::mem::replace(&mut self.layout, layout),
            std::mem::replace(&mut self.names, names),
        );
        self.undo.push(current);
        self.revision += 1;
        true
    }

    /// Move a whole page to another position. The pages in between shift by one.
    pub fn move_page(&mut self, from: usize, to: usize) -> Result<(), Error> {
        let mut pages = self.pages();
        for page in [from, to] {
            if page >= pages.len() {
                return Err(Error::InvalidList(List::Page(page)));
            }
        }
        let moved = pages.remove(from);
        pages.insert(to, moved);
        self.replace_layout(self.with_pages(pages))
    }

    /// Insert an empty page so that it becomes `Page(at)`. `at` may equal the page count.
    pub fn add_page(&mut self, at: usize) -> Result<(), Error> {
        let mut pages = self.pages();
        if at > pages.len() {
            return Err(Error::InvalidList(List::Page(at)));
        }
        pages.insert(at, Vec::new());
        self.replace_layout(self.with_pages(pages))
    }

    /// Remove a page. Its items go to the end of the shelf in reading order, in the same edit.
    /// `Err(Fixed(id))` if it holds a protected record, `Err(InvalidList)` for the last page.
    pub fn delete_page(&mut self, page: usize) -> Result<(), Error> {
        let mut pages = self.pages();
        if page >= pages.len() || pages.len() == 1 {
            return Err(Error::InvalidList(List::Page(page)));
        }
        let items: Vec<_> = pages
            .remove(page)
            .into_iter()
            .filter(|id| !id.is_gap())
            .collect();
        if let Some(&id) = items.iter().find(|&&id| !self.snapshot.movable(id)) {
            return Err(Error::Fixed(id));
        }
        let mut next = self.with_pages(pages);
        next.get_mut(&List::Shelf).expect("shelf").extend(items);
        self.replace_layout(next)
    }

    pub fn page_count(&self) -> usize {
        self.pages().len()
    }

    // Page lists in order.
    fn pages(&self) -> Vec<Vec<PlacementId>> {
        self.layout
            .iter()
            .filter(|(list, _)| matches!(list, List::Page(_)))
            .map(|(_, ids)| ids.clone())
            .collect()
    }

    // The current layout with these pages, numbered from 0.
    fn with_pages(&self, pages: Vec<Vec<PlacementId>>) -> Layout {
        let mut next = self.layout.clone();
        next.retain(|list, _| !matches!(list, List::Page(_)));
        next.extend(
            pages
                .into_iter()
                .enumerate()
                .map(|(page, ids)| (List::Page(page), ids)),
        );
        next
    }

    /// Items parked on the shelf. `materialize` leaves them out, so place them before treating
    /// its result as a complete layout.
    pub fn shelf(&self) -> &[PlacementId] {
        &self.layout[&List::Shelf]
    }

    /// Discard this draft's history while keeping the same placement identities.
    pub fn reset(&mut self) {
        self.layout.clone_from(&self.snapshot.original);
        self.names.clear();
        self.undo.clear();
        self.redo.clear();
        self.revision += 1;
    }

    /// Net moves from the original, including shifts caused by other insertions or removals.
    /// Created folders are not listed. Apps moved into one are. See `folder_edits`.
    pub fn preview(&self) -> Vec<Change> {
        changes(&self.snapshot, &self.snapshot.original, &self.layout)
    }

    /// Reassemble the decoded offline fixture. This does not establish write compatibility.
    pub fn materialize(&self) -> Value {
        self.snapshot.materialize(&self.layout, &self.names)
    }

    /// The cells this draft fixes on the phone. See [`Snapshot::pins`].
    pub fn pins(&self) -> BTreeMap<usize, Pins> {
        self.snapshot.pins(&self.layout)
    }

    /// The draft fixes other cells than the phone holds, as far as this Mac knows.
    pub fn repins(&self) -> bool {
        self.pins() != self.snapshot.pins(self.snapshot.original())
    }
}

/// Every placement and its position. Gaps are skipped, but they still count in indexes.
fn positions(layout: &Layout) -> impl Iterator<Item = (PlacementId, Position)> {
    layout.iter().flat_map(|(&list, ids)| {
        ids.iter()
            .enumerate()
            .filter(|(_, id)| !id.is_gap())
            .map(move |(index, &id)| (id, Position { list, index }))
    })
}

/// Where an item sits during a move: a page cell, or an index in an ordered list.
#[derive(Clone, Copy)]
enum Place {
    Cell(List, Cell),
    Index(List, usize),
}

/// A layout being edited: pages as placed footprints, other lists as they are.
struct Work<'a> {
    snapshot: &'a Snapshot,
    before: &'a Layout,
    lists: Layout,
    pages: BTreeMap<List, Vec<(PlacementId, Cell)>>,
}

impl<'a> Work<'a> {
    fn new(draft: &'a Draft) -> Self {
        let pages = draft
            .layout
            .iter()
            .filter(|(list, _)| matches!(list, List::Page(_)))
            .map(|(&list, ids)| {
                let placed = ids.iter().copied().zip(draft.slots(list));
                (list, placed.filter(|(id, _)| !id.is_gap()).collect())
            })
            .collect();
        let mut lists = draft.layout.clone();
        lists.retain(|list, _| !matches!(list, List::Page(_)));
        Self {
            snapshot: &draft.snapshot,
            before: &draft.layout,
            lists,
            pages,
        }
    }

    fn place(&self, id: PlacementId) -> Option<Place> {
        let on_page = self.pages.iter().find_map(|(&list, placed)| {
            let (_, cell) = placed.iter().find(|(other, _)| *other == id)?;
            Some(Place::Cell(list, *cell))
        });
        on_page.or_else(|| {
            self.lists.iter().find_map(|(&list, ids)| {
                Some(Place::Index(
                    list,
                    ids.iter().position(|&other| other == id)?,
                ))
            })
        })
    }

    /// Put `id` where another item is now, replacing it. Swaps call this twice.
    fn set(&mut self, place: Place, id: PlacementId) {
        match place {
            Place::Index(list, index) => self.lists.get_mut(&list).expect("list")[index] = id,
            Place::Cell(list, cell) => {
                let (width, height) = self.snapshot.size(id);
                let placed = self.pages.get_mut(&list).expect("page");
                let entry = placed.iter_mut().find(|(_, c)| *c == cell).expect("entry");
                *entry = (
                    id,
                    Cell {
                        width,
                        height,
                        ..cell
                    },
                );
            }
        }
    }

    /// Leaving a page leaves a gap. Leaving an ordered list closes it up.
    fn take(&mut self, id: PlacementId) {
        self.pages
            .values_mut()
            .for_each(|placed| placed.retain(|(other, _)| *other != id));
        self.lists
            .values_mut()
            .for_each(|ids| ids.retain(|&other| other != id));
    }

    /// Place one widget with its top-left at `anchor`, clamped inside the grid, and displace
    /// whatever it covers.
    fn drop_widget(
        &mut self,
        id: PlacementId,
        to: Position,
        anchor: (usize, usize),
    ) -> Result<(), Error> {
        let (columns, rows) = self.snapshot.grid(to.list);
        let (width, height) = self.snapshot.size(id);
        if width > columns || height > rows {
            return Err(Error::Overflow(to.list));
        }
        let landing = Cell {
            row: anchor.0.min(rows - height),
            column: anchor.1.min(columns - width),
            width,
            height,
        };
        // Cells the widget leaves on this page, in reading order.
        let left: Vec<Cell> = match self.place(id) {
            Some(Place::Cell(list, cell)) if list == to.list => (cell.row..cell.row + cell.height)
                .flat_map(|row| {
                    (cell.column..cell.column + cell.width).map(move |column| Cell {
                        row,
                        column,
                        width: 1,
                        height: 1,
                    })
                })
                .collect(),
            _ => Vec::new(),
        };
        self.take(id);
        let placed = self.pages.get_mut(&to.list).expect("page");
        let (mut displaced, kept): (Vec<_>, Vec<_>) = placed
            .drain(..)
            .partition(|(_, cell)| grid::overlaps(cell, &landing));
        *placed = kept;
        displaced.sort_by_key(|(_, cell)| (cell.row, cell.column));
        for &(other, _) in &displaced {
            if !self.snapshot.movable(other) {
                return Err(Error::Fixed(other));
            }
            if self.snapshot.widget(other) {
                return Err(Error::UnsupportedWidget(to));
            }
        }
        placed.push((id, landing));
        for (other, old) in displaced {
            let cell = left
                .iter()
                .find(|cell| grid::free(columns, rows, placed, cell))
                .copied()
                .or_else(|| grid::nearest(columns, rows, placed, &old))
                .ok_or(Error::Overflow(to.list))?;
            placed.push((other, cell));
        }
        Ok(())
    }

    /// Folders this edit changed carry overflow on to following pages, adding one if needed,
    /// and drop emptied pages after the first. A folder left with nothing goes.
    fn finish(mut self) -> Layout {
        let (columns, rows) = self.snapshot.grid(List::Folder(PlacementId::GAP, 0));
        let folders: BTreeSet<_> = self
            .lists
            .keys()
            .filter_map(|list| match list {
                List::Folder(folder, _) => Some(*folder),
                _ => None,
            })
            .collect();
        for folder in folders {
            let lists = |layout: &Layout| -> Vec<Vec<PlacementId>> {
                (0..)
                    .map_while(|page| layout.get(&List::Folder(folder, page)).cloned())
                    .collect()
            };
            let mut pages = lists(&self.lists);
            if pages == lists(self.before) {
                continue;
            }
            self.lists
                .retain(|list, _| !matches!(list, List::Folder(other, _) if *other == folder));
            let mut page = 0;
            while page < pages.len() {
                if pages[page].len() > columns * rows {
                    let over = pages[page].split_off(columns * rows);
                    if page + 1 == pages.len() {
                        pages.push(Vec::new());
                    }
                    pages[page + 1].splice(0..0, over);
                }
                page += 1;
            }
            if pages.iter().all(Vec::is_empty) {
                self.take(folder);
                continue;
            }
            let first = pages.remove(0);
            pages.retain(|ids| !ids.is_empty());
            pages.insert(0, first);
            for (page, ids) in pages.into_iter().enumerate() {
                self.lists.insert(List::Folder(folder, page), ids);
            }
        }
        let mut layout = self.lists;
        for (list, placed) in self.pages {
            let (columns, rows) = self.snapshot.grid(list);
            layout.insert(list, grid::pad(columns, rows, &placed));
        }
        layout
    }
}

fn changes(snapshot: &Snapshot, before: &Layout, after: &Layout) -> Vec<Change> {
    // A page item's index shifts when a widget moves before it. Compare its cell instead.
    let cells = |layout: &Layout| -> BTreeMap<_, _> {
        layout
            .iter()
            .filter(|(list, _)| matches!(list, List::Page(_)))
            .flat_map(|(&list, ids)| ids.iter().copied().zip(snapshot.cells(list, ids)))
            .map(|(id, cell)| (id, (cell.row, cell.column)))
            .collect()
    };
    let (start, end) = (cells(before), cells(after));
    let original: BTreeMap<_, _> = positions(before).collect();
    positions(after)
        .filter_map(|(id, to)| {
            // A folder created in between has no earlier position.
            let from = *original.get(&id)?;
            let same = match (from.list, to.list) {
                (List::Page(_), List::Page(_)) => from.list == to.list && start[&id] == end[&id],
                // Order inside the App Library and the shelf is not part of the phone layout.
                (List::Library, List::Library) | (List::Shelf, List::Shelf) => true,
                _ => from == to,
            };
            (!same).then_some(Change { id, from, to })
        })
        .collect()
}
