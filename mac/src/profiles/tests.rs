use super::*;
use homefolio::Snapshot;
use plist::{Dictionary, Value};
use std::os::unix::fs::PermissionsExt;

#[test]
fn profiles_survive_relaunch_and_switch_as_single_undoable_edits() {
    let dir = tempfile::tempdir().unwrap();
    let dir = &dir.path().join("demo");
    let mut draft = sample::load();
    let weekend = draft.layout().clone();
    files::save(dir, &draft, &weekend, "Weekend", None).unwrap();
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
    files::save(dir, &draft, &work, "Work", None).unwrap();
    assert!(files::save(dir, &draft, &work, "Weekend", None).is_err());
    assert!(files::save(dir, &draft, &work, "../escape", None).is_err());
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
            .replace_layout(entries[i].layout.clone().unwrap())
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
    files::save(dir, &draft, draft.layout(), "Work", None).unwrap();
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
    let mut invalid = Value::from_file(path).unwrap();
    let lists = invalid.as_dictionary_mut().unwrap()["lists"]
        .as_array_mut()
        .unwrap();
    lists[0].as_array_mut().unwrap()[0] = 1u64.into();
    invalid
        .to_file_binary(dir.join("profiles/Duplicate.plist"))
        .unwrap();
    let entries = files::load(dir, &draft).unwrap();
    assert_eq!(entries.len(), 3);
    assert!(entries[0].layout.is_err());
    assert!(entries[1].layout.is_err());
    assert_eq!(entries[2].layout.as_ref().unwrap(), draft.layout());
}

#[cfg(debug_assertions)]
#[test]
fn picker_names_copies_and_confirms_before_replacing_edits() {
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
    click(cx, "profile-open-1");
    editor.read_with(cx, |e, _| assert_eq!(e.draft.preview().len(), 2));
    cx.simulate_keystrokes("escape");
    editor.read_with(cx, |e, _| assert_eq!(e.draft.preview().len(), 2));
    click(cx, "profile-open-0");
    click(cx, "profile-submit");
    editor.read_with(cx, |e, _| {
        assert!(e.profiles.is_none() && e.draft.preview().is_empty())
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
    editor.read_with(cx, |e, _| {
        assert!(matches!(
            e.profiles.as_ref().unwrap().action,
            Some(Action::Open(0))
        ))
    });
    cx.simulate_keystrokes("enter");
    editor.read_with(cx, |e, _| {
        assert!(e.profiles.is_none() && e.draft.preview().is_empty())
    });
}
