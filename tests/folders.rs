use homefolio::{
    Draft, Error, FolderEdit, Layout,
    List::{self, Dock, Folder, Library, Page, Shelf},
    PlacementId, Position, Snapshot,
    proposals::{prepare, read},
};
use plist::{Dictionary, Value};
use serde_json::json;

// Fixture ids: dock 0 Calls, 1 Maps; page 0: 2 Travel (pages [3 Tickets, 4 Tickets],
// [5 Stays, 6 protected Meter]), 7 small widget, 8 Maps; page 1: 9 widget, 10 and 11
// protected; App Library 12.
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

// Travel's Meter as an ordinary app, so Travel can be emptied and dissolved. Ids stay.
fn without_meter(mut phone: Value) -> Value {
    let travel = &mut state(&mut phone)[1].as_array_mut().unwrap()[0];
    travel.as_dictionary_mut().unwrap()["iconLists"]
        .as_array_mut()
        .unwrap()[1]
        .as_array_mut()
        .unwrap()[1]
        .as_dictionary_mut()
        .unwrap()
        .insert("bundleIdentifier".into(), "example.meter".into());
    phone
}

fn draft_of(phone: Value) -> Draft {
    Draft::new(Snapshot::parse(phone).unwrap())
}

fn id(n: usize) -> PlacementId {
    serde_json::from_value(json!(n)).unwrap()
}

fn at(list: List, index: usize) -> Position {
    Position { list, index }
}

fn record(phone: &Value, list: usize, index: usize) -> Value {
    phone.as_dictionary().unwrap()["iconState"]
        .as_array()
        .unwrap()[list]
        .as_array()
        .unwrap()[index]
        .clone()
}

fn folder(name: &str, pages: Vec<Vec<Value>>) -> Value {
    Dictionary::from_iter([
        ("displayName", Value::from(name)),
        ("listType", "folder".into()),
        (
            "iconLists",
            Value::Array(pages.into_iter().map(Value::Array).collect()),
        ),
    ])
    .into()
}

// Row and column of an item on a page.
fn cell(draft: &Draft, page: usize, id: PlacementId) -> (usize, usize) {
    let list = Page(page);
    let index = draft.layout()[&list]
        .iter()
        .position(|&other| other == id)
        .unwrap();
    let cell = draft.slots(list)[index];
    (cell.row, cell.column)
}

fn unchanged(draft: &Draft, layout: &Layout, revision: u64, history: bool) {
    assert_eq!(draft.layout(), layout);
    assert_eq!(draft.revision(), revision);
    assert_eq!(draft.has_history(), history);
}

#[test]
fn a_folder_from_apps_on_two_pages_the_dock_a_folder_and_the_library_takes_the_first_place() {
    let mut phone = fixture();
    let notes = Dictionary::from_iter([
        ("bundleIdentifier", Value::from("example.notes")),
        ("displayName", "Notes".into()),
    ]);
    state(&mut phone)[2]
        .as_array_mut()
        .unwrap()
        .push(notes.into());
    let mut draft = draft_of(phone.clone());
    // Ids shift by one after page 1: Notes is 12, the App Library app 13.
    let (notes, unplaced) = (id(12), id(13));
    assert_eq!(draft.layout()[&Library], [unplaced]);
    let before = draft.layout().clone();
    let apps = [id(8), notes, id(0), id(3), unplaced];
    let made = draft.create_folder(&apps, "  Work ").unwrap();
    assert_eq!(made, id(14));
    assert!(draft.is_folder(made) && draft.snapshot().movable(made));
    assert!(!draft.snapshot().widget(made));
    assert_eq!(draft.snapshot().size(made), (1, 1));
    assert_eq!(draft.snapshot().record(made), None);
    assert_eq!(draft.snapshot().grid(Folder(made, 0)), (3, 3));
    assert_eq!(draft.folder_name(made), Some("Work"));
    assert_eq!(draft.folder_pages(made), 1);
    assert_eq!(draft.layout()[&Folder(made, 0)], apps);
    // The folder takes Maps' cell. Notes leaves a gap, Calls closes up the dock.
    assert_eq!(cell(&draft, 0, made), (0, 3));
    assert!(draft.layout()[&Page(1)].iter().all(|&other| other != notes));
    assert_eq!(draft.layout()[&Dock], [id(1)]);
    assert_eq!(draft.layout()[&Folder(id(2), 0)], [id(4)]);
    assert!(draft.layout()[&Library].is_empty());
    assert_eq!(draft.revision(), 1);
    // The preview lists the apps as moved into the folder, and the shifts they caused.
    let moved: Vec<_> = draft.preview().into_iter().map(|c| (c.id, c.to)).collect();
    for (index, &app) in apps.iter().enumerate() {
        assert!(moved.contains(&(app, at(Folder(made, 0), index))));
    }
    assert!(moved.contains(&(id(1), at(Dock, 0))));
    assert!(moved.contains(&(id(4), at(Folder(id(2), 0), 0))));
    assert!(moved.iter().all(|&(other, _)| other != made));
    let created = draft.layout().clone();

    assert!(draft.undo());
    assert_eq!(draft.layout(), &before);
    assert_eq!(draft.folder_name(made), None);
    assert_eq!(draft.materialize(), phone);
    assert!(draft.redo());
    assert_eq!(draft.layout(), &created);
    assert_eq!(draft.folder_name(made), Some("Work"));
    // A second folder never reuses an id, even after undo.
    assert!(draft.undo());
    let again = draft.create_folder(&[id(8)], "").unwrap();
    assert_eq!(again, id(15));
    assert_eq!(draft.folder_name(again), Some("Folder"));
}

