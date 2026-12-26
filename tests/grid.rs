use homefolio::{
    Cell, Draft, Error, Layout,
    List::{self, Dock, Folder, Library, Page, Shelf},
    PlacementId, Position, Snapshot,
};
use plist::Value;

fn fixture() -> Value {
    Value::from_reader_xml(&include_bytes!("fixtures/phone.plist")[..]).unwrap()
}

fn draft() -> Draft {
    Draft::new(Snapshot::parse(fixture()).unwrap())
}

fn at(list: List, index: usize) -> Position {
    Position { list, index }
}

// The page and top-left cell of a placement.
fn place(draft: &Draft, id: PlacementId) -> (List, usize, usize) {
    let (list, index) = draft
        .layout()
        .iter()
        .find_map(|(l, ids)| Some((*l, ids.iter().position(|&i| i == id)?)))
        .unwrap();
    let cell = draft.slots(list)[index];
    (list, cell.row, cell.column)
}

// The entry index whose cell starts at (row, column).
fn entry(draft: &Draft, list: List, row: usize, column: usize) -> usize {
    draft
        .slots(list)
        .iter()
        .position(|c| (c.row, c.column) == (row, column))
        .unwrap()
}

fn unchanged(draft: &Draft, layout: &Layout, revision: u64) {
    assert_eq!(draft.layout(), layout);
    assert_eq!(draft.revision(), revision);
}

#[test]
fn original_pages_are_padded_and_round_trip() {
    let mut draft = draft();
    let (columns, rows) = draft.snapshot().grid(Page(0));
    for (list, ids) in draft.layout() {
        if !matches!(list, Page(_)) {
            assert!(ids.iter().all(|id| !id.is_gap()));
            continue;
        }
        let covered: usize = draft.slots(*list).iter().map(|c| c.width * c.height).sum();
        assert_eq!(covered, columns * rows, "{list:?} is fully padded");
        assert_eq!(draft.slots(*list).len(), ids.len());
    }
    assert_eq!(draft.materialize(), fixture());
    assert!(draft.preview().is_empty());

    // An unpadded or sparsely padded list draws the same and is stored padded.
    let mut sparse = draft.layout().clone();
    for (list, ids) in sparse.iter_mut() {
        if matches!(list, Page(_)) {
            let last = ids.iter().rposition(|id| !id.is_gap()).unwrap();
            ids.truncate(last + 1);
        }
    }
    assert!(draft.preview_layout(&sparse).unwrap().is_empty());
    let (layout, revision) = (draft.layout().clone(), draft.revision());
    draft.replace_layout(sparse).unwrap();
    unchanged(&draft, &layout, revision);
    assert_eq!(draft.snapshot().size(PlacementId::GAP), (1, 1));
    let gap = Layout::from([(Dock, vec![PlacementId::GAP])]);
    assert!(draft.preview_layout(&gap).is_err());
}

#[test]
fn an_app_dropped_on_a_gap_moves_alone_and_undoes() {
    let mut draft = draft();
    let before = draft.layout().clone();
    let page = &before[&Page(0)];
    let maps = *page
        .iter()
        .find(|id| {
            !id.is_gap() && draft.snapshot().size(**id) == (1, 1) && draft.snapshot().movable(**id)
        })
        .unwrap();
    let gap = page.iter().rposition(|id| id.is_gap()).unwrap();
    let cell = draft.slots(Page(0))[gap];
    draft.move_item(maps, at(Page(0), gap)).unwrap();
    let after = draft.layout()[&Page(0)].clone();
    let index = after.iter().position(|&id| id == maps).unwrap();
    let landed = draft.slots(Page(0))[index];
    assert_eq!((landed.row, landed.column), (cell.row, cell.column));
    assert_eq!(draft.preview().len(), 1, "nothing else moved");
    assert!(draft.undo());
    assert_eq!(draft.layout(), &before);
    assert!(draft.redo());
    assert_eq!(draft.layout()[&Page(0)], after);
}

