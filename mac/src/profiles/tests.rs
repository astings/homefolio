use super::*;
use homefolio::{Folders, Snapshot};
use plist::{Dictionary, Value};
use std::os::unix::fs::PermissionsExt;

#[test]
fn profiles_survive_relaunch_and_switch_as_single_undoable_edits() {
    let dir = tempfile::tempdir().unwrap();
    let dir = &dir.path().join("demo");
    let mut draft = sample::load();
    let weekend = draft.layout().clone();
    files::save(dir, &draft, &weekend, &Folders::default(), "Weekend", None).unwrap();
    let folder = List::Folder(weekend[&List::Page(0)][0], 0);
    draft
        .move_item(
            weekend[&folder][1],
            Position {
                list: List::Dock,
                index: 0,
            },
        )
        .unwrap();
    let work = draft.layout().clone();
    files::save(dir, &draft, &work, &Folders::default(), "Work", None).unwrap();
    assert!(files::save(dir, &draft, &work, &Folders::default(), "Weekend", None).is_err());
    assert!(files::save(dir, &draft, &work, &Folders::default(), "../escape", None).is_err());
    let file = dir.join("profiles/Work.plist");
    assert_eq!(
        fs::metadata(file).unwrap().permissions().mode() & 0o777,
        0o600
    );

    let mut fresh = sample::load();
    let entries = files::load(dir, &fresh).unwrap();
    assert_eq!(entries[0].name, "Weekend");
    assert_eq!(entries[1].name, "Work");
    for (i, expected) in [(1, &work), (0, &weekend), (1, &work)] {
        fresh
            .replace_layout(entries[i].layout.clone().unwrap().0)
            .unwrap();
        assert_eq!(fresh.layout(), expected);
    }
    assert!(fresh.undo());
    assert_eq!(fresh.layout(), &weekend);
}

#[test]
fn incompatible_phones_snapshots_and_damaged_files_are_isolated() {
    let root = tempfile::tempdir().unwrap();
    let dir = &root.path().join("demo");
    let draft = sample::load();
    files::save(
        dir,
        &draft,
        draft.layout(),
        &Folders::default(),
        "Work",
        None,
    )
    .unwrap();
    let path = dir.join("profiles/Work.plist");
    let other = root.path().join("other");
    fs::create_dir_all(other.join("profiles")).unwrap();
    fs::copy(&path, other.join("profiles/Work.plist")).unwrap();
    assert!(
        files::load(&other, &draft).unwrap()[0]
            .layout
            .as_ref()
            .unwrap_err()
            .contains("different phone")
    );

    let mut source = draft.snapshot().source().clone();
    let root = source.as_dictionary_mut().unwrap();
    root["metrics"].as_dictionary_mut().unwrap()["homeScreenIconRows"] = 7u64.into();
    let inventory = root["inventory"].as_array_mut().unwrap();
    inventory.remove(0);
    inventory[0]
        .as_dictionary_mut()
        .unwrap()
        .insert("IsDemotedApp".into(), true.into());
    inventory
        .push(Dictionary::from_iter([("CFBundleIdentifier", Value::from("example.new"))]).into());
    let changed = Draft::new(Snapshot::parse(source).unwrap());
    let message = files::load(dir, &changed)
        .unwrap()
        .pop()
        .unwrap()
        .layout
        .unwrap_err();
    for issue in [
        "Grid changed",
        "New example.new",
        "Missing example.calls",
        "Offloaded or placeholder example.maps",
    ] {
        assert!(message.contains(issue));
    }

    fs::write(dir.join("profiles/Broken.plist"), "broken").unwrap();
    // The dock's first entry, then a number that is neither a placement nor a gap.
    for (name, number) in [("Duplicate", 1i64), ("Negative", -2)] {
        let mut invalid = Value::from_file(&path).unwrap();
        let lists = invalid.as_dictionary_mut().unwrap()["lists"]
            .as_array_mut()
            .unwrap();
        lists[0].as_dictionary_mut().unwrap()["items"]
            .as_array_mut()
            .unwrap()[0] = number.into();
        invalid
            .to_file_binary(dir.join(format!("profiles/{name}.plist")))
            .unwrap();
    }
    let entries = files::load(dir, &draft).unwrap();
    assert_eq!(entries.len(), 4);
    assert!(entries[..3].iter().all(|entry| entry.layout.is_err()));
    assert_eq!(&entries[3].layout.as_ref().unwrap().0, draft.layout());
}