#[test]
fn a_new_folder_overflows_to_more_pages_by_the_folder_grid() {
    let mut phone = fixture();
    metrics(&mut phone)["homeScreenIconFolderColumns"] = 1.into();
    metrics(&mut phone)["homeScreenIconFolderRows"] = 2.into();
    let mut draft = draft_of(phone);
    let made = draft.create_folder(&[id(1), id(8), id(0)], "\t ").unwrap();
    assert_eq!(draft.folder_name(made), Some("Folder"));
    assert_eq!(draft.layout()[&Dock], [made]);
    assert_eq!(draft.layout()[&Folder(made, 0)], [id(1), id(8)]);
    assert_eq!(draft.layout()[&Folder(made, 1)], [id(0)]);
    assert_eq!(draft.folder_pages(made), 2);
}

#[test]
fn creating_a_folder_refuses_anything_but_apps_and_changes_nothing() {
    let mut draft = draft_of(fixture());
    draft.move_item(id(8), at(Page(1), 15)).unwrap();
    let (layout, revision) = (draft.layout().clone(), draft.revision());
    let refusals = [
        (vec![], Error::Unknown(PlacementId::GAP)),
        (vec![PlacementId::GAP], Error::Unknown(PlacementId::GAP)),
        (vec![id(8), id(2)], Error::NestedFolder(id(2))),
        (vec![id(8), id(7)], Error::UnsupportedWidget(at(Page(0), 1))),
        (vec![id(8), id(6)], Error::Fixed(id(6))),
        (vec![id(8), id(8)], Error::Duplicate(id(8))),
        (vec![id(8), id(99)], Error::Unknown(id(99))),
        // The folder would take the place of an app in a folder or the App Library.
        (
            vec![id(3), id(8)],
            Error::InvalidPosition(at(Folder(id(2), 0), 0)),
        ),
        (vec![id(12), id(8)], Error::InvalidPosition(at(Library, 0))),
    ];
    for (ids, error) in refusals {
        assert_eq!(draft.create_folder(&ids, "Work"), Err(error), "{ids:?}");
        unchanged(&draft, &layout, revision, true);
    }
    let long = "x".repeat(61);
    assert_eq!(
        draft.create_folder(&[id(8)], &long),
        Err(Error::InvalidField("name"))
    );
    unchanged(&draft, &layout, revision, true);
    assert!(draft.undo() && !draft.undo());
    assert!(draft.redo());
}

