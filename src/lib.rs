//! Draft edits use icon lists. Page lists also hold gap entries, one per free cell, so that
//! first-fit packing of a page list gives every item its cell.

use plist::Value;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

mod grid;
pub mod proposals;
mod snapshot;
pub mod usb;
pub use snapshot::{SIDE_COLUMNS, Snapshot};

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

pub struct Draft {
    snapshot: Snapshot,
    layout: Layout,
    revision: u64,
    undo: Vec<Layout>,
    redo: Vec<Layout>,
}

impl Draft {
    pub fn new(snapshot: Snapshot) -> Self {
        Self {
            layout: snapshot.original.clone(),
            snapshot,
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
        let (list, index) = self
            .layout
            .iter()
            .find_map(|(&list, ids)| Some((list, ids.iter().position(|&other| other == id)?)))
            .ok_or(Error::Unknown(id))?;
        let here = Position { list, index };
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

    /// Commit the complete arrangement as one undoable edit.
    pub fn replace_layout(&mut self, next: Layout) -> Result<(), Error> {
        let next = self.snapshot.settle(&next)?;
        if next != self.layout {
            self.undo.push(std::mem::replace(&mut self.layout, next));
            self.redo.clear();
            self.revision += 1;
        }
        Ok(())
    }

    /// Something to undo or redo. Replacing the draft would lose it.
    pub fn has_history(&self) -> bool {
        !self.undo.is_empty() || !self.redo.is_empty()
    }

    pub fn undo(&mut self) -> bool {
        let Some(previous) = self.undo.pop() else {
            return false;
        };
        self.redo
            .push(std::mem::replace(&mut self.layout, previous));
        self.revision += 1;
        true
    }

    pub fn redo(&mut self) -> bool {
        let Some(next) = self.redo.pop() else {
            return false;
        };
        self.undo.push(std::mem::replace(&mut self.layout, next));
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
        self.undo.clear();
        self.redo.clear();
        self.revision += 1;
    }

    /// Net moves from the original, including shifts caused by other insertions or removals.
    pub fn preview(&self) -> Vec<Change> {
        changes(&self.snapshot, &self.snapshot.original, &self.layout)
    }

    /// Reassemble the decoded offline fixture. This does not establish write compatibility.
    pub fn materialize(&self) -> Value {
        self.snapshot.materialize(&self.layout)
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

    fn finish(self) -> Layout {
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
            let from = original[&id];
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
