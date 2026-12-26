//! Draft edits use ordered icon lists and make no assumptions about hidden pages or gaps.

use plist::Value;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

pub mod proposals;
mod snapshot;
pub mod usb;
pub use snapshot::{SIDE_COLUMNS, Snapshot};

/// An occurrence in one snapshot, independent of its label, bundle or current position.
#[derive(Clone, Copy, Debug, Deserialize, Eq, Ord, PartialEq, PartialOrd, Serialize)]
pub struct PlacementId(usize);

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

    /// Cells in list order, plus one append target at the first free cell if space remains.
    pub fn slots(&self, list: List) -> Vec<Cell> {
        let Some(ids) = self.layout.get(&list) else {
            return Vec::new();
        };
        self.snapshot.pack(list, ids).expect("validated layout")
    }

    /// Insert at the final index after removal. A failed or unchanged move keeps both history stacks.
    pub fn move_item(&mut self, id: PlacementId, to: Position) -> Result<(), Error> {
        self.move_items(&[id], to)
    }

    fn proposal(&self, ids: &[PlacementId], to: Position) -> Result<Layout, Error> {
        let mut next = self.layout.clone();
        for items in next.values_mut() {
            items.retain(|item| !ids.contains(item));
        }
        let target = next.get_mut(&to.list).ok_or(Error::InvalidList(to.list))?;
        if to.index > target.len() {
            return Err(Error::InvalidPosition(to));
        }
        target.splice(to.index..to.index, ids.iter().copied());
        Ok(next)
    }

    /// Preview only the difference from the current draft. No history is changed.
    pub fn preview_move(&self, ids: &[PlacementId], to: Position) -> Result<Vec<Change>, Error> {
        self.preview_layout(&self.proposal(ids, to)?)
    }

    /// Insert the selection in the given order, as a single undoable change.
    pub fn move_items(&mut self, ids: &[PlacementId], to: Position) -> Result<(), Error> {
        self.replace_layout(self.proposal(ids, to)?)
    }

    /// Validate a proposed arrangement of this snapshot's placements without changing history.
    pub fn preview_layout(&self, next: &Layout) -> Result<Vec<Change>, Error> {
        self.snapshot.validate(next)?;
        Ok(changes(&self.layout, next))
    }

    /// Commit the complete arrangement as one undoable edit.
    pub fn replace_layout(&mut self, next: Layout) -> Result<(), Error> {
        self.snapshot.validate(&next)?;
        if next != self.layout {
            self.undo.push(std::mem::replace(&mut self.layout, next));
            self.redo.clear();
            self.revision += 1;
        }
        Ok(())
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
        let mut pages: Vec<_> = self
            .layout
            .iter()
            .filter(|(list, _)| matches!(list, List::Page(_)))
            .map(|(_, ids)| ids.clone())
            .collect();
        for page in [from, to] {
            if page >= pages.len() {
                return Err(Error::InvalidList(List::Page(page)));
            }
        }
        let moved = pages.remove(from);
        pages.insert(to, moved);
        let mut next = self.layout.clone();
        for (page, ids) in pages.into_iter().enumerate() {
            next.insert(List::Page(page), ids);
        }
        self.replace_layout(next)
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
        changes(&self.snapshot.original, &self.layout)
    }

    /// Reassemble the decoded offline fixture. This does not establish write compatibility.
    pub fn materialize(&self) -> Value {
        self.snapshot.materialize(&self.layout)
    }
}

fn positions(layout: &Layout) -> impl Iterator<Item = (PlacementId, Position)> {
    layout.iter().flat_map(|(&list, ids)| {
        ids.iter()
            .enumerate()
            .map(move |(index, &id)| (id, Position { list, index }))
    })
}

fn changes(before: &Layout, after: &Layout) -> Vec<Change> {
    let original: BTreeMap<_, _> = positions(before).collect();
    positions(after)
        .filter_map(|(id, to)| {
            let from = original[&id];
            // Order inside the App Library and the shelf is not part of the phone layout.
            let side = from.list == to.list && matches!(to.list, List::Library | List::Shelf);
            (from != to && !side).then_some(Change { id, from, to })
        })
        .collect()
}
