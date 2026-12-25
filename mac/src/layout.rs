use homefolio::{Draft, List, PlacementId, Position};
use plist::Value;

pub struct Slot {
    pub row: usize,
    pub column: usize,
    pub width: usize,
    pub height: usize,
}

// One extra target at the first free cell appends to the ordered list.
pub fn slots(draft: &Draft, list: List) -> Vec<Slot> {
    let (columns, rows) = draft.snapshot().grid(list);
    let mut free = vec![true; columns * rows];
    let mut slots = Vec::new();
    for cell in draft.cells(list) {
        for row in cell.row..cell.row + cell.height {
            let start = row * columns + cell.column;
            free[start..start + cell.width].fill(false);
        }
        slots.push(Slot {
            row: cell.row,
            column: cell.column,
            width: cell.width,
            height: cell.height,
        });
    }
    if let Some(next) = free.iter().position(|&available| available) {
        slots.push(Slot {
            row: next / columns,
            column: next % columns,
            width: 1,
            height: 1,
        });
    }
    slots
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
    let record = draft
        .snapshot()
        .record(id)
        .unwrap()
        .as_dictionary()
        .unwrap();
    let text = |key| {
        record
            .get(key)
            .and_then(Value::as_string)
            .filter(|s| !s.is_empty())
    };
    text("displayName")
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
        .filter(|&(_, id)| name(draft, id).to_lowercase().contains(&query))
        .map(|(pos, _)| pos)
        .collect()
}

// The target is a final index. Clamp clicks on the trailing slots and the append button
// to the actual end after removing any selected items on the destination page.
pub fn destination(draft: &Draft, selected: &[PlacementId], mut pos: Position) -> Position {
    let end = draft.layout()[&pos.list]
        .iter()
        .filter(|id| !selected.contains(id))
        .count();
    pos.index = pos.index.min(end);
    pos
}

pub fn pages(draft: &Draft, active: List) -> Vec<List> {
    draft
        .layout()
        .keys()
        .copied()
        .filter(|&list| match active {
            List::Folder(folder, _) => matches!(list, List::Folder(id, _) if id == folder),
            _ => matches!(list, List::Page(_)),
        })
        .collect()
}

pub fn page_number(list: List) -> usize {
    match list {
        List::Page(page) | List::Folder(_, page) => page,
        List::Dock => 0,
    }
}

pub fn visible_pages(draft: &Draft, active: List, columns: usize) -> Vec<List> {
    pages(draft, active)
        .into_iter()
        .skip(page_number(active) / columns * columns)
        .take(columns)
        .collect()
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
        assert_eq!(matches(&draft, "Tickets").len(), 2);
        let folder = List::Folder(travel, 0);
        let end = Position {
            list: folder,
            index: 2,
        };
        draft.move_items(&[lantern], end).unwrap();
        assert_eq!(locate(&draft, lantern), end);
        let calls = find(&draft, "Calls");
        let dock_end = destination(
            &draft,
            &[calls],
            Position {
                list: List::Dock,
                index: 2,
            },
        );
        assert_eq!(dock_end.index, 1);
        draft.move_items(&[calls], dock_end).unwrap();
        assert!(draft.undo() && draft.undo());
        assert!(draft.preview().is_empty());
        assert!(draft.redo() && draft.redo());
        assert_eq!(locate(&draft, calls), dock_end);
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
    fn only_actual_free_space_gets_an_append_target() {
        let mut draft = sample::load();
        let page = List::Page(0);
        let source = List::Page(3);
        let free = 24
            - draft
                .cells(page)
                .iter()
                .map(|cell| cell.width * cell.height)
                .sum::<usize>();
        let incoming = draft.layout()[&source][..free].to_vec();
        let target = Position {
            list: page,
            index: draft.layout()[&page].len(),
        };
        draft.move_items(&incoming, target).unwrap();
        assert_eq!(slots(&draft, page).len(), draft.layout()[&page].len());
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
        let empty = slots(&draft, List::Dock);
        assert_eq!(empty.len(), 1);
        assert_eq!((empty[0].row, empty[0].column), (0, 0));
    }

    #[test]
    fn resizing_keeps_the_active_page_in_view() {
        let draft = sample::load();
        let current = List::Page(5);
        assert_eq!(visible_pages(&draft, current, 1), [current]);
        assert_eq!(visible_pages(&draft, current, 2), [List::Page(4), current]);
        let folder = draft.layout()[&List::Page(0)][0];
        assert_eq!(
            visible_pages(&draft, List::Folder(folder, 1), 3),
            [List::Folder(folder, 0), List::Folder(folder, 1)]
        );
    }
}
