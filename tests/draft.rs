use homefolio::{
    Change, Draft, Error,
    List::{self, Dock, Folder, Library, Page, Shelf},
    PlacementId, Position, Snapshot,
};
use plist::{Dictionary, Value};

fn fixture() -> Value {
    Value::from_reader_xml(&include_bytes!("fixtures/phone.plist")[..]).unwrap()
}

fn state(phone: &mut Value) -> &mut Vec<Value> {
    phone.as_dictionary_mut().unwrap()["iconState"]
        .as_array_mut()
        .unwrap()
}

fn metrics(phone: &mut Value) -> &mut Dictionary {
    phone.as_dictionary_mut().unwrap()["metrics"]
        .as_dictionary_mut()
        .unwrap()
}

fn draft() -> Draft {
    Draft::new(Snapshot::parse(fixture()).unwrap())
}

fn at(list: List, index: usize) -> Position {
    Position { list, index }
}

#[test]
fn round_trip_preserves_unknown_fields_and_separate_placements() {
    let mut phone = fixture();
    phone
        .as_dictionary_mut()
        .unwrap()
        .insert("extra".into(), true.into());
    state(&mut phone)[0].as_array_mut().unwrap()[0]
        .as_dictionary_mut()
        .unwrap()
        .insert("unknownMetadata".into(), Value::Data(vec![1, 2, 3]));
    let first = state(&mut phone)[1].as_array_mut().unwrap();
    let mut widget = first[1].clone();
    widget.as_dictionary_mut().unwrap()["userSelectedElementIdentifier"] = "other-journey".into();
    first.push(widget);
    let mut draft = Draft::new(Snapshot::parse(phone.clone()).unwrap());
    assert_eq!(draft.materialize(), phone);
    assert!(draft.preview().is_empty());

    let first: Vec<_> = draft.layout()[&Page(0)]
        .iter()
        .copied()
        .filter(|id| !id.is_gap())
        .collect();
    let (maps, other_maps) = (first[2], draft.layout()[&Dock][1]);
    let (widget, other_widget) = (first[1], first[3]);
    assert_ne!(maps, other_maps);
    assert_eq!(
        draft.snapshot().record(maps),
        draft.snapshot().record(other_maps)
    );
    assert_ne!(widget, other_widget);
    let tickets = &draft.layout()[&Folder(first[0], 0)];
    assert_ne!(tickets[0], tickets[1]);
    let record = |id| {
        draft
            .snapshot()
            .record(id)
            .unwrap()
            .as_dictionary()
            .unwrap()
    };
    assert_eq!(
        record(tickets[0])["displayName"],
        record(tickets[1])["displayName"]
    );
    assert_eq!(
        record(widget)["containerBundleIdentifier"],
        record(other_widget)["containerBundleIdentifier"]
    );

    // The last free cell comes after the second widget, so the record is written last.
    let calls = draft.layout()[&Dock][0];
    let last = draft.layout()[&Page(0)]
        .iter()
        .rposition(|id| id.is_gap())
        .unwrap();
    draft.move_item(calls, at(Page(0), last)).unwrap();
    assert_eq!(draft.snapshot().source(), &phone);
    let inventory = phone.as_dictionary().unwrap()["inventory"]
        .as_array()
        .unwrap();
    let absent = Value::from("example.unplaced");
    assert!(
        inventory
            .iter()
            .any(|app| app.as_dictionary().unwrap()["CFBundleIdentifier"] == absent)
    );
    // An installed app with no icon waits in the App Library and stays out of the phone layout.
    for (list, ids) in draft.layout() {
        for &id in ids.iter().filter(|id| !id.is_gap()) {
            let item = draft
                .snapshot()
                .record(id)
                .unwrap()
                .as_dictionary()
                .unwrap();
            assert_eq!(
                item.get("bundleIdentifier") == Some(&absent),
                *list == Library
            );
        }
    }
    assert_eq!(draft.layout()[&Library].len(), 1);
    let moved = state(&mut phone)[0].as_array_mut().unwrap().remove(0);
    state(&mut phone)[1].as_array_mut().unwrap().push(moved);
    assert_eq!(draft.materialize(), phone);
}

