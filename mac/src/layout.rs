use homefolio::{Cell, Draft, List, PlacementId, Position, Snapshot};
use plist::{Dictionary, Value};

/// A phone with an empty dock, then one list of records per page. With one empty page it
/// stands in while a window has no layout. Tests fill it with invented records.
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
    Draft::new(Snapshot::parse(source.into()).expect("valid empty or test phone"))
}

// A folder owns its pages even when its placement moves to the dock.
pub fn locate(draft: &Draft, id: PlacementId) -> Position {
    draft
        .layout()
        .iter()
        .find_map(|(&list, ids)| {
            ids.iter()
                .position(|&item| item == id)
                .map(|index| Position { list, index })
        })
        .expect("placed item")
}

pub fn name(draft: &Draft, id: PlacementId) -> &str {
    if id.is_gap() {
        return "Empty";
    }
    if let Some(name) = draft.folder_name(id) {
        return name;
    }
    // A created folder that is no longer in the layout has no record.
    let Some(record) = draft.snapshot().record(id).and_then(Value::as_dictionary) else {
        return "Folder";
    };
    let text = |key| {
        record
            .get(key)
            .and_then(Value::as_string)
            .filter(|s| !s.is_empty())
    };
    text("displayName")
        .or_else(|| owner(draft, id).map(|app| name(draft, app)))
        .or_else(|| text("bundleIdentifier"))
        .or_else(|| text("displayIdentifier"))
        .or_else(|| text("containerBundleIdentifier"))
        .unwrap_or_else(|| {
            if record.contains_key("elements") {
                "Stack"
            } else if record.contains_key("iconLists") {
                "Folder"
            } else {
                "Unknown"
            }
        })
}

// The app a widget belongs to. A stack belongs to the app of its first widget.
pub fn container(draft: &Draft, id: PlacementId) -> Option<&str> {
    let record = draft.snapshot().record(id)?.as_dictionary()?;
    let first = record
        .get("elements")
        .and_then(Value::as_array)
        .and_then(|elements| elements.first()?.as_dictionary());
    [Some(record), first]
        .into_iter()
        .flatten()
        .flat_map(|r| {
            [
                r.get("containerBundleIdentifier"),
                r.get("bundleIdentifier"),
            ]
        })
        .find_map(|value| value?.as_string().filter(|s| !s.is_empty()))
}

// The placed or installed app that owns a widget, found by bundle identifier.
pub fn owner(draft: &Draft, id: PlacementId) -> Option<PlacementId> {
    let snapshot = draft.snapshot();
    if !snapshot.widget(id) {
        return None;
    }
    let bundle = container(draft, id)?;
    draft.layout().values().flatten().copied().find(|&app| {
        !app.is_gap()
            && !snapshot.widget(app)
            && snapshot
                .record(app)
                .and_then(Value::as_dictionary)
                .and_then(|r| r.get("bundleIdentifier")?.as_string())
                == Some(bundle)
    })
}

pub fn matches(draft: &Draft, query: &str) -> Vec<Position> {
    let query = query.trim().to_lowercase();
    if query.is_empty() {
        return Vec::new();
    }
    draft
        .layout()
        .iter()
        .flat_map(|(&list, ids)| {
            ids.iter()
                .enumerate()
                .map(move |(index, &id)| (Position { list, index }, id))
        })
        .filter(|&(_, id)| !id.is_gap() && name(draft, id).to_lowercase().contains(&query))
        .map(|(pos, _)| pos)
        .collect()
}

// Every page entry is a cell, so page targets pass through. In ordered lists the append
// slot is the end: the full length for one item moving to the dock or a folder, which the
// model appends, otherwise the length after the selection leaves.
pub fn destination(draft: &Draft, selected: &[PlacementId], mut pos: Position) -> Position {
    let ids = &draft.layout()[&pos.list];
    let end = match (pos.list, selected) {
        (List::Page(_), _) => return pos,
        (List::Dock | List::Folder(..), [_]) => ids.len(),
        _ => ids.iter().filter(|id| !selected.contains(id)).count(),
    };
    pos.index = pos.index.min(end);
    pos
}

pub fn vertical_neighbor(slots: &[Cell], index: usize, down: bool) -> usize {
    let from = &slots[index];
    let row = if down {
        from.row + from.height
    } else {
        from.row.saturating_sub(1)
    };
    slots
        .iter()
        .position(|cell| {
            (cell.row..cell.row + cell.height).contains(&row)
                && (cell.column..cell.column + cell.width).contains(&from.column)
        })
        .unwrap_or(index)
}