#[cfg(debug_assertions)]
#[test]
fn picker_names_copies_and_opens_on_one_click_that_undo_reverts() {
    use gpui::{TestAppContext, VisualTestContext};
    let mut app = TestAppContext::single();
    let (editor, cx) = app.add_window_view(Editor::new);
    cx.simulate_resize(size(px(610.), px(650.)));
    let click = |cx: &mut VisualTestContext, id: &'static str| {
        cx.run_until_parked();
        cx.update(|window, app| window.draw(app).clear(app));
        let target = cx
            .debug_bounds(id)
            .unwrap_or_else(|| panic!("missing {id}"));
        cx.simulate_click(target.center(), Default::default());
    };
    cx.simulate_keystrokes("cmd-p cmd-s");
    cx.simulate_input("work");
    cx.simulate_keystrokes("enter");
    click(cx, "profile-duplicate-0");
    click(cx, "profile-submit");
    click(cx, "profile-rename-1");
    cx.simulate_keystrokes("cmd-backspace");
    cx.simulate_input("weekend");
    click(cx, "profile-submit");
    editor.read_with(cx, |e, _| {
        let names: Vec<_> = e
            .profiles
            .as_ref()
            .unwrap()
            .entries
            .iter()
            .map(|p| p.name.as_str())
            .collect();
        assert_eq!(names, ["weekend", "work"]);
    });
    cx.simulate_keystrokes("escape d space right enter cmd-p");
    // A profile that stopped fitting, here by losing its dock, stays shut and says so.
    editor.update(cx, |e, _| {
        let saved = e.profiles.as_mut().unwrap().entries[1].layout.as_mut();
        saved.unwrap().0.get_mut(&List::Dock).unwrap().clear();
    });
    click(cx, "profile-open-1");
    editor.read_with(cx, |e, _| {
        assert_eq!(
            e.profiles.as_ref().unwrap().notice,
            "This profile no longer matches the layout"
        );
        assert_eq!(e.draft.preview().len(), 2);
    });
    // One click opens, with nothing to confirm.
    click(cx, "profile-open-0");
    editor.read_with(cx, |e, _| {
        assert!(e.profiles.is_none() && e.draft.preview().is_empty());
        assert_eq!(e.status, "Opened weekend · ⌘Z to undo");
    });
    cx.simulate_keystrokes("cmd-z");
    editor.read_with(cx, |e, _| assert_eq!(e.draft.preview().len(), 2));
}

#[test]
fn keyboard_selects_and_opens_a_profile() {
    let mut app = gpui::TestAppContext::single();
    let (editor, cx) = app.add_window_view(Editor::new);
    cx.simulate_keystrokes("cmd-p cmd-s");
    cx.simulate_input("saved");
    cx.simulate_keystrokes("enter escape d space right enter cmd-p tab tab enter");
    cx.simulate_event(gpui::KeyUpEvent {
        keystroke: gpui::Keystroke::parse("enter").unwrap(),
    });
    let revision = editor.read_with(cx, |e, _| {
        assert!(e.profiles.is_none() && e.draft.preview().is_empty());
        assert_eq!(e.status, "Opened saved · ⌘Z to undo");
        e.draft.revision()
    });
    // Opening it again changes nothing. The status says so, and there is no new step to undo.
    cx.simulate_keystrokes("cmd-p tab tab enter");
    cx.simulate_event(gpui::KeyUpEvent {
        keystroke: gpui::Keystroke::parse("enter").unwrap(),
    });
    editor.read_with(cx, |e, _| {
        assert!(e.profiles.is_none());
        assert_eq!(e.status, "saved matches the current layout");
        assert_eq!(e.draft.revision(), revision);
    });
    cx.simulate_keystrokes("cmd-z");
    editor.read_with(cx, |e, _| assert_eq!(e.draft.preview().len(), 2));
}

#[test]
fn gaps_round_trip_and_version_1_files_open_packed() {
    let root = tempfile::tempdir().unwrap();
    let dir = &root.path().join("demo");
    let mut draft = sample::load();
    let page = List::Page(0);
    let ids = &draft.layout()[&page];
    let late = ids.len() - 2;
    assert!(ids[late].is_gap());
    draft
        .move_item(
            ids[3],
            Position {
                list: page,
                index: late,
            },
        )
        .unwrap();
    files::save(
        dir,
        &draft,
        draft.layout(),
        &Folders::default(),
        "Gaps",
        None,
    )
    .unwrap();
    let mut fresh = sample::load();
    let (saved, _) = files::load(dir, &fresh).unwrap().remove(0).layout.unwrap();
    assert_eq!(&saved, draft.layout());
    fresh.replace_layout(saved).unwrap();
    assert_eq!(fresh.layout(), draft.layout());

    // Version 2: the same lists, without folder entries.
    let path = dir.join("profiles/Gaps.plist");
    let mut v2 = Value::from_file(&path).unwrap();
    let data = v2.as_dictionary_mut().unwrap();
    data.insert("version".into(), 2u64.into());
    data.remove("created");
    data.remove("renamed");
    v2.to_file_binary(&path).unwrap();
    let entries = files::load(dir, &fresh).unwrap();
    assert_eq!(&entries[0].layout.as_ref().unwrap().0, draft.layout());

    // Written the way version 1 did: placements numbered in original order, no gaps.
    let original = fresh.snapshot().original();
    let slots: Vec<_> = original
        .values()
        .flatten()
        .filter(|id| !id.is_gap())
        .collect();
    let mut old = original.clone();
    old.get_mut(&List::Dock).unwrap().reverse();
    let rows = old
        .values()
        .map(|ids| {
            let numbers = ids.iter().filter(|id| !id.is_gap());
            Value::Array(
                numbers
                    .map(|id| (slots.iter().position(|s| *s == id).unwrap() as u64).into())
                    .collect(),
            )
        })
        .collect();
    let file = Dictionary::from_iter([
        ("version", Value::from(1u64)),
        ("phone", "demo".into()),
        ("source", fresh.snapshot().source().clone()),
        ("lists", Value::Array(rows)),
    ]);
    Value::from(file)
        .to_file_binary(dir.join("profiles/Old.plist"))
        .unwrap();
    let mut legacy = sample::load();
    let entries = files::load(dir, &legacy).unwrap();
    assert_eq!(entries[1].name, "Old");
    legacy
        .replace_layout(entries[1].layout.clone().unwrap().0)
        .unwrap();
    assert_eq!(legacy.layout(), &old);
    assert_eq!(legacy.preview().len(), 2);
}