#[test]
fn renaming_trims_limits_and_undoes() {
    let mut draft = draft_of(fixture());
    let travel = id(2);
    assert_eq!(draft.folder_name(travel), Some("Travel"));
    assert_eq!(draft.folder_name(id(8)), None);
    draft.rename_folder(travel, "  Trips ").unwrap();
    assert_eq!(draft.folder_name(travel), Some("Trips"));
    assert_eq!(draft.revision(), 1);
    let layout = draft.layout().clone();
    for (name, error) in [
        ("", Error::InvalidField("name")),
        ("   ", Error::InvalidField("name")),
        (&*"x".repeat(61), Error::InvalidField("name")),
    ] {
        assert_eq!(draft.rename_folder(travel, name), Err(error));
        unchanged(&draft, &layout, 1, true);
        assert_eq!(draft.folder_name(travel), Some("Trips"));
    }
    assert_eq!(
        draft.rename_folder(id(8), "Maps"),
        Err(Error::Unknown(id(8)))
    );
    // The same name is no edit.
    draft.rename_folder(travel, "Trips").unwrap();
    assert_eq!(draft.revision(), 1);
    let sixty = "é".repeat(60);
    draft.rename_folder(travel, &sixty).unwrap();
    assert_eq!(draft.folder_name(travel), Some(sixty.as_str()));
    assert!(draft.undo());
    assert_eq!(draft.folder_name(travel), Some("Trips"));
    assert!(draft.undo());
    assert_eq!(draft.folder_name(travel), Some("Travel"));
    assert_eq!(draft.materialize(), fixture());
    assert!(draft.redo());
    assert_eq!(draft.folder_name(travel), Some("Trips"));
    // A created folder renames the same way.
    let made = draft.create_folder(&[id(8)], "Work").unwrap();
    draft.rename_folder(made, "Play").unwrap();
    assert_eq!(draft.folder_name(made), Some("Play"));
    assert!(draft.undo());
    assert_eq!(draft.folder_name(made), Some("Work"));
    // Renaming back to the original name is no rename at all.
    draft.rename_folder(travel, "Travel").unwrap();
    assert!(
        draft
            .folder_edits()
            .iter()
            .all(|edit| !matches!(edit, FolderEdit::Renamed { .. }))
    );
}

#[test]
fn dissolving_on_a_page_fills_the_next_empty_cells_and_undoes() {
    let mut draft = draft_of(fixture());
    // Travel holds a protected record.
    assert_eq!(draft.dissolve_folder(id(2)), Err(Error::Fixed(id(6))));
    unchanged(&draft, &draft.snapshot().original().clone(), 0, false);
    assert_eq!(draft.dissolve_folder(id(8)), Err(Error::Unknown(id(8))));
    let made = draft.create_folder(&[id(8), id(0), id(1)], "Work").unwrap();
    let created = draft.layout().clone();
    draft.dissolve_folder(made).unwrap();
    assert!(!draft.layout().keys().any(|list| *list == Folder(made, 0)));
    assert_eq!(draft.folder_pages(made), 0);
    assert_eq!(cell(&draft, 0, id(8)), (0, 3));
    assert_eq!(cell(&draft, 0, id(0)), (1, 0));
    assert_eq!(cell(&draft, 0, id(1)), (1, 3));
    assert!(draft.layout()[&Dock].is_empty());
    assert!(draft.shelf().is_empty());
    assert!(draft.folder_edits().is_empty());
    assert!(draft.undo());
    assert_eq!(draft.layout(), &created);
    assert!(draft.redo());
    assert_eq!(draft.folder_pages(made), 0);
}

#[test]
fn dissolving_without_room_sends_the_rest_to_the_shelf() {
    // Three rows: page 0 has six free cells around Travel, the widget and Maps.
    let mut phone = fixture();
    metrics(&mut phone)["homeScreenIconRows"] = 3.into();
    for app in ["example.notes", "example.paper"] {
        let app = Dictionary::from_iter([("bundleIdentifier", Value::from(app))]);
        state(&mut phone)[2]
            .as_array_mut()
            .unwrap()
            .push(app.into());
    }
    let mut draft = draft_of(phone);
    // Notes 12 and Paper 13 on page 1, the App Library app 14.
    let apps = [8, 0, 1, 3, 4, 14, 12, 13].map(id);
    let made = draft.create_folder(&apps, "Work").unwrap();
    // Travel keeps its emptied first page.
    assert_eq!(draft.layout()[&Folder(id(2), 0)], []);
    assert_eq!(draft.layout()[&Folder(id(2), 1)], [id(5), id(6)]);
    draft.dissolve_folder(made).unwrap();
    let cells: Vec<_> = apps[..7].iter().map(|&app| cell(&draft, 0, app)).collect();
    assert_eq!(
        cells,
        [(0, 3), (1, 0), (1, 3), (2, 0), (2, 1), (2, 2), (2, 3)]
    );
    assert_eq!(draft.shelf(), [id(13)]);

    // In the dock, apps take the folder's index while it has room.
    let mut draft = draft_of(fixture());
    let made = draft
        .create_folder(&[0, 8, 3, 4, 12].map(id), "Work")
        .unwrap();
    assert_eq!(draft.layout()[&Dock], [made, id(1)]);
    draft.dissolve_folder(made).unwrap();
    assert_eq!(draft.layout()[&Dock], [0, 8, 3, 1].map(id));
    assert_eq!(draft.shelf(), [4, 12].map(id));
    assert!(draft.undo());
    assert_eq!(draft.layout()[&Dock], [made, id(1)]);
}