#[test]
fn dropping_an_app_on_an_app_swaps_within_across_pages_and_with_the_dock() {
    let mut draft = draft();
    // The fixture's second page holds no app, so place the App Library app there first.
    let unplaced = draft.layout()[&Library][0];
    let gap = draft.layout()[&Page(1)].iter().position(|id| id.is_gap());
    draft
        .move_item(unplaced, at(Page(1), gap.unwrap()))
        .unwrap();
    let apps = |draft: &Draft, list| -> Vec<_> {
        draft.layout()[&list]
            .iter()
            .copied()
            .filter(|&id| {
                !id.is_gap() && draft.snapshot().movable(id) && draft.snapshot().size(id) == (1, 1)
            })
            .collect()
    };
    for (a, b) in [
        (apps(&draft, Page(0))[0], apps(&draft, Page(0))[1]),
        (apps(&draft, Page(0))[0], apps(&draft, Page(1))[0]),
        (apps(&draft, Page(1))[0], apps(&draft, Dock)[0]),
    ] {
        let (from, to) = (place(&draft, a), place(&draft, b));
        let target = draft.layout()[&to.0].iter().position(|&i| i == b).unwrap();
        draft.move_item(a, at(to.0, target)).unwrap();
        assert_eq!(place(&draft, a), to);
        assert_eq!(place(&draft, b), from);
        let back = draft.layout()[&from.0]
            .iter()
            .position(|&i| i == b)
            .unwrap();
        assert_eq!(draft.preview_move(&[a], at(from.0, back)).unwrap().len(), 2);
        assert!(draft.undo());
        assert_eq!((place(&draft, a), place(&draft, b)), (from, to));
    }
}

#[test]
fn a_widget_moves_one_row_down_and_displaced_apps_take_the_cells_it_left() {
    let mut draft = draft();
    let page = draft.layout()[&Page(0)].clone();
    let (widget, maps) = (page[1], page[2]);
    let calls = draft.layout()[&Dock][0];
    // Put two apps in the row under the 2 x 2 widget at row 0, column 1.
    draft
        .move_item(calls, at(Page(0), entry(&draft, Page(0), 2, 1)))
        .unwrap();
    draft
        .move_item(maps, at(Page(0), entry(&draft, Page(0), 2, 2)))
        .unwrap();
    let before = draft.layout().clone();
    let cells: Vec<_> = before
        .values()
        .flatten()
        .filter(|id| !id.is_gap())
        .map(|&id| (id, place(&draft, id)))
        .collect();
    draft.nudge(widget, 1, 0).unwrap();
    assert_eq!(place(&draft, widget), (Page(0), 1, 1));
    assert_eq!(place(&draft, calls), (Page(0), 0, 1));
    assert_eq!(place(&draft, maps), (Page(0), 0, 2));
    // Only the widget and the two displaced apps changed cell.
    let moved = |changes: Vec<homefolio::Change>| -> Vec<_> {
        let mut ids: Vec<_> = changes.into_iter().map(|change| change.id).collect();
        ids.sort();
        ids
    };
    let mut expected = vec![widget, calls, maps];
    expected.sort();
    assert_eq!(moved(draft.preview_layout(&before).unwrap()), expected);
    for (id, cell) in cells {
        if ![widget, calls, maps].contains(&id) {
            assert_eq!(place(&draft, id), cell, "{id:?} stayed");
        }
    }
    assert!(draft.undo());
    assert_eq!(draft.layout(), &before);

    // Off the page's top edge is refused. Off the right edge it goes to the next page.
    let revision = draft.revision();
    assert!(draft.nudge(widget, -1, 0).is_err());
    unchanged(&draft, &before, revision);
    let folder = page[0];
    draft.nudge(folder, 0, -1).unwrap_err();
    unchanged(&draft, &before, revision);
    // A widget two rows down, or on another page, shifts the indexes of items after it in
    // reading order. Those items keep their cells and are not reported.
    let mut fresh = Draft::new(Snapshot::parse(fixture()).unwrap());
    fresh.nudge(widget, 2, 0).unwrap();
    assert_eq!(moved(fresh.preview()), [widget]);
    let mut fresh = Draft::new(Snapshot::parse(fixture()).unwrap());
    let low = at(Page(1), entry(&fresh, Page(1), 3, 0));
    fresh.move_item(widget, low).unwrap();
    assert_eq!(moved(fresh.preview()), [widget]);
    assert_eq!(
        moved(fresh.preview_move(&[widget], at(Page(0), 1)).unwrap()),
        [widget]
    );

    draft.nudge(calls, 1, 3).unwrap();
    assert_eq!(place(&draft, calls), (Page(1), 3, 0));
    assert!(!draft.preview().is_empty());
    assert!(draft.undo());
    assert_eq!(draft.layout(), &before);
}