#[test]
fn a_saved_added_page_reopens_and_items_from_a_deleted_page_show_on_the_shelf() {
    let root = tempfile::tempdir().unwrap();
    let dir = &root.path().join("demo");
    let mut draft = sample::load();
    let count = draft.page_count();
    let items = draft.layout()[&List::Page(0)]
        .iter()
        .filter(|id| !id.is_gap())
        .count();
    draft.add_page(count).unwrap();
    draft.delete_page(0).unwrap();
    files::save(
        dir,
        &draft,
        draft.layout(),
        &Folders::default(),
        "Pages",
        None,
    )
    .unwrap();
    let mut fresh = sample::load();
    let (saved, _) = files::load(dir, &fresh).unwrap().remove(0).layout.unwrap();
    assert_eq!(&saved, draft.layout());
    fresh.replace_layout(saved).unwrap();
    assert_eq!(fresh.page_count(), count);
    assert!(
        fresh.layout()[&List::Page(count - 1)]
            .iter()
            .all(|id| id.is_gap())
    );
    let shelved = fresh
        .preview()
        .iter()
        .filter(|change| change.to.list == List::Shelf)
        .count();
    assert_eq!(shelved, items);
}

#[test]
fn created_renamed_and_dissolved_folders_survive_a_profile_round_trip() {
    let root = tempfile::tempdir().unwrap();
    let dir = &root.path().join("demo");
    let mut draft = sample::load();
    let page = &draft.layout()[&List::Page(0)];
    let (camera, music) = (page[3], page[4]);
    let made = draft.create_folder(&[camera, music], "Daily").unwrap();
    let find = |draft: &Draft, name| {
        let at = matches(draft, name)[0];
        draft.layout()[&at.list][at.index]
    };
    let (travel, design) = (find(&draft, "Travel"), find(&draft, "Design"));
    draft.rename_folder(travel, "Trips").unwrap();
    draft.dissolve_folder(design).unwrap();
    files::save(
        dir,
        &draft,
        draft.layout(),
        &draft.folders(),
        "Folders",
        None,
    )
    .unwrap();

    // A fresh draft with a created folder of its own, so ids differ.
    let mut fresh = sample::load();
    let other = fresh.layout()[&List::Page(0)][5];
    fresh.create_folder(&[other], "").unwrap();
    let entries = files::load(dir, &fresh).unwrap();
    let (layout, folders) = entries[0].layout.clone().unwrap();
    assert_eq!(folders.created.values().collect::<Vec<_>>(), ["Daily"]);
    assert_eq!(folders.renamed.values().collect::<Vec<_>>(), ["Trips"]);
    fresh.restore_folders(layout, &folders).unwrap();
    let daily = find(&fresh, "Daily");
    assert_ne!(daily, made);
    assert_eq!(fresh.layout()[&List::Folder(daily, 0)], [camera, music]);
    assert_eq!(fresh.folder_name(travel), Some("Trips"));
    assert_eq!(fresh.folder_pages(design), 0);
    assert_eq!(fresh.folder_edits().len(), 3);
    // One undo returns to the draft before opening.
    assert!(fresh.undo());
    assert_eq!(fresh.folder_name(travel), Some("Travel"));
    // Renaming the file keeps it, since it reopens as what was saved.
    let (layout, folders) = entries[0].layout.clone().unwrap();
    files::save(dir, &fresh, &layout, &folders, "Renamed", Some("Folders")).unwrap();
    let names: Vec<_> = files::load(dir, &fresh)
        .unwrap()
        .into_iter()
        .map(|entry| entry.name)
        .collect();
    assert_eq!(names, ["Renamed"]);
}