// The pages of the Home Screen, or of the folder `of` names.
pub fn pages(draft: &Draft, of: List) -> Vec<List> {
    draft
        .layout()
        .keys()
        .copied()
        .filter(|&list| match of {
            List::Folder(folder, _) => matches!(list, List::Folder(id, _) if id == folder),
            _ => matches!(list, List::Page(_)),
        })
        .collect()
}

pub fn page_number(list: List) -> usize {
    match list {
        List::Page(page) | List::Folder(_, page) => page,
        List::Dock | List::Library | List::Shelf => 0,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sample;
    use homefolio::Error;

    #[test]
    fn search_across_pages_move_to_folder_and_dock_then_undo() {
        let mut draft = sample::load();
        let find = |draft: &Draft, query: &str| {
            let at = matches(draft, query)[0];
            draft.layout()[&at.list][at.index]
        };
        let lantern = find(&draft, "lAnTeRn");
        let travel = find(&draft, "Travel");
        assert_eq!(locate(&draft, lantern).list, List::Page(7));
        // Two apps, and the two widgets that read as the first of them.
        assert_eq!(matches(&draft, "Tickets").len(), 4);
        let folder = List::Folder(travel, 0);
        let end = Position {
            list: folder,
            index: 2,
        };
        draft.move_items(&[lantern], end).unwrap();
        assert_eq!(locate(&draft, lantern), end);
        let calls = find(&draft, "Calls");
        let maps = draft.layout()[&List::Dock][1];
        let dock_end = Position {
            list: List::Dock,
            index: 2,
        };
        // One item appends at the full length. A selection lands after what stays.
        assert_eq!(destination(&draft, &[calls], dock_end), dock_end);
        assert_eq!(destination(&draft, &[calls, maps], dock_end).index, 0);
        draft.move_items(&[calls], dock_end).unwrap();
        assert!(draft.undo() && draft.undo());
        assert!(draft.preview().is_empty());
        assert!(draft.redo() && draft.redo());
        let at_end = Position {
            list: List::Dock,
            index: 1,
        };
        assert_eq!(locate(&draft, calls), at_end);
        // Page targets are cells and pass through.
        let late = Position {
            list: List::Page(0),
            index: 20,
        };
        assert_eq!(destination(&draft, &[calls], late), late);
    }

    #[test]
    fn multi_selection_preview_blocks_overflow_and_tracks_shifts_without_commit() {
        let mut draft = sample::load();
        let selected = draft.layout()[&List::Page(0)][3..5].to_vec();
        let full = List::Page(3);
        assert_eq!(
            draft.preview_move(
                &selected,
                Position {
                    list: full,
                    index: 0
                }
            ),
            Err(Error::Overflow(full))
        );
        let target = Position {
            list: List::Dock,
            index: 0,
        };
        let moves = draft.preview_move(&selected, target).unwrap();
        assert!(moves.len() > selected.len());
        assert!(draft.preview().is_empty());
        draft.move_items(&selected, target).unwrap();
        assert_eq!(draft.preview(), moves);
        assert!(draft.undo() && draft.preview().is_empty());
    }

    #[test]
    fn pages_target_every_cell_and_only_ordered_lists_get_an_append_target() {
        let mut draft = sample::load();
        let page = List::Page(0);
        let source = List::Page(3);
        let (columns, rows) = draft.snapshot().grid(page);
        let slots = draft.slots(page);
        assert_eq!(slots.len(), draft.layout()[&page].len());
        let area: usize = slots.iter().map(|cell| cell.width * cell.height).sum();
        assert_eq!(area, columns * rows);
        let ids = &draft.layout()[&page];
        let first = ids.iter().position(|id| id.is_gap()).unwrap();
        let free = ids.iter().filter(|id| id.is_gap()).count();
        let incoming = draft.layout()[&source][..free].to_vec();
        let target = Position {
            list: page,
            index: first,
        };
        draft.move_items(&incoming, target).unwrap();
        assert!(draft.layout()[&page].iter().all(|id| !id.is_gap()));
        let end = Position {
            list: page,
            index: draft.layout()[&page].len(),
        };
        let extra = draft.layout()[&source][free];
        assert_eq!(
            draft.preview_move(&[extra], end),
            Err(Error::Overflow(page))
        );
        let dock = draft.layout()[&List::Dock].clone();
        draft
            .move_items(
                &dock,
                Position {
                    list: source,
                    index: 0,
                },
            )
            .unwrap();
        let empty = draft.slots(List::Dock);
        assert_eq!(empty.len(), 1);
        assert_eq!((empty[0].row, empty[0].column), (0, 0));
    }
}