#[test]
fn a_widget_on_a_full_page_or_over_a_protected_record_is_refused() {
    let mut phone = fixture();
    phone.as_dictionary_mut().unwrap()["metrics"]
        .as_dictionary_mut()
        .unwrap()["homeScreenIconRows"] = 4.into();
    let mut draft = Draft::new(Snapshot::parse(phone).unwrap());
    let widget = draft.layout()[&Page(0)][1];
    let opaque = draft.layout()[&Page(1)][2];
    let folder = draft.layout()[&Page(0)][0];
    let mut apps: Vec<_> = draft.layout()[&Dock].clone();
    apps.extend(&draft.layout()[&Folder(folder, 0)]);
    apps.extend(&draft.layout()[&Library]);
    apps.push(draft.layout()[&Page(0)][2]);
    apps.push(draft.layout()[&Folder(folder, 1)][0]);
    let end = |draft: &Draft| at(Page(1), draft.layout()[&Page(1)].len());
    let overflow = loop {
        let app = apps.remove(0);
        let layout = draft.layout().clone();
        let revision = draft.revision();
        match draft.move_items(&[app], end(&draft)) {
            Ok(()) => continue,
            Err(error) => {
                unchanged(&draft, &layout, revision);
                break error;
            }
        }
    };
    assert_eq!(overflow, Error::Overflow(Page(1)));
    assert!(draft.layout()[&Page(1)].iter().all(|id| !id.is_gap()));

    let (layout, revision) = (draft.layout().clone(), draft.revision());
    let on_apps = at(Page(1), entry(&draft, Page(1), 2, 2));
    assert_eq!(
        draft.move_item(widget, on_apps),
        Err(Error::Overflow(Page(1)))
    );
    unchanged(&draft, &layout, revision);
    // Clamped to rows 2 and 3, the footprint covers the opaque record at row 2, column 1.
    let low = at(Page(1), entry(&draft, Page(1), 3, 1));
    assert_eq!(draft.move_item(widget, low), Err(Error::Fixed(opaque)));
    assert_eq!(
        draft.move_item(widget, at(Page(1), 2)),
        Err(Error::Fixed(opaque))
    );
    unchanged(&draft, &layout, revision);
    assert!(draft.undo());
    assert_ne!(draft.layout(), &layout);
}

#[test]
fn an_app_dropped_on_a_widget_is_refused() {
    let mut draft = draft();
    let (layout, revision) = (draft.layout().clone(), draft.revision());
    let calls = draft.layout()[&Dock][0];
    let maps = draft.layout()[&Page(0)][2];
    for (id, to) in [(calls, at(Page(0), 1)), (maps, at(Page(1), 0))] {
        assert!(matches!(
            draft.move_item(id, to),
            Err(Error::UnsupportedWidget(_))
        ));
        unchanged(&draft, &layout, revision);
    }
}