// Invented records for a phone whose layout changes between two reads.
fn app(name: &str) -> Value {
    Dictionary::from_iter([
        (
            "bundleIdentifier",
            format!("example.{}", name.to_lowercase()),
        ),
        ("displayName", name.to_owned()),
    ])
    .into()
}

fn apps(names: &str) -> Vec<Value> {
    names.split_whitespace().map(app).collect()
}

fn folder(name: &str, members: &str) -> Value {
    Dictionary::from_iter([
        ("listType", Value::from("folder")),
        ("displayName", name.into()),
        ("iconLists", Value::Array(vec![Value::Array(apps(members))])),
    ])
    .into()
}

// Two cells wide and two high.
fn widget() -> Value {
    Dictionary::from_iter([
        ("iconType", "custom"),
        ("gridSize", "small"),
        ("containerBundleIdentifier", "example.alpha"),
    ])
    .into()
}

// Four columns and `rows` rows: the dock, the pages, then every installed app by name. Those
// in no list start in the App Library.
fn source(rows: u64, dock: &str, pages: Vec<Vec<Value>>, installed: &str) -> Value {
    let metrics = [
        ("homeScreenIconColumns", 4),
        ("homeScreenIconRows", rows),
        ("homeScreenIconDockMaxCount", 4),
        ("homeScreenIconFolderColumns", 3),
        ("homeScreenIconFolderRows", 3),
    ]
    .map(|(key, size)| (key, Value::from(size)));
    let mut lists = vec![Value::Array(apps(dock))];
    lists.extend(pages.into_iter().map(Value::Array));
    let inventory = installed.split_whitespace().map(|name| {
        let bundle = format!("example.{}", name.to_lowercase());
        Dictionary::from_iter([("CFBundleIdentifier", bundle)]).into()
    });
    Dictionary::from_iter([
        ("metrics", Value::Dictionary(Dictionary::from_iter(metrics))),
        ("iconState", Value::Array(lists)),
        ("inventory", Value::Array(inventory.collect())),
    ])
    .into()
}

fn phone(rows: u64, dock: &str, pages: Vec<Vec<Value>>, installed: &str) -> Draft {
    Draft::new(Snapshot::parse(source(rows, dock, pages, installed)).unwrap())
}

// What a draft shows: the labels of each list in order, "Empty" for a free cell. Folder pages
// go by the folder's name. The App Library is sorted, since its order is not part of a layout.
fn shown(draft: &Draft) -> BTreeMap<String, Vec<String>> {
    let name = |id| layout::name(draft, id).to_owned();
    let lists = draft.layout().iter().map(|(&list, ids)| {
        let key = match list {
            List::Folder(folder, page) => format!("{} {page}", name(folder)),
            other => format!("{other:?}"),
        };
        let mut labels: Vec<_> = ids.iter().copied().map(name).collect();
        if list == List::Library {
            labels.sort();
        }
        (key, labels)
    });
    lists.collect()
}

fn named(draft: &Draft, label: &str) -> PlacementId {
    let mut ids = draft.layout().values().flatten().copied();
    ids.find(|&id| layout::name(draft, id) == label).unwrap()
}

fn relocate(draft: &mut Draft, label: &str, list: List, index: usize) {
    let id = named(draft, label);
    draft.move_item(id, Position { list, index }).unwrap();
}

// Save the draft's arrangement as the only profile of a phone, and give that phone's folder.
fn keep(draft: &Draft) -> (tempfile::TempDir, std::path::PathBuf) {
    let root = tempfile::tempdir().unwrap();
    let dir = root.path().join("phone");
    files::save(&dir, draft, draft.layout(), &draft.folders(), "Work", None).unwrap();
    (root, dir)
}

fn entry(dir: &std::path::Path, current: &Draft) -> Profile {
    files::load(dir, current).unwrap().remove(0)
}

// Open the way the picker does.
fn open(current: &mut Draft, entry: &Profile) {
    let (layout, folders) = entry.layout.clone().unwrap();
    current.restore_folders(layout, &folders).unwrap();
}

fn refusal(dir: &std::path::Path, current: &Draft) -> String {
    let issue = entry(dir, current).layout.unwrap_err();
    assert!(current.preview().is_empty() && current.revision() == 0);
    issue
}

const INSTALLED: &str = "Phone Mail Alpha Bravo Charlie Delta Echo Foxtrot Golf Hotel India";