#[test]
fn moving_the_last_app_out_removes_the_folder_in_the_same_edit() {
    let phone = without_meter(fixture());
    let mut draft = draft_of(phone.clone());
    let travel = id(2);
    let before = draft.layout().clone();
    // Its first page empties first and stays while the folder exists.
    draft.move_items(&[id(3), id(4)], at(Page(1), 12)).unwrap();
    assert_eq!(draft.layout()[&Folder(travel, 0)], []);
    assert_eq!(draft.folder_pages(travel), 2);
    draft.move_items(&[id(5), id(6)], at(Dock, 2)).unwrap();
    assert_eq!(draft.folder_pages(travel), 0);
    assert!(!draft.layout()[&Page(0)].contains(&travel));
    // The folder's cell is a gap now.
    assert!(draft.layout()[&Page(0)][0].is_gap());
    assert_eq!(
        draft.folder_edits(),
        [FolderEdit::Removed {
            id: travel,
            name: "Travel".into()
        }]
    );
    assert!(draft.undo());
    assert_eq!(draft.folder_pages(travel), 2);
    assert!(draft.undo());
    assert_eq!(draft.layout(), &before);

    // A created folder in the dock closes up the dock when it empties.
    let made = draft.create_folder(&[id(1), id(8)], "Work").unwrap();
    assert_eq!(draft.layout()[&Dock], [id(0), made]);
    draft.move_items(&[id(1), id(8)], at(Page(1), 12)).unwrap();
    assert_eq!(draft.layout()[&Dock], [id(0)]);
    assert!(draft.folder_edits().is_empty());
    assert!(draft.undo());
    assert_eq!(draft.layout()[&Dock], [id(0), made]);
}

#[test]
fn a_full_folder_grows_a_page_and_an_emptied_page_goes() {
    let mut phone = fixture();
    metrics(&mut phone)["homeScreenIconFolderColumns"] = 1.into();
    metrics(&mut phone)["homeScreenIconFolderRows"] = 2.into();
    let mut draft = draft_of(phone);
    let made = draft.create_folder(&[id(0), id(1)], "Work").unwrap();
    // Appended to the full first page, Maps goes on to a new page.
    draft.move_item(id(8), at(Folder(made, 0), 2)).unwrap();
    assert_eq!(draft.layout()[&Folder(made, 0)], [id(0), id(1)]);
    assert_eq!(draft.layout()[&Folder(made, 1)], [id(8)]);
    assert!(draft.undo());
    // Inserted in front, it pushes the last app on to the new page.
    draft
        .insert_items(&[id(8)], at(Folder(made, 0), 0))
        .unwrap();
    assert_eq!(draft.layout()[&Folder(made, 0)], [id(8), id(0)]);
    assert_eq!(draft.layout()[&Folder(made, 1)], [id(1)]);
    // The second page empties and goes, the first stays.
    draft.move_item(id(1), at(Page(1), 12)).unwrap();
    assert_eq!(draft.folder_pages(made), 1);
    assert!(!draft.layout().contains_key(&Folder(made, 1)));
    // A full folder whose next page holds a protected record cannot push it along.
    let before = draft.layout().clone();
    let revision = draft.revision();
    assert_eq!(
        draft.move_item(id(1), at(Folder(id(2), 0), 2)),
        Err(Error::Fixed(id(6)))
    );
    unchanged(&draft, &before, revision, true);
}