#[test]
fn close_gaps_packs_one_page_only() {
    let mut draft = draft();
    let calls = draft.layout()[&Dock][0];
    let gap = draft.layout()[&Page(0)]
        .iter()
        .rposition(|id| id.is_gap())
        .unwrap();
    draft.move_item(calls, at(Page(0), gap)).unwrap();
    let before = draft.layout().clone();
    draft.close_gaps(0).unwrap();
    let page = &draft.layout()[&Page(0)];
    let last = page.iter().rposition(|id| !id.is_gap()).unwrap();
    assert!(page[..last].iter().all(|id| !id.is_gap()));
    assert_eq!(place(&draft, calls), (Page(0), 1, 0));
    assert_eq!(draft.layout()[&Page(1)], before[&Page(1)]);
    let revision = draft.revision();
    draft.close_gaps(0).unwrap();
    assert_eq!(draft.revision(), revision, "already packed");
    assert_eq!(draft.close_gaps(9), Err(Error::InvalidList(Page(9))));
    assert!(draft.undo());
    assert_eq!(draft.layout(), &before);
}

#[test]
fn several_apps_fill_the_target_and_following_free_cells() {
    let mut draft = draft();
    let before = draft.layout().clone();
    let calls = draft.layout()[&Dock][0];
    let unplaced = draft.layout()[&Library][0];
    // Two apps on the second page, then both to the gap at row 1, column 0 of the first.
    draft
        .move_items(
            &[calls, unplaced],
            at(Page(1), entry(&draft, Page(1), 3, 0)),
        )
        .unwrap();
    assert_eq!(place(&draft, calls), (Page(1), 3, 0));
    assert_eq!(place(&draft, unplaced), (Page(1), 3, 1));
    let target = at(Page(0), entry(&draft, Page(0), 1, 0));
    let proposed = draft.proposed(&[calls, unplaced], target).unwrap();
    let cells: Vec<Cell> = draft.cells(Page(0), &proposed[&Page(0)]);
    assert_eq!(cells.len(), proposed[&Page(0)].len());
    draft.move_items(&[calls, unplaced], target).unwrap();
    assert_eq!(draft.layout(), &proposed);
    assert_eq!(place(&draft, calls), (Page(0), 1, 0));
    // Columns 1 and 2 of row 1 sit under the widget. The next free cell is column 3.
    assert_eq!(place(&draft, unplaced), (Page(0), 1, 3));
    assert!(draft.undo() && draft.undo());
    assert_eq!(draft.layout(), &before);
}

#[test]
fn adding_a_page_shifts_later_pages_and_undoes() {
    let mut draft = draft();
    let before = draft.layout().clone();
    let empty = draft.layout().clone();
    assert_eq!(draft.page_count(), 2);
    for at in [0, 1, 2] {
        draft.add_page(at).unwrap();
        assert_eq!(draft.page_count(), 3);
        let page = &draft.layout()[&Page(at)];
        assert!(page.iter().all(|id| id.is_gap()), "page {at} is empty");
        for old in 0..2 {
            let new = if old < at { old } else { old + 1 };
            assert_eq!(draft.layout()[&Page(new)], before[&Page(old)]);
        }
        // Items on later pages report their new page number.
        assert_eq!(draft.preview().is_empty(), at == 2);
        assert!(draft.undo());
        assert_eq!(draft.layout(), &empty);
        assert!(draft.redo());
        assert!(draft.undo());
    }
    let (layout, revision) = (draft.layout().clone(), draft.revision());
    assert_eq!(draft.add_page(3), Err(Error::InvalidList(Page(3))));
    unchanged(&draft, &layout, revision);
}

#[test]
fn deleting_a_page_sends_its_items_to_the_shelf_in_one_step() {
    let mut draft = draft();
    let before = draft.layout().clone();
    // An empty page disappears.
    draft.add_page(1).unwrap();
    draft.delete_page(1).unwrap();
    assert_eq!(draft.layout(), &before);
    assert_eq!(draft.materialize(), fixture());
    // A page with items: folder, small widget and Maps, in reading order.
    let items: Vec<_> = before[&Page(0)]
        .iter()
        .copied()
        .filter(|id| !id.is_gap())
        .collect();
    assert_eq!(items.len(), 3);
    draft.delete_page(0).unwrap();
    assert_eq!(draft.shelf(), items);
    assert_eq!(draft.page_count(), 1);
    assert_eq!(draft.layout()[&Page(0)], before[&Page(1)]);
    let shelved: Vec<_> = draft
        .preview()
        .into_iter()
        .filter(|c| c.to.list == Shelf)
        .collect();
    assert_eq!(shelved.len(), 3);
    assert!(draft.undo());
    assert_eq!(draft.layout(), &before);
    assert!(draft.redo());
    // The last page is refused, and so is a page that does not exist.
    let (layout, revision) = (draft.layout().clone(), draft.revision());
    assert_eq!(draft.delete_page(0), Err(Error::InvalidList(Page(0))));
    assert_eq!(draft.delete_page(4), Err(Error::InvalidList(Page(4))));
    unchanged(&draft, &layout, revision);
}