#[test]
fn an_earlier_profile_opens_after_another_one_was_applied() {
    let fresh = || {
        let first = [
            apps("Alpha Bravo Charlie"),
            vec![folder("Tools", "Delta Echo")],
        ]
        .concat();
        phone(
            6,
            "Phone Mail",
            vec![first, apps("Foxtrot Golf")],
            INSTALLED,
        )
    };
    let mut weekend = fresh();
    relocate(&mut weekend, "Alpha", List::Dock, 0);
    relocate(&mut weekend, "Golf", List::Page(1), 9);
    relocate(&mut weekend, "Charlie", List::Library, 0);
    let (_root, dir) = keep(&weekend);
    // Work has no folder, keeps Mail off the Home Screen and Charlie on it, and moves Foxtrot.
    let mut work = fresh();
    let tools = named(&work, "Tools");
    work.dissolve_folder(tools).unwrap();
    relocate(&mut work, "Mail", List::Library, 0);
    relocate(&mut work, "Foxtrot", List::Page(0), 12);
    // The phone after Work was applied to it. A read names the apps that are on no page.
    let names = BTreeMap::from([("example.mail".to_owned(), "Mail".to_owned())]);
    let applied = Snapshot::parse_named(work.materialize(), &names).unwrap();
    let mut current = Draft::new(applied);
    assert_ne!(current.snapshot().source(), weekend.snapshot().source());
    let before = current.layout().clone();
    let file = dir.join("profiles/Work.plist");
    let bytes = fs::read(&file).unwrap();
    let saved = entry(&dir, &current);
    assert_eq!(saved.note, "");
    open(&mut current, &saved);
    assert_eq!(shown(&current), shown(&weekend));
    // Opening reads the file and never writes it.
    assert_eq!(fs::read(&file).unwrap(), bytes);
    // One undo returns to the layout from before.
    assert!(current.undo());
    assert_eq!(current.layout(), &before);
    assert!(!current.undo());
}

#[test]
fn apps_installed_since_follow_the_last_item_of_the_last_page() {
    let pages = |first: &str| vec![apps(first), apps("Charlie Delta")];
    let saved = phone(6, "Phone", pages("Alpha Bravo"), INSTALLED);
    let (_root, dir) = keep(&saved);
    // Zulu went onto the first page. Yankee is in the App Library only.
    let installed = format!("{INSTALLED} Zulu Yankee");
    let mut current = phone(6, "Phone", pages("Alpha Zulu Bravo"), &installed);
    let profile = entry(&dir, &current);
    assert_eq!(profile.note, "1 new");
    open(&mut current, &profile);
    let mut expected = shown(&saved);
    expected.get_mut("Page(1)").unwrap()[2] = "Zulu".into();
    let library = expected.get_mut("Library").unwrap();
    library.push("example.yankee".into());
    library.sort();
    assert_eq!(shown(&current), expected);

    // A last page without room sends the rest to new last pages.
    let saved = phone(1, "Phone", vec![apps("Alpha Bravo Charlie")], INSTALLED);
    let (_root, dir) = keep(&saved);
    let pages = vec![apps("Zulu Alpha Bravo Charlie"), apps("Yankee Xray")];
    let mut current = phone(1, "Phone", pages, &format!("{INSTALLED} Zulu Yankee Xray"));
    let profile = entry(&dir, &current);
    assert_eq!(profile.note, "3 new");
    open(&mut current, &profile);
    let view = shown(&current);
    assert_eq!(view["Page(0)"], ["Alpha", "Bravo", "Charlie", "Zulu"]);
    assert_eq!(view["Page(1)"], ["Yankee", "Xray", "Empty", "Empty"]);
}

#[test]
fn an_app_deleted_since_leaves_its_cell_empty() {
    let pages = |first: &str| vec![apps(first), apps("Delta Echo")];
    let saved = phone(6, "Phone Mail", pages("Alpha Bravo Charlie"), INSTALLED);
    let (_root, dir) = keep(&saved);
    let installed = INSTALLED.replace("Bravo ", "");
    let mut current = phone(6, "Phone Mail", pages("Alpha Charlie"), &installed);
    let profile = entry(&dir, &current);
    assert_eq!(profile.note, "1 missing");
    open(&mut current, &profile);
    let mut expected = shown(&saved);
    expected.get_mut("Page(0)").unwrap()[1] = "Empty".into();
    assert_eq!(shown(&current), expected);
}