#[test]
fn validation_allows_dissolved_and_known_created_folders_only() {
    let phone = without_meter(fixture());
    let mut draft = draft_of(phone.clone());
    let travel = id(2);
    let page1 = |layout: &mut Layout, apps: &[PlacementId]| {
        let list = layout.get_mut(&Page(1)).unwrap();
        list.truncate(3);
        list.extend(apps);
    };
    // An original folder may go only with its contents placed elsewhere.
    let mut next = draft.layout().clone();
    next.get_mut(&Page(0)).unwrap()[0] = PlacementId::GAP;
    assert_eq!(draft.preview_layout(&next), Err(Error::Missing(travel)));
    page1(&mut next, &[id(3), id(4), id(5), id(6)]);
    assert_eq!(draft.preview_layout(&next), Err(Error::Missing(travel)));
    next.retain(|list, _| !matches!(list, Folder(..)));
    assert_eq!(draft.preview_layout(&next).unwrap().len(), 4);
    // A present folder with no apps is refused.
    let mut empty = draft.layout().clone();
    page1(&mut empty, &[id(3), id(4), id(5), id(6)]);
    empty.insert(Folder(travel, 0), vec![]);
    empty.insert(Folder(travel, 1), vec![]);
    assert_eq!(
        draft.preview_layout(&empty),
        Err(Error::EmptyFolder(travel))
    );
    // Folder pages are numbered from 0 without holes, and only for folders.
    let mut hole = draft.layout().clone();
    let page = hole.remove(&Folder(travel, 1)).unwrap();
    hole.insert(Folder(travel, 2), page);
    assert_eq!(
        draft.preview_layout(&hole),
        Err(Error::InvalidList(Folder(travel, 2)))
    );
    let mut stray = draft.layout().clone();
    stray.insert(Folder(id(8), 0), vec![]);
    assert_eq!(
        draft.preview_layout(&stray),
        Err(Error::InvalidList(Folder(id(8), 0)))
    );
    // A created folder is unknown until this draft creates it, and stays known after undo.
    let mut other = draft_of(phone.clone());
    let made = other.create_folder(&[id(8)], "Work").unwrap();
    let created = other.layout().clone();
    assert_eq!(draft.preview_layout(&created), Err(Error::Unknown(made)));
    assert_eq!(
        draft.replace_layout(created.clone()),
        Err(Error::Unknown(made))
    );
    unchanged(&draft, &draft.snapshot().original().clone(), 0, false);
    assert!(other.undo());
    other.replace_layout(created.clone()).unwrap();
    assert_eq!(other.layout(), &created);
    // Dissolving Travel by a whole layout writes no Travel record.
    let mut draft = draft_of(phone.clone());
    draft.replace_layout(next).unwrap();
    let written = draft.materialize();
    let page0 = written.as_dictionary().unwrap()["iconState"]
        .as_array()
        .unwrap()[1]
        .clone();
    assert_eq!(
        page0,
        Value::Array(vec![record(&phone, 1, 1), record(&phone, 1, 2)])
    );
}

#[test]
fn materialize_writes_created_renamed_and_dissolved_folders_exactly() {
    let phone = without_meter(fixture());
    let mut draft = draft_of(phone.clone());
    let travel = id(2);
    let travel_record = record(&phone, 1, 0);
    let pages = |record: &Value| -> Vec<Vec<Value>> {
        record.as_dictionary().unwrap()["iconLists"]
            .as_array()
            .unwrap()
            .iter()
            .map(|page| page.as_array().unwrap().clone())
            .collect()
    };
    let (tickets, stays) = (
        pages(&travel_record)[0].clone(),
        pages(&travel_record)[1].clone(),
    );
    let (calls, maps) = (record(&phone, 0, 0), record(&phone, 1, 2));
    let (widget, dock_maps) = (record(&phone, 1, 1), record(&phone, 0, 1));
    let made = draft.create_folder(&[id(8), id(0)], "Work").unwrap();
    draft.rename_folder(travel, "Trips").unwrap();
    let mut expected = phone.clone();
    state(&mut expected)[0] = Value::Array(vec![dock_maps.clone()]);
    let mut trips = travel_record.clone();
    trips.as_dictionary_mut().unwrap()["displayName"] = "Trips".into();
    state(&mut expected)[1] = Value::Array(vec![
        trips,
        widget.clone(),
        folder("Work", vec![vec![maps.clone(), calls.clone()]]),
    ]);
    assert_eq!(draft.materialize(), expected);
    assert_eq!(
        draft.folder_edits(),
        [
            FolderEdit::Renamed {
                id: travel,
                from: "Travel".into(),
                to: "Trips".into()
            },
            FolderEdit::Created {
                id: made,
                name: "Work".into()
            },
        ]
    );
    // Dissolved: the first app takes Travel's cell, the rest the next empty cells.
    draft.dissolve_folder(travel).unwrap();
    state(&mut expected)[1] = Value::Array(vec![
        tickets[0].clone(),
        widget,
        folder("Work", vec![vec![maps, calls]]),
        tickets[1].clone(),
        stays[0].clone(),
        stays[1].clone(),
    ]);
    assert_eq!(draft.materialize(), expected);
    assert_eq!(
        draft.folder_edits(),
        [
            FolderEdit::Removed {
                id: travel,
                name: "Travel".into()
            },
            FolderEdit::Created {
                id: made,
                name: "Work".into()
            },
        ]
    );
    // A created folder that grew a page writes both pages.
    let mut draft = draft_of(phone.clone());
    let made = draft.create_folder(&[id(8)], "Work").unwrap();
    draft.move_item(id(0), at(Folder(made, 0), 1)).unwrap();
    assert_eq!(draft.folder_pages(made), 1);
    while draft.undo() {}
    assert_eq!(draft.materialize(), phone);
    assert!(draft.folder_edits().is_empty());
}