#[test]
fn a_page_holding_a_protected_record_cannot_be_deleted() {
    let mut draft = draft();
    let protected = *draft.layout()[&Page(1)]
        .iter()
        .find(|id| !id.is_gap() && !draft.snapshot().movable(**id))
        .unwrap();
    let (layout, revision) = (draft.layout().clone(), draft.revision());
    assert_eq!(draft.delete_page(1), Err(Error::Fixed(protected)));
    unchanged(&draft, &layout, revision);
    // Pages may still move and be added around it. The records keep their cells.
    draft.add_page(0).unwrap();
    draft.move_page(2, 0).unwrap();
    assert_eq!(draft.layout()[&Page(0)], layout[&Page(1)]);
    assert_eq!(draft.delete_page(0), Err(Error::Fixed(protected)));
    draft.delete_page(1).unwrap();
    assert_eq!(draft.page_count(), 2);
    assert!(draft.shelf().is_empty());
}

#[test]
fn materialize_writes_the_pages_that_exist() {
    let mut draft = draft();
    draft.add_page(2).unwrap();
    let value = draft.materialize();
    let lists = value.as_dictionary().unwrap()["iconState"]
        .as_array()
        .unwrap();
    assert_eq!(lists.len(), 4, "dock and three pages");
    assert_eq!(lists[3], Value::Array(Vec::new()));
    // A layout with a hole in the page keys is refused.
    let mut holes = draft.layout().clone();
    let last = holes.remove(&Page(2)).unwrap();
    holes.insert(Page(3), last);
    assert_eq!(
        draft.preview_layout(&holes),
        Err(Error::InvalidList(Page(2)))
    );
    let mut none = draft.layout().clone();
    none.retain(|list, _| !matches!(list, Page(_)));
    assert!(draft.preview_layout(&none).is_err());
}

// The fixture with page 2 as Alpha, Beta, the Timetable clip and the opaque record in row 0.
fn protected_after_apps() -> Draft {
    let mut phone = fixture();
    let lists = phone.as_dictionary_mut().unwrap()["iconState"]
        .as_array_mut()
        .unwrap();
    let page = lists[2].as_array_mut().unwrap();
    page.remove(0);
    for (index, name) in ["Alpha", "Beta"].into_iter().enumerate() {
        let mut app = plist::Dictionary::new();
        app.insert("bundleIdentifier".into(), format!("example.{index}").into());
        app.insert("displayName".into(), name.into());
        page.insert(index, app.into());
    }
    Draft::new(Snapshot::parse(phone).unwrap())
}