#[test]
fn dock_reordering_uses_the_final_index() {
    let mut draft = draft();
    let calls = draft.layout()[&Dock][0];
    let maps = draft.layout()[&Dock][1];
    draft.move_item(calls, at(Dock, 1)).unwrap();
    assert_eq!(draft.layout()[&Dock], [maps, calls]);
    draft.move_item(calls, at(Dock, 0)).unwrap();
    assert!(draft.preview().is_empty());
    assert!(draft.undo());
    draft.reset();
    assert_eq!(draft.layout()[&Dock], [calls, maps]);
    assert!(!draft.undo());
    assert!(!draft.redo());
}

#[test]
fn batch_preview_is_non_destructive_and_one_undo_restores_the_selection() {
    let mut draft = draft();
    let maps = draft.layout()[&Page(0)][2];
    let calls = draft.layout()[&Dock][0];
    let selected = [maps, calls];
    let destination = at(Page(1), 3);
    let predicted = draft.preview_move(&selected, destination).unwrap();
    assert!(draft.preview().is_empty());
    assert_eq!(draft.materialize(), fixture());
    draft.move_items(&selected, destination).unwrap();
    assert_eq!(draft.preview(), predicted);
    // Index 3 is the first free cell. The selection fills it and the next free cell.
    assert_eq!(&draft.layout()[&Page(1)][3..5], &selected);
    assert_eq!(draft.preview_move(&[calls], at(Dock, 1)).unwrap().len(), 1);
    assert!(draft.undo());
    assert_eq!(draft.materialize(), fixture());
    assert!(draft.move_items(&[maps, maps], destination).is_err());
    let widget = draft.layout()[&Page(0)][1];
    assert!(draft.move_items(&[calls, widget], at(Dock, 0)).is_err());
    assert_eq!(draft.materialize(), fixture());
    assert!(draft.redo());
    assert_eq!(draft.preview(), predicted);
}

#[test]
fn cells_use_the_same_geometry_as_validation() {
    let draft = draft();
    let first = draft.slots(Page(0));
    let items = &draft.layout()[&Page(0)];
    let widget = &first[1];
    assert_eq!(
        (widget.row, widget.column, widget.width, widget.height),
        (0, 1, 2, 2)
    );
    assert!(draft.snapshot().movable(items[1]) && draft.snapshot().widget(items[1]));
    assert!(draft.snapshot().movable(items[2]));
    assert_eq!(first[2].column, 3);
    assert_eq!(draft.slots(Page(1))[1].row, 2);
    assert_eq!(draft.snapshot().grid(Dock), (4, 1));
    assert_eq!(draft.snapshot().grid(Folder(items[0], 0)), (3, 3));
    assert_eq!(draft.snapshot().grid(Page(0)), (4, 6));
}

#[test]
fn preview_includes_displaced_icons_and_undo_restores_the_original() {
    let mut draft = draft();
    let maps = draft.layout()[&Page(0)][2];
    let folder = draft.layout()[&Page(0)][0];
    let travel = Folder(folder, 0);
    let bus = draft.layout()[&travel][1];
    let before = draft.layout().clone();
    assert!(!draft.undo());
    // Dropped on an app in a folder, the two swap: the displaced app takes the page cell.
    draft.move_item(maps, at(travel, 1)).unwrap();
    let changes = draft.preview();
    assert_eq!(changes.len(), 2);
    assert!(changes.contains(&Change {
        id: maps,
        from: at(Page(0), 2),
        to: at(travel, 1)
    }));
    assert!(changes.contains(&Change {
        id: bus,
        from: at(travel, 1),
        to: at(Page(0), 2)
    }));
    let mut expected = fixture();
    let page = state(&mut expected)[1].as_array_mut().unwrap();
    let item = page[2].clone();
    let folder = page[0].as_dictionary_mut().unwrap();
    let children = folder["iconLists"].as_array_mut().unwrap()[0]
        .as_array_mut()
        .unwrap();
    let other = std::mem::replace(&mut children[1], item);
    state(&mut expected)[1].as_array_mut().unwrap()[2] = other;
    assert_eq!(draft.materialize(), expected);
    draft.move_item(bus, at(Dock, 1)).unwrap();
    let after = draft.layout().clone();
    assert!(draft.undo());
    assert_eq!(draft.preview(), changes);
    assert!(draft.undo());
    assert_eq!(draft.layout(), &before);
    assert_eq!(draft.materialize(), fixture());
    assert!(draft.preview().is_empty());
    assert!(draft.redo());
    assert!(draft.redo());
    assert!(!draft.redo());
    assert_eq!(draft.layout(), &after);
}

