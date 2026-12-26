//! Filtered draft access for a single editor share. Replace the share when replacing the draft.

use crate::{Change, Draft, Layout, List, PlacementId, Position, positions};

// A share covers the dock, pages and folders. The App Library and the shelf stay private.
fn private(list: List) -> bool {
    matches!(list, List::Library | List::Shelf)
}
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet};

// Assistants arrange apps and folders. Widgets move only by hand in the editor.
fn movable(draft: &Draft, id: PlacementId) -> bool {
    draft.snapshot().movable(id) && !draft.snapshot().widget(id)
}

fn label(draft: &Draft, id: PlacementId) -> &str {
    draft
        .folder_name(id)
        .or_else(|| {
            draft
                .snapshot()
                .record(id)
                .and_then(|item| item.as_dictionary()?.get("displayName")?.as_string())
        })
        .filter(|text| !text.is_empty())
        .unwrap_or("Unknown")
}

pub fn read(draft: &Draft, share: &str) -> Value {
    let items: Vec<_> = positions(draft.layout())
        .filter(|(_, position)| !private(position.list))
        .map(|(id, position)| {
            json!({
                "id": id, "label": label(draft, id),
                "movable": movable(draft, id), "position": position
            })
        })
        .collect();
    json!({"share": share, "revision": draft.revision(), "items": items})
}

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Request {
    share: String,
    revision: u64,
    moves: Vec<Move>,
}

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Move {
    id: PlacementId,
    to: Position,
}

fn check(draft: &Draft, current_share: &str, share: &str, revision: u64) -> Result<(), String> {
    if share.is_empty() || share != current_share || revision != draft.revision() {
        return Err("Stale share or draft revision. Read the draft again.".into());
    }
    Ok(())
}

/// Validate without changing the draft. The reviewer can drop the result to dismiss it.
pub fn prepare(draft: &Draft, share: &str, args: Value) -> Result<Pending, String> {
    const MALFORMED: &str =
        "Expected a share, revision and a nonempty array of moves with id and to.";
    let request = Request::deserialize(&args).map_err(|_| MALFORMED)?;
    // Serde also accepts positional arrays for structs and {"dock":null} for "dock".
    if request.moves.is_empty() || json!(request) != args {
        return Err(MALFORMED.into());
    }
    check(draft, share, &request.share, request.revision)?;
    let mut sources = BTreeSet::new();
    let mut targets = BTreeMap::new();
    for Move { id, to } in request.moves {
        if !movable(draft, id) {
            return Err(format!("Unknown or fixed placement {}", id.0));
        }
        if private(to.list) {
            return Err("Unknown destination list.".into());
        }
        if !sources.insert(id) || targets.insert(to, id).is_some() {
            return Err("Each placement and destination must be unique.".into());
        }
        if draft
            .layout()
            .get(&to.list)
            .and_then(|ids| ids.get(to.index))
            == Some(&id)
        {
            return Err(format!("Placement {} is already at that position.", id.0));
        }
    }
    // A source leaves a gap on a page and closes up an ordered list.
    let mut next = draft.layout().clone();
    for (list, ids) in next.iter_mut() {
        if matches!(list, List::Page(_)) {
            ids.iter_mut()
                .filter(|id| sources.contains(id))
                .for_each(|id| *id = PlacementId::GAP);
        } else {
            ids.retain(|id| !sources.contains(id));
        }
    }
    // Fill page cells and insert in ascending final slot order after removing every source.
    for (to, id) in targets {
        let ids = next.get_mut(&to.list).ok_or("Unknown destination list.")?;
        if to.index > ids.len() || matches!(to.list, List::Page(_)) && to.index == ids.len() {
            return Err("Destination index is past the end of the list.".into());
        }
        if matches!(to.list, List::Page(_)) {
            if !ids[to.index].is_gap() {
                return Err("Destination cell is not empty.".into());
            }
            ids[to.index] = id;
        } else {
            ids.insert(to.index, id);
        }
    }
    // Moves cannot create folders (their ids are unknown here) or dissolve them, but they
    // could take the last app out of one.
    let emptied = next.keys().any(|&list| {
        matches!(list, List::Folder(folder, 0) if next
            .range(list..=List::Folder(folder, usize::MAX))
            .all(|(_, ids)| ids.is_empty()))
    });
    if emptied {
        return Err("Folders can only be created or removed in the editor.".into());
    }
    let changes = draft
        .preview_layout(&next)
        .map_err(|error| error.to_string())?;
    let review = changes
        .iter()
        .map(|change| {
            json!({
                "id": change.id, "label": label(draft, change.id),
                "from": change.from, "to": change.to
            })
        })
        .collect();
    Ok(Pending {
        share: request.share,
        revision: request.revision,
        next,
        changes,
        review,
    })
}

pub struct Pending {
    share: String,
    revision: u64,
    next: Layout,
    changes: Vec<Change>,
    review: Vec<Value>,
}

impl Pending {
    pub fn revision(&self) -> u64 {
        self.revision
    }

    pub fn preview(&self) -> Value {
        json!({"share": self.share, "revision": self.revision, "changes": self.review})
    }

    pub fn changes(&self) -> &[Change] {
        &self.changes
    }

    pub fn accept(self, draft: &mut Draft, share: &str) -> Result<(), String> {
        check(draft, share, &self.share, self.revision)?;
        draft
            .replace_layout(self.next)
            .map_err(|error| error.to_string())
    }
}