#[test]
fn a_protected_record_keeps_its_cell_and_its_place_in_the_written_list() {
    let mut draft = draft();
    let page = draft.layout()[&Page(1)].clone();
    let (widget, timetable, opaque) = (page[0], page[1], page[2]);
    assert!(!draft.snapshot().movable(timetable) && !draft.snapshot().movable(opaque));
    let (layout, revision) = (draft.layout().clone(), draft.revision());
    // The widget precedes both records. On page 1 it would leave them in place but write
    // them earlier in the list.
    let away = at(Page(0), entry(&draft, Page(0), 2, 0));
    assert_eq!(draft.move_item(widget, away), Err(Error::Fixed(timetable)));
    unchanged(&draft, &layout, revision);

    let mut draft = protected_after_apps();
    let page = draft.layout()[&Page(1)].clone();
    let (alpha, beta, timetable) = (page[0], page[1], page[2]);
    let (layout, revision) = (draft.layout().clone(), draft.revision());
    assert_eq!(
        draft.move_item(alpha, at(Page(0), entry(&draft, Page(0), 2, 0))),
        Err(Error::Fixed(timetable))
    );
    unchanged(&draft, &layout, revision);
    // Swapping two items that both precede the records keeps their place.
    draft.move_item(alpha, at(Page(1), 1)).unwrap();
    assert_eq!(
        &draft.layout()[&Page(1)][..4],
        [beta, alpha, timetable, page[3]]
    );
    assert!(
        draft
            .preview()
            .iter()
            .all(|c| c.id == alpha || c.id == beta)
    );
    // Moving an item from before the records to after them is refused too.
    assert_eq!(
        draft.move_item(alpha, at(Page(1), entry(&draft, Page(1), 1, 0))),
        Err(Error::Fixed(timetable))
    );
}

#[test]
fn a_protected_record_cannot_be_moved_or_swapped() {
    let mut draft = draft();
    let page = draft.layout()[&Page(1)].clone();
    let (timetable, opaque) = (page[1], page[2]);
    let (layout, revision) = (draft.layout().clone(), draft.revision());
    for (id, to) in [
        (timetable, at(Page(1), 2)),
        (opaque, at(Page(1), 1)),
        (opaque, at(Page(1), entry(&draft, Page(1), 3, 0))),
        (opaque, at(Dock, 1)),
    ] {
        assert_eq!(draft.move_item(id, to), Err(Error::Fixed(id)));
        unchanged(&draft, &layout, revision);
    }
    let calls = draft.layout()[&Dock][0];
    assert_eq!(
        draft.move_items(&[calls, opaque], at(Dock, 0)),
        Err(Error::Fixed(opaque))
    );
    unchanged(&draft, &layout, revision);
}

#[test]
fn packing_a_page_keeps_protected_records_in_cell_and_order() {
    let mut draft = draft();
    let page = draft.layout()[&Page(1)].clone();
    let (widget, timetable, opaque) = (page[0], page[1], page[2]);
    let calls = draft.layout()[&Dock][0];
    let unplaced = draft.layout()[&Library][0];
    draft
        .move_items(
            &[calls, unplaced],
            at(Page(1), entry(&draft, Page(1), 4, 2)),
        )
        .unwrap();
    // In this order, after the widget and the records.
    let packed = draft.packed_page(1, &[widget, unplaced, calls]).unwrap();
    let ranked: Vec<_> = packed.iter().copied().filter(|id| !id.is_gap()).collect();
    assert_eq!(ranked, [widget, timetable, opaque, unplaced, calls]);
    let cells = draft.cells(Page(1), &packed);
    let cell = |id| {
        let c = cells[packed.iter().position(|&other| other == id).unwrap()];
        (c.row, c.column)
    };
    assert_eq!(
        [timetable, opaque, unplaced, calls].map(cell),
        [(2, 0), (2, 1), (2, 2), (2, 3)]
    );
    // Too few items to keep the records' place in the list.
    assert_eq!(draft.packed_page(1, &[]), Err(Error::Fixed(timetable)));
    // close_gaps uses the same packing, in the current order.
    let current = draft.packed_page(1, &[widget, calls, unplaced]).unwrap();
    draft.close_gaps(1).unwrap();
    assert_eq!(draft.layout()[&Page(1)], current);
    assert_eq!(place(&draft, calls), (Page(1), 2, 2));
    assert_eq!(draft.packed_page(9, &[]), Err(Error::InvalidList(Page(9))));
}