#[test]
fn rejected_and_no_op_moves_preserve_redo_but_new_edits_replace_it() {
    let mut draft = draft();
    let first = &draft.layout()[&Page(0)];
    let (folder, widget, maps) = (first[0], first[1], first[2]);
    let placeholder = draft.layout()[&Folder(folder, 1)][1];
    let opaque = draft.layout()[&Page(1)][2];
    let clip = draft.layout()[&Page(1)][1];
    draft.move_item(maps, at(Page(1), 3)).unwrap();
    assert!(draft.undo());
    for id in [widget, placeholder, opaque, clip] {
        assert!(draft.move_item(id, at(Dock, 0)).is_err());
    }
    for position in [
        at(Page(1), 2),
        at(Folder(folder, 1), 1),
        at(Page(3), 0),
        at(Folder(maps, 0), 0),
        at(Dock, usize::MAX),
    ] {
        assert!(draft.move_item(maps, position).is_err());
    }
    assert!(draft.move_item(folder, at(Folder(folder, 0), 0)).is_err());
    draft.move_item(maps, at(Page(0), 2)).unwrap();
    assert_eq!(draft.materialize(), fixture());
    assert!(!draft.undo());
    assert!(draft.redo());
    assert!(draft.undo());
    draft.move_item(maps, at(Dock, 2)).unwrap();
    assert!(!draft.redo());
}

#[test]
fn a_proposal_must_contain_each_original_placement_exactly_once() {
    let draft = draft();
    let mut proposal = draft.layout().clone();
    let maps = proposal.get_mut(&Page(0)).unwrap().remove(2);
    assert_eq!(
        draft.snapshot().validate(&proposal),
        Err(Error::Missing(maps))
    );
    let dock_maps = proposal[&Dock][1];
    proposal.get_mut(&Page(0)).unwrap().insert(2, dock_maps);
    assert_eq!(
        draft.snapshot().validate(&proposal),
        Err(Error::Duplicate(dock_maps))
    );
    proposal.get_mut(&Page(0)).unwrap()[2] = maps;
    // Page keys may change in number but not leave a hole. Other keys must stay.
    proposal.insert(Page(3), vec![]);
    assert_eq!(
        draft.snapshot().validate(&proposal),
        Err(Error::InvalidList(Page(2)))
    );
    proposal.insert(Page(2), vec![]);
    assert_eq!(draft.snapshot().validate(&proposal), Ok(()));
    proposal.remove(&Dock);
    assert!(draft.snapshot().validate(&proposal).is_err());
}

#[test]
fn capacities_use_dock_limit_folder_grid_and_widget_footprint() {
    let mut phone = fixture();
    let limits = metrics(&mut phone);
    limits["homeScreenIconDockMaxCount"] = 2.into();
    limits["homeScreenIconFolderColumns"] = 1.into();
    limits["homeScreenIconFolderRows"] = 2.into();
    limits["homeScreenIconRows"] = 3.into();
    let dock = state(&mut phone)[0].as_array().unwrap().clone();
    state(&mut phone)[2].as_array_mut().unwrap().extend(dock);
    let mut draft = Draft::new(Snapshot::parse(phone.clone()).unwrap());
    let maps = draft.layout()[&Page(0)][2];
    let folder = draft.layout()[&Page(0)][0];
    for destination in [at(Dock, 2), at(Page(1), 5)] {
        assert_eq!(
            draft.move_item(maps, destination),
            Err(Error::Overflow(destination.list))
        );
        assert_eq!(draft.materialize(), phone);
    }
    // A full folder grows a page instead, so its first page pushes the protected Meter on
    // the next page out of its slot.
    assert_eq!(
        draft.move_item(maps, at(Folder(folder, 0), 2)),
        Err(Error::Fixed(draft.layout()[&Folder(folder, 1)][1]))
    );
    assert_eq!(draft.materialize(), phone);
}