#[test]
fn folders_match_by_name_are_created_or_go_with_apps_new_and_missing() {
    let first = |tools: &str, other: Value| {
        let mut page = apps("Alpha");
        page.extend([folder("Tools", tools), other]);
        page.extend(apps("Bravo"));
        vec![page]
    };
    let games = folder("Games", "Foxtrot Golf");
    let mut saved = phone(6, "Phone Mail", first("Delta Echo", games), INSTALLED);
    let tools = List::Folder(named(&saved, "Tools"), 0);
    relocate(&mut saved, "Bravo", tools, 2);
    let (_root, dir) = keep(&saved);
    // Since then: Mail and Echo deleted, Zulu installed, Games replaced by Extra.
    let installed = INSTALLED.replace("Mail ", "").replace("Echo ", "") + " Zulu";
    let extra = folder("Extra", "Golf Zulu Foxtrot");
    let mut current = phone(6, "Phone", first("Delta", extra), &installed);
    let (kept, before) = (named(&current, "Tools"), current.layout().clone());
    let profile = entry(&dir, &current);
    assert_eq!(profile.note, "1 new · 2 missing");
    open(&mut current, &profile);
    let view = shown(&current);
    assert_eq!(view["Dock"], ["Phone"]);
    // Bravo's cell was empty in the profile, after its last item, so Zulu takes it.
    assert_eq!(
        view["Page(0)"][..5],
        ["Alpha", "Tools", "Games", "Zulu", "Empty"]
    );
    assert_eq!(view["Tools 0"], ["Delta", "Bravo"]);
    assert_eq!(view["Games 0"], ["Foxtrot", "Golf"]);
    assert!(!view.contains_key("Extra 0"));
    // Tools is the phone's own folder. Games is new and Extra is removed.
    assert_eq!(named(&current, "Tools"), kept);
    let edit = |edit| match edit {
        homefolio::FolderEdit::Created { name, .. } => format!("+{name}"),
        homefolio::FolderEdit::Removed { name, .. } => format!("-{name}"),
        homefolio::FolderEdit::Renamed { to, .. } => format!("={to}"),
    };
    let edits: Vec<_> = current.folder_edits().into_iter().map(edit).collect();
    assert_eq!(edits, ["-Extra", "+Games"]);
    assert!(current.undo());
    assert_eq!(current.layout(), &before);

    // Two folders of one name on a side that the other side also names cannot be told apart.
    let twice = vec![vec![
        folder("Tools", "Delta"),
        folder("Tools", "Alpha Bravo"),
    ]];
    let doubled = phone(6, "Phone", twice, &installed);
    assert_eq!(refusal(&dir, &doubled), "Duplicate folder Tools");
}

#[test]
fn a_profile_with_gaps_keeps_them() {
    let mut saved = phone(6, "Phone", vec![apps("Alpha Bravo Charlie")], INSTALLED);
    relocate(&mut saved, "Charlie", List::Page(0), 9);
    relocate(&mut saved, "Alpha", List::Page(0), 5);
    let (_root, dir) = keep(&saved);
    let pages = vec![apps("Bravo Zulu Charlie Alpha")];
    let mut current = phone(6, "Phone", pages, &format!("{INSTALLED} Zulu"));
    let profile = entry(&dir, &current);
    open(&mut current, &profile);
    let mut expected = shown(&saved);
    assert_eq!(expected["Page(0)"][..3], ["Empty", "Bravo", "Empty"]);
    expected.get_mut("Page(0)").unwrap()[10] = "Zulu".into();
    assert_eq!(shown(&current), expected);
}

#[test]
fn a_changed_grid_phone_widget_or_a_repeated_app_refuses_and_changes_nothing() {
    let pages = |first: Vec<Value>, second: Vec<Value>| vec![first, second];
    let first = || [vec![widget()], apps("Alpha Bravo")].concat();
    let saved = phone(6, "Phone", pages(first(), apps("Charlie")), INSTALLED);
    let (root, dir) = keep(&saved);
    let changed = |rows, first: Vec<Value>, second: Vec<Value>| {
        phone(rows, "Phone", pages(first, second), INSTALLED)
    };
    let grid = changed(5, first(), apps("Charlie"));
    assert!(refusal(&dir, &grid).starts_with("Grid changed"));
    let moved = changed(
        6,
        [apps("Alpha Bravo"), vec![widget()]].concat(),
        apps("Charlie"),
    );
    assert_eq!(refusal(&dir, &moved), "Widgets or fixed items changed");
    let added = changed(6, first(), [apps("Charlie"), vec![widget()]].concat());
    assert_eq!(refusal(&dir, &added), "Widgets or fixed items changed");
    let repeated = changed(6, first(), apps("Charlie Alpha"));
    assert_eq!(refusal(&dir, &repeated), "Duplicate example.alpha");
    // The same file under another phone's folder, with a layout that has moved on.
    let other = root.path().join("other");
    fs::create_dir_all(other.join("profiles")).unwrap();
    fs::copy(
        dir.join("profiles/Work.plist"),
        other.join("profiles/Work.plist"),
    )
    .unwrap();
    let later = changed(6, first(), apps("Delta Charlie"));
    assert_eq!(refusal(&other, &later), "Saved for a different phone");
    // That layout is no obstacle on the phone the profile was saved for.
    assert_eq!(entry(&dir, &later).note, "");
}