#[test]
fn a_widget_moves_to_a_cell_under_its_own_footprint() {
    let mut draft = draft();
    let page = draft.layout()[&Page(0)].clone();
    let (widget, maps) = (page[1], page[2]);
    let before = draft.layout().clone();
    assert_eq!(place(&draft, widget), (Page(0), 0, 1));
    // Row 1, column 1 is covered by the widget itself.
    let down = draft.proposed_at(&[widget], Page(0), 1, 1).unwrap();
    assert_eq!(draft.layout(), &before);
    draft.move_to_cell(&[widget], Page(0), 1, 1).unwrap();
    assert_eq!(draft.layout(), &down);
    assert_eq!(place(&draft, widget), (Page(0), 1, 1));
    assert!(draft.undo());
    // One column right covers Maps, which takes the first cell the widget left.
    draft.move_to_cell(&[widget], Page(0), 0, 2).unwrap();
    assert_eq!(place(&draft, widget), (Page(0), 0, 2));
    assert_eq!(place(&draft, maps), (Page(0), 0, 1));
    assert!(draft.undo());
    // Past the bottom edge it is clamped. Only page cells are targets.
    draft.move_to_cell(&[widget], Page(0), 9, 1).unwrap_err();
    draft.move_to_cell(&[widget], Page(0), 5, 1).unwrap();
    assert_eq!(place(&draft, widget), (Page(0), 4, 1));
    assert!(draft.undo());
    assert_eq!(
        draft.proposed_at(&[widget], Dock, 0, 0),
        Err(Error::InvalidList(Dock))
    );
    assert_eq!(draft.layout(), &before);
}

// Ids whose position changed between two layouts, sorted.
fn changed(draft: &Draft, before: &Layout) -> Vec<PlacementId> {
    let mut ids: Vec<_> = draft
        .preview_layout(before)
        .unwrap()
        .into_iter()
        .map(|change| change.id)
        .collect();
    ids.sort();
    ids
}

fn sorted<const N: usize>(mut ids: [PlacementId; N]) -> Vec<PlacementId> {
    ids.sort();
    ids.to_vec()
}

#[test]
fn inserting_before_or_after_an_app_shifts_until_the_first_gap() {
    let mut draft = draft();
    let maps = draft.layout()[&Page(0)][2];
    let calls = draft.layout()[&Dock][0];
    let unplaced = draft.layout()[&Library][0];
    // Row 2 of the first page: Calls, the unplaced app, then two gaps.
    for (id, column) in [(calls, 0), (unplaced, 1)] {
        let to = at(Page(0), entry(&draft, Page(0), 2, column));
        draft.move_item(id, to).unwrap();
    }
    let before = draft.layout().clone();
    let revision = draft.revision();

    // Before Calls: Maps takes its cell, Calls and the unplaced app shift by one and stop at
    // the first gap.
    let to = at(Page(0), entry(&draft, Page(0), 2, 0));
    let proposed = draft.proposed_insert(&[maps], to).unwrap();
    unchanged(&draft, &before, revision);
    draft.insert_items(&[maps], to).unwrap();
    assert_eq!(draft.layout(), &proposed);
    assert_eq!(draft.revision(), revision + 1, "one undo step");
    assert_eq!(place(&draft, maps), (Page(0), 2, 0));
    assert_eq!(place(&draft, calls), (Page(0), 2, 1));
    assert_eq!(place(&draft, unplaced), (Page(0), 2, 2));
    assert_eq!(changed(&draft, &before), sorted([maps, calls, unplaced]));
    assert!(draft.undo());
    assert_eq!(draft.layout(), &before);
    assert!(draft.redo());
    assert_eq!(draft.layout(), &proposed);
    assert!(draft.undo());

    // After Calls is before the next entry: Calls stays, the unplaced app shifts.
    let next = draft.layout()[&Page(0)]
        .iter()
        .position(|&id| id == calls)
        .unwrap()
        + 1;
    draft.insert_items(&[maps], at(Page(0), next)).unwrap();
    assert_eq!(place(&draft, calls), (Page(0), 2, 0));
    assert_eq!(place(&draft, maps), (Page(0), 2, 1));
    assert_eq!(place(&draft, unplaced), (Page(0), 2, 2));
    assert_eq!(changed(&draft, &before), sorted([maps, unplaced]));
    assert!(draft.undo());
    assert_eq!(draft.layout(), &before);
}

