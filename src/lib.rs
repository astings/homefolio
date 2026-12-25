//! Offline edits to ordered icon lists. No device I/O or assumptions about hidden pages or gaps.

use plist::Value;
use std::collections::BTreeMap;

mod snapshot;
pub mod usb;
pub use snapshot::Snapshot;

/// An occurrence in one snapshot, independent of its label, bundle or current position.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub struct PlacementId(usize);

/// Page numbers and indexes are zero-based. Folder pages follow the folder's placement ID.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub enum List {
    Dock,
    Page(usize),
    Folder(PlacementId, usize),
}

pub type Layout = BTreeMap<List, Vec<PlacementId>>;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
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
    undo: Vec<Layout>,
    redo: Vec<Layout>,
}

impl Draft {
    pub fn new(snapshot: Snapshot) -> Self {
        Self {
            layout: snapshot.original.clone(),
            snapshot,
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

    /// Insert at the final index after removal. A failed or unchanged move keeps both history stacks.
    pub fn move_item(&mut self, id: PlacementId, to: Position) -> Result<(), Error> {
        let mut next = self.layout.clone();
        let source = next
            .values_mut()
            .find(|items| items.contains(&id))
            .ok_or(Error::Unknown(id))?;
        source.retain(|&item| item != id);
        let target = next.get_mut(&to.list).ok_or(Error::InvalidList(to.list))?;
        if to.index > target.len() {
            return Err(Error::InvalidPosition(to));
        }
        target.insert(to.index, id);
        if next != self.layout {
            self.snapshot.validate(&next)?;
            self.undo.push(std::mem::replace(&mut self.layout, next));
            self.redo.clear();
        }
        Ok(())
    }

    pub fn undo(&mut self) -> bool {
        let Some(previous) = self.undo.pop() else {
            return false;
        };
        self.redo
            .push(std::mem::replace(&mut self.layout, previous));
        true
    }

    pub fn redo(&mut self) -> bool {
        let Some(next) = self.redo.pop() else {
            return false;
        };
        self.undo.push(std::mem::replace(&mut self.layout, next));
        true
    }

    /// Net moves from the original, including shifts caused by other insertions or removals.
    pub fn preview(&self) -> Vec<Change> {
        let mut changes = Vec::new();
        for (&list, ids) in &self.layout {
            for (index, &id) in ids.iter().enumerate() {
                let from = self.snapshot.original_position(id);
                let to = Position { list, index };
                if from != to {
                    changes.push(Change { id, from, to });
                }
            }
        }
        changes
    }

    /// Reassemble the decoded offline fixture. This does not establish write compatibility.
    pub fn materialize(&self) -> Value {
        self.snapshot.materialize(&self.layout)
    }
}
