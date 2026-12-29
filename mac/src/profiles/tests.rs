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