#[test]
fn a_record_the_model_keeps_in_place_stays_or_the_profile_refuses() {
    let clip = || -> Value {
        Dictionary::from_iter([("iconType", "webClip"), ("displayName", "Timetable")]).into()
    };
    let read = |before: &str, after: &str, installed: &str| {
        let page = [apps(before), vec![clip()], apps(after)].concat();
        phone(6, "Phone", vec![page], installed)
    };
    let mut saved = read("Alpha", "Bravo", INSTALLED);
    relocate(&mut saved, "Alpha", List::Page(0), 2);
    assert_eq!(
        shown(&saved)["Page(0)"][..3],
        ["Bravo", "Timetable", "Alpha"]
    );
    let (_root, dir) = keep(&saved);
    let mut current = read("Alpha", "Bravo Zulu", &format!("{INSTALLED} Zulu"));
    let profile = entry(&dir, &current);
    open(&mut current, &profile);
    let page = &shown(&current)["Page(0)"];
    assert_eq!(page[..4], ["Bravo", "Timetable", "Alpha", "Zulu"]);
    // The record in another cell is another layout of what the profile cannot move.
    let moved = read("", "Alpha Bravo", INSTALLED);
    assert_eq!(refusal(&dir, &moved), "Widgets or fixed items changed");
    // Without Bravo the record would be written one place earlier, which the model refuses.
    let fewer = read("Alpha", "", &INSTALLED.replace("Bravo ", ""));
    assert_eq!(refusal(&dir, &fewer), "Does not fit the current layout");
}

#[test]
fn versions_1_2_and_3_open_in_a_layout_that_moved_on() {
    let mut saved = phone(
        6,
        "Phone Mail",
        vec![apps("Alpha Bravo Charlie")],
        INSTALLED,
    );
    relocate(&mut saved, "Mail", List::Dock, 0);
    let (_root, dir) = keep(&saved);
    let path = dir.join("profiles/Work.plist");
    let latest = Value::from_file(&path).unwrap();
    let mut expected = shown(&saved);
    expected.get_mut("Page(0)").unwrap()[3] = "Zulu".into();
    for version in [3u64, 2, 1] {
        let mut file = latest.clone();
        let data = file.as_dictionary_mut().unwrap();
        data.insert("version".into(), version.into());
        if version < 3 {
            data.remove("created");
            data.remove("renamed");
            data.remove("library");
        }
        if version == 1 {
            // Version 1 wrote bare lists in the original order, without empty cells.
            for row in data["lists"].as_array_mut().unwrap() {
                let mut items = row.as_dictionary_mut().unwrap().remove("items").unwrap();
                let items = items.as_array_mut().unwrap();
                items.retain(|slot| slot.as_signed_integer() != Some(-1));
                *row = Value::Array(std::mem::take(items));
            }
        }
        file.to_file_binary(&path).unwrap();
        let pages = vec![apps("Charlie Zulu Alpha Bravo")];
        let mut current = phone(6, "Mail Phone", pages, &format!("{INSTALLED} Zulu"));
        let profile = entry(&dir, &current);
        assert_eq!(profile.note, "1 new", "version {version}");
        open(&mut current, &profile);
        assert_eq!(shown(&current), expected, "version {version}");
    }
}

#[test]
fn an_app_taken_out_of_the_library_is_told_apart_by_the_file_or_by_the_library() {
    // Display names order the App Library, here against the bundle identifiers.
    let names = |pairs: &[(&str, &str)]| -> BTreeMap<String, String> {
        let entry = |(app, name): &(&str, &str)| (format!("example.{app}"), name.to_string());
        pairs.iter().map(entry).collect()
    };
    let known = [
        ("hotel", "Zebra"),
        ("india", "Yak"),
        ("golf", "Xylo"),
        ("zulu", "Aardvark"),
    ];
    let read = |pages: &str, installed: &str| {
        let source = source(6, "Phone", vec![apps(pages)], installed);
        Draft::new(Snapshot::parse_named(source, &names(&known)).unwrap())
    };
    let installed = "Phone Alpha Bravo Golf Hotel India";
    let mut saved = read("Alpha Bravo", installed);
    relocate(&mut saved, "Zebra", List::Page(0), 2);
    let (_root, dir) = keep(&saved);
    let path = dir.join("profiles/Work.plist");
    let pulled = |current: &mut Draft| {
        let profile = entry(&dir, current);
        assert_eq!(profile.note, "");
        open(current, &profile);
        let view = shown(current);
        assert_eq!(view["Page(0)"][..3], ["Alpha", "Bravo", "Zebra"]);
        view["Library"].clone()
    };
    // The file lists the saved Library, so one app more or one less there changes nothing.
    let more = || read("Bravo Alpha", &format!("{installed} Zulu"));
    let fewer = || read("Bravo Alpha", "Phone Alpha Bravo Golf Hotel");
    assert_eq!(pulled(&mut more()), ["Aardvark", "Xylo", "Yak"]);
    assert_eq!(pulled(&mut fewer()), ["Xylo"]);
    // A list that names another app than the saved Library holds is a damaged file.
    let file = Value::from_file(&path).unwrap();
    let mut wrong = file.clone();
    wrong.as_dictionary_mut().unwrap()["library"]
        .as_array_mut()
        .unwrap()[0] = "example.other".into();
    wrong.to_file_binary(&path).unwrap();
    assert!(refusal(&dir, &more()).starts_with("Damaged"));

    // A file from before the list: the current Library's names give the order back while it
    // holds every app the saved one held.
    let mut earlier = file;
    earlier.as_dictionary_mut().unwrap().remove("library");
    earlier.to_file_binary(&path).unwrap();
    assert_eq!(pulled(&mut more()), ["Aardvark", "Xylo", "Yak"]);
    // Without India that order is unknown, and so is the app taken out of it.
    assert_eq!(refusal(&dir, &fewer()), "App Library changed");
    // A profile that leaves the Library alone does not depend on the order.
    let (_root, dir) = keep(&read("Alpha Bravo", installed));
    let path = dir.join("profiles/Work.plist");
    let mut earlier = Value::from_file(&path).unwrap();
    earlier.as_dictionary_mut().unwrap().remove("library");
    earlier.to_file_binary(&path).unwrap();
    let mut current = fewer();
    let profile = entry(&dir, &current);
    assert_eq!(profile.note, "");
    open(&mut current, &profile);
    assert_eq!(shown(&current)["Page(0)"][..2], ["Alpha", "Bravo"]);
    assert_eq!(shown(&current)["Library"], ["Xylo", "Zebra"]);
}