#[test]
fn folder_moves_with_its_pages_and_rejects_nesting() {
    let mut phone = fixture();
    state(&mut phone)[1].as_array_mut().unwrap().rotate_left(1);
    let mut draft = Draft::new(Snapshot::parse(phone.clone()).unwrap());
    let folder = draft.layout()[&Page(0)][2];
    assert_eq!(
        draft.move_item(folder, at(Folder(folder, 0), 0)),
        Err(Error::NestedFolder(folder))
    );
    // Dropped on the docked Maps, the folder swaps with it and takes its pages along.
    draft.move_item(folder, at(Dock, 1)).unwrap();
    let item = state(&mut phone)[1].as_array_mut().unwrap().pop().unwrap();
    let maps = std::mem::replace(&mut state(&mut phone)[0].as_array_mut().unwrap()[1], item);
    state(&mut phone)[1].as_array_mut().unwrap().push(maps);
    assert_eq!(draft.materialize(), phone);
}

#[test]
fn removing_the_last_child_removes_the_folder_but_a_whole_layout_cannot_empty_one() {
    let mut phone = fixture();
    let folder = &mut state(&mut phone)[1].as_array_mut().unwrap()[0];
    let pages = folder.as_dictionary_mut().unwrap()["iconLists"]
        .as_array_mut()
        .unwrap();
    pages.truncate(1);
    pages[0].as_array_mut().unwrap().truncate(1);
    let mut draft = Draft::new(Snapshot::parse(phone.clone()).unwrap());
    let folder = draft.layout()[&Page(0)][0];
    let last = draft.layout()[&Folder(folder, 0)][0];
    let mut empty = draft.layout().clone();
    empty.get_mut(&Folder(folder, 0)).unwrap().clear();
    empty.get_mut(&Dock).unwrap().push(last);
    assert_eq!(draft.replace_layout(empty), Err(Error::EmptyFolder(folder)));
    assert_eq!(draft.materialize(), phone);
    // Appended to the dock, not swapped, the last app takes the folder with it.
    draft.move_item(last, at(Dock, 2)).unwrap();
    assert!(draft.layout()[&Page(0)][0].is_gap());
    let travel = state(&mut phone)[1].as_array_mut().unwrap().remove(0);
    let tickets = travel.as_dictionary().unwrap()["iconLists"]
        .as_array()
        .unwrap()[0]
        .as_array()
        .unwrap()[0]
        .clone();
    state(&mut phone)[0].as_array_mut().unwrap().push(tickets);
    assert_eq!(draft.materialize(), phone);
    assert!(draft.undo());
    assert_eq!(draft.layout()[&Page(0)][0], folder);
}

#[test]
fn unrecognized_icon_lists_cannot_be_moved_as_apps() {
    let mut phone = fixture();
    let children = state(&mut phone)[0].clone();
    let app = &mut state(&mut phone)[1].as_array_mut().unwrap()[2];
    app.as_dictionary_mut()
        .unwrap()
        .insert("iconLists".into(), Value::Array(vec![children]));
    let mut draft = Draft::new(Snapshot::parse(phone.clone()).unwrap());
    let opaque = draft.layout()[&Page(0)][2];
    assert_eq!(
        draft.move_item(opaque, at(Dock, 1)),
        Err(Error::Fixed(opaque))
    );
    assert_eq!(draft.materialize(), phone);
}