#[test]
fn saved_folders_restore_into_another_draft_as_one_edit() {
    let phone = without_meter(fixture());
    let mut saved = draft_of(phone.clone());
    saved.create_folder(&[id(8), id(0)], "Work").unwrap();
    saved.rename_folder(id(2), "Trips").unwrap();
    saved.dissolve_folder(id(2)).unwrap();
    let folders = saved.folders();
    assert_eq!(folders.created.values().collect::<Vec<_>>(), ["Work"]);
    assert_eq!(
        folders.renamed.get(&id(2)).map(String::as_str),
        Some("Trips")
    );
    // The other draft already used the first created id for something else.
    let mut fresh = draft_of(phone.clone());
    let own = fresh.create_folder(&[id(1)], "Own").unwrap();
    assert!(fresh.undo());
    let revision = fresh.revision();
    assert_eq!(
        fresh
            .preview_folders(saved.layout(), &folders)
            .unwrap()
            .len(),
        saved.preview().len()
    );
    assert_eq!(fresh.revision(), revision);
    fresh
        .restore_folders(saved.layout().clone(), &folders)
        .unwrap();
    assert_eq!(fresh.materialize(), saved.materialize());
    assert_eq!(fresh.folder_edits().len(), saved.folder_edits().len());
    assert!(fresh.layout().values().flatten().all(|&other| other != own));
    assert!(fresh.undo());
    assert_eq!(fresh.materialize(), phone);
    // An id that is neither original nor listed as created is refused.
    let mut unknown = saved.layout().clone();
    unknown.get_mut(&Dock).unwrap().push(id(40));
    assert_eq!(
        fresh.restore_folders(unknown, &folders),
        Err(Error::Unknown(id(40)))
    );
}

#[test]
fn proposals_show_folder_names_and_refuse_to_empty_folders() {
    let mut draft = draft_of(fixture());
    let made = draft.create_folder(&[id(8)], "Work").unwrap();
    draft.rename_folder(id(2), "Trips").unwrap();
    let shared = read(&draft, "demo");
    let items = shared["items"].as_array().unwrap();
    let label = |n: PlacementId| {
        items
            .iter()
            .find(|item| item["id"] == json!(n))
            .map(|item| (item["label"].clone(), item["movable"].clone()))
    };
    assert_eq!(label(made), Some((json!("Work"), json!(true))));
    assert_eq!(label(id(2)), Some((json!("Trips"), json!(true))));
    let request = |moves| json!({"share":"demo","revision":2,"moves":moves});
    let out = json!([{"id":8,"to":{"list":"dock","index":2}}]);
    assert_eq!(
        prepare(&draft, "demo", request(out)).err().as_deref(),
        Some("Folders can only be created or removed in the editor.")
    );
    let into = json!([{"id":0,"to":{"list":{"folder":[made,0]},"index":1}}]);
    let pending = prepare(&draft, "demo", request(into)).unwrap();
    pending.accept(&mut draft, "demo").unwrap();
    assert_eq!(draft.layout()[&Folder(made, 0)], [id(8), id(0)]);
    assert!(draft.layout()[&Shelf].is_empty());
}