#[test]
fn an_app_taken_out_of_the_library_is_the_same_app_after_one_there_was_renamed() {
    let read = |hotel: &str| {
        let names = [("hotel", hotel), ("india", "Yak"), ("golf", "Xylo")];
        let names = names.map(|(app, name)| (format!("example.{app}"), name.to_owned()));
        let installed = "Phone Alpha Bravo Charlie Delta Golf Hotel India";
        // Two folders of one name, which only the same source tells apart.
        let tools = vec![folder("Tools", "Charlie"), folder("Tools", "Delta")];
        let page = [apps("Alpha Bravo"), tools].concat();
        let source = source(6, "Phone", vec![page], installed);
        Draft::new(Snapshot::parse_named(source, &names.into()).unwrap())
    };
    // Saved while the Library read Xylo, Yak, Zebra.
    let mut saved = read("Zebra");
    relocate(&mut saved, "Zebra", List::Page(0), 4);
    let (_root, dir) = keep(&saved);
    // An update renames Zebra, which now comes first there. The source holds no names.
    let mut current = read("Wombat");
    assert_eq!(current.snapshot().source(), saved.snapshot().source());
    let profile = entry(&dir, &current);
    assert_eq!(profile.note, "");
    open(&mut current, &profile);
    let view = shown(&current);
    let page = ["Alpha", "Bravo", "Tools", "Tools", "Wombat"];
    assert_eq!(view["Page(0)"][..5], page);
    assert_eq!(view["Library"], ["Xylo", "Yak"]);
    // A list that is not the saved Library is a damaged file, with the same source too.
    let path = dir.join("profiles/Work.plist");
    let mut wrong = Value::from_file(&path).unwrap();
    wrong.as_dictionary_mut().unwrap()["library"]
        .as_array_mut()
        .unwrap()[0] = "example.other".into();
    wrong.to_file_binary(&path).unwrap();
    assert!(refusal(&dir, &read("Wombat")).starts_with("Damaged"));
}

#[test]
fn the_picker_counts_new_and_missing_apps_and_the_status_repeats_them() {
    let mut app = gpui::TestAppContext::single();
    let (editor, cx) = app.add_window_view(Editor::new);
    let read = |first: &str, installed: &str| {
        phone(6, "Phone", vec![apps(first), apps("Delta")], installed)
    };
    let saved = read("Alpha Bravo Charlie", INSTALLED);
    editor.update_in(cx, |e, w, cx| e.install(saved, w, cx));
    cx.simulate_keystrokes("cmd-p cmd-s");
    cx.simulate_input("work");
    cx.simulate_keystrokes("enter escape");
    let installed = INSTALLED.replace("Bravo ", "") + " Zulu Yankee";
    let current = read("Zulu Alpha Yankee Charlie", &installed);
    editor.update_in(cx, |e, w, cx| e.install(current, w, cx));
    cx.simulate_keystrokes("cmd-p");
    editor.read_with(cx, |e, _| {
        let entries = &e.profiles.as_ref().unwrap().entries;
        assert_eq!(entries[0].note, "2 new · 1 missing");
    });
    cx.simulate_keystrokes("tab tab enter");
    cx.simulate_event(gpui::KeyUpEvent {
        keystroke: gpui::Keystroke::parse("enter").unwrap(),
    });
    editor.read_with(cx, |e, _| {
        assert!(e.profiles.is_none());
        assert_eq!(e.status, "Opened work · 2 new · 1 missing · ⌘Z to undo");
        assert_eq!(
            shown(&e.draft)["Page(0)"][..3],
            ["Alpha", "Empty", "Charlie"]
        );
        assert_eq!(shown(&e.draft)["Page(1)"][..3], ["Delta", "Zulu", "Yankee"]);
    });
    cx.simulate_keystrokes("cmd-z");
    editor.read_with(cx, |e, _| assert!(e.draft.preview().is_empty()));
}