#[test]
fn rejects_unrepresentable_snapshots() {
    let mut phone = fixture();
    metrics(&mut phone)["homeScreenIconColumns"] = 3.into();
    assert!(matches!(
        Snapshot::parse(phone),
        Err(Error::Overflow(Page(1)))
    ));
    let mut phone = fixture();
    state(&mut phone)[1].as_array_mut().unwrap()[0]
        .as_dictionary_mut()
        .unwrap()
        .insert("gridSize".into(), "small".into());
    assert!(Snapshot::parse(phone).is_err());
    let mut phone = fixture();
    state(&mut phone)[1].as_array_mut().unwrap()[1]
        .as_dictionary_mut()
        .unwrap()["gridSize"] = "unknown".into();
    assert!(Snapshot::parse(phone).is_err());
    let mut phone = fixture();
    let folder = &mut state(&mut phone)[1].as_array_mut().unwrap()[0];
    let child = folder.clone();
    folder.as_dictionary_mut().unwrap()["iconLists"]
        .as_array_mut()
        .unwrap()[0]
        .as_array_mut()
        .unwrap()
        .push(child);
    assert!(Snapshot::parse(phone).is_err());
    let mut phone = fixture();
    metrics(&mut phone)["homeScreenIconRows"] = 0.into();
    assert!(Snapshot::parse(phone).is_err());
}

#[test]
fn widgets_pages_the_shelf_and_the_app_library_move_without_rewriting_records() {
    let mut draft = draft();
    let first = draft.layout()[&Page(0)].clone();
    let (folder, widget, maps) = (first[0], first[1], first[2]);
    let unplaced = draft.layout()[&Library][0];

    // A widget moves as one record between pages and the shelf, and nowhere else. Dropped on
    // the folder, it takes the folder's cell and the folder takes a cell the widget left.
    draft.move_item(widget, at(Page(0), 0)).unwrap();
    assert_eq!(draft.slots(Page(0))[0].width, 2);
    let index = draft.layout()[&Page(0)]
        .iter()
        .position(|&id| id == folder)
        .unwrap();
    let cell = draft.slots(Page(0))[index];
    assert_eq!((cell.row, cell.column), (0, 2));
    for list in [Dock, Folder(folder, 0)] {
        assert_eq!(
            draft.move_item(widget, at(list, 0)),
            Err(Error::UnsupportedWidget(at(list, 0)))
        );
    }
    assert_eq!(
        draft.move_item(widget, at(Library, 0)),
        Err(Error::InvalidPosition(at(Library, 0)))
    );
    assert!(draft.undo());
    draft.move_items(&[widget, maps], at(Shelf, 0)).unwrap();
    assert_eq!(draft.shelf(), [widget, maps]);
    assert_eq!(draft.slots(Shelf).len(), 3);
    draft.move_items(&[widget, maps], at(Page(0), 1)).unwrap();
    assert!(draft.preview().is_empty() && draft.shelf().is_empty());

    // Only apps go to the App Library. Coming back uses a record with the same identifier.
    assert_eq!(
        draft.move_item(folder, at(Library, 0)),
        Err(Error::InvalidPosition(at(Library, 0)))
    );
    draft.move_item(maps, at(Library, 0)).unwrap();
    draft.move_item(unplaced, at(Dock, 2)).unwrap();
    let mut phone = fixture();
    let docked = state(&mut phone)[0].as_array().unwrap().len();
    let result = draft.materialize();
    let lists = result.as_dictionary().unwrap()["iconState"]
        .as_array()
        .unwrap();
    let dock = lists[0].as_array().unwrap();
    assert_eq!(dock.len(), docked + 1);
    assert_eq!(
        dock[docked].as_dictionary().unwrap()["bundleIdentifier"],
        Value::from("example.unplaced")
    );
    let items = |ids: &[PlacementId]| ids.iter().filter(|id| !id.is_gap()).count();
    assert_eq!(lists[1].as_array().unwrap().len(), items(&first) - 1);
    assert!(draft.undo() && draft.undo());
    assert_eq!(draft.materialize(), phone);

    // A page moves whole. Unrecognized records keep their slot inside it.
    let second = draft.layout()[&Page(1)].clone();
    assert_eq!(draft.move_page(0, 9), Err(Error::InvalidList(Page(9))));
    draft.move_page(1, 0).unwrap();
    assert_eq!(draft.layout()[&Page(0)], second);
    assert_eq!(draft.layout()[&Page(1)], first);
    state(&mut phone).swap(1, 2);
    assert_eq!(draft.materialize(), phone);
    assert_eq!(draft.preview().len(), items(&first) + items(&second));
    assert!(draft.undo() && draft.preview().is_empty());
}