#[test]
fn an_insert_skips_widgets_and_protected_records_without_moving_them() {
    // Before the folder: the folder skips the widget's cells and takes the cell Maps freed by
    // moving first. Nothing else moves.
    let mut draft = draft();
    let page = draft.layout()[&Page(0)].clone();
    let (folder, widget, maps) = (page[0], page[1], page[2]);
    let before = draft.layout().clone();
    draft.insert_items(&[maps], at(Page(0), 0)).unwrap();
    assert_eq!(place(&draft, maps), (Page(0), 0, 0));
    assert_eq!(place(&draft, widget), (Page(0), 0, 1));
    assert_eq!(place(&draft, folder), (Page(0), 0, 3));
    assert_eq!(changed(&draft, &before), sorted([maps, folder]));

    // Before Beta in Alpha, Beta, Timetable, opaque: Beta skips both records.
    let mut draft = protected_after_apps();
    let page = draft.layout()[&Page(1)].clone();
    let (alpha, beta, timetable, opaque) = (page[0], page[1], page[2], page[3]);
    // From the App Library, so no other list shifts.
    let unplaced = draft.layout()[&Library][0];
    let before = draft.layout().clone();
    draft.insert_items(&[unplaced], at(Page(1), 1)).unwrap();
    assert_eq!(place(&draft, alpha), (Page(1), 0, 0));
    assert_eq!(place(&draft, unplaced), (Page(1), 0, 1));
    assert_eq!(place(&draft, timetable), (Page(1), 0, 2));
    assert_eq!(place(&draft, opaque), (Page(1), 0, 3));
    assert_eq!(place(&draft, beta), (Page(1), 1, 0));
    assert_eq!(changed(&draft, &before), sorted([unplaced, beta]));
    // A widget is not inserted.
    let widget = draft.layout()[&Page(0)][1];
    assert!(matches!(
        draft.proposed_insert(&[widget], at(Page(1), 0)),
        Err(Error::UnsupportedWidget(_))
    ));
}

#[test]
fn an_insert_with_no_gap_after_it_is_refused() {
    let mut draft = draft();
    let maps = draft.layout()[&Page(0)][2];
    let calls = draft.layout()[&Dock][0];
    let last = at(Page(0), entry(&draft, Page(0), 5, 3));
    draft.move_item(calls, last).unwrap();
    let (layout, revision) = (draft.layout().clone(), draft.revision());
    let last = at(Page(0), entry(&draft, Page(0), 5, 3));
    assert_eq!(
        draft.insert_items(&[maps], last),
        Err(Error::Overflow(Page(0)))
    );
    let end = at(Page(0), draft.layout()[&Page(0)].len());
    assert_eq!(
        draft.proposed_insert(&[maps], end),
        Err(Error::Overflow(Page(0)))
    );
    unchanged(&draft, &layout, revision);
}

#[test]
fn an_insert_in_the_dock_keeps_it_closed_up_and_within_capacity() {
    let mut draft = draft();
    let (calls, dock_maps) = (draft.layout()[&Dock][0], draft.layout()[&Dock][1]);
    let maps = draft.layout()[&Page(0)][2];
    let unplaced = draft.layout()[&Library][0];
    draft.insert_items(&[maps], at(Dock, 1)).unwrap();
    assert_eq!(draft.layout()[&Dock], [calls, maps, dock_maps]);
    // Within the dock, the mover leaves first: Calls after Maps.
    draft.insert_items(&[calls], at(Dock, 2)).unwrap();
    assert_eq!(draft.layout()[&Dock], [maps, calls, dock_maps]);
    draft.insert_items(&[unplaced], at(Dock, 0)).unwrap();
    assert_eq!(draft.layout()[&Dock].len(), 4);
    let folder = draft.layout()[&Page(0)][0];
    let (layout, revision) = (draft.layout().clone(), draft.revision());
    assert_eq!(
        draft.insert_items(&[folder], at(Dock, 1)),
        Err(Error::Overflow(Dock))
    );
    unchanged(&draft, &layout, revision);
}
