//! Fault injection for the same recovery path as the Mac rehearsal.
use homefolio::{Draft, List, Pins, Position, Snapshot, recovery::*};
use plist::{Dictionary, Value};
use std::{collections::BTreeMap, fs};
use tempfile::tempdir;

fn page(source: &mut Value) -> &mut Vec<Value> {
    source.as_dictionary_mut().unwrap()["iconState"]
        .as_array_mut()
        .unwrap()[1]
        .as_array_mut()
        .unwrap()
}

enum Response {
    Accept,
    Timeout,
    Disconnect,
    Unexpected(Reading),
}

struct FakePhone {
    connected: Option<Reading>,
    response: Response,
    reads: usize,
    sends: usize,
}

impl Device for FakePhone {
    fn read(&mut self) -> Option<Reading> {
        self.reads += 1;
        self.connected.clone()
    }

    fn send(&mut self, archive: &Dictionary) -> Result<(), &'static str> {
        self.sends += 1;
        let source = &mut self.connected.as_mut().unwrap().source;
        let mut state = vec![archive["buttonBar"].clone()];
        state.extend_from_slice(archive["iconLists"].as_array().unwrap());
        source.as_dictionary_mut().unwrap()["iconState"] = Value::Array(state);
        match &self.response {
            Response::Accept => {}
            Response::Timeout => return Err("Timeout"),
            Response::Disconnect => self.connected = None,
            Response::Unexpected(actual) => self.connected = Some(actual.clone()),
        }
        Ok(())
    }
}

fn setup() -> (FakePhone, Reading, Draft) {
    let mut phone = FakePhone {
        connected: Some(Reading {
            device: "fake".into(),
            source: fixture(),
            inspected: true,
        }),
        response: Response::Accept,
        reads: 0,
        sends: 0,
    };
    let read = phone.read().unwrap();
    let mut draft = read.draft().unwrap();
    swap(&mut draft).unwrap();
    (phone, read, draft)
}

fn review(read: &Reading, draft: &Draft) -> Review {
    Review::prepare(read, draft).unwrap().unwrap()
}

#[test]
fn inspected_plain_apps_outside_the_sample_require_a_matching_device_and_build() {
    let (mut phone, mut before, _) = setup();
    let first = page(&mut before.source)[0].as_dictionary_mut().unwrap();
    first.remove("opaque");
    first.insert("displayName".into(), "Invented".into());
    before.device = "local-key / test build 1".into();
    let mut draft = before.draft().unwrap();
    swap(&mut draft).unwrap();
    let root = tempdir().unwrap();
    let original = root.path().join("before.plist");
    let mut updated = before.clone();
    updated.device = "local-key / test build 2".into();
    phone.connected = Some(updated.clone());
    assert_eq!(
        review(&before, &draft)
            .apply(&mut phone, &draft, true, &original)
            .unwrap_err(),
        "Device"
    );
    assert!(!original.exists());
    assert_eq!(phone.sends, 0);
    phone.connected = Some(before.clone());
    let result = review(&before, &draft)
        .apply(&mut phone, &draft, true, &original)
        .unwrap();
    assert_eq!(result.status, Status::Verified);
    assert!(updated.restore(&original).is_err());
    let after = result.observed.unwrap();
    let restore = after.restore(&original).unwrap();
    let result = Review::prepare_restore(&after, &restore, &original)
        .unwrap()
        .unwrap()
        .apply(&mut phone, &restore, true, &root.path().join("undo.plist"))
        .unwrap();
    assert_eq!(result.observed, Some(before));
    assert_eq!(phone.sends, 2);
}

fn multi_page() -> Reading {
    let (_, mut read, _) = setup();
    read.source = Value::from_reader_xml(&include_bytes!("fixtures/phone.plist")[..]).unwrap();
    read.source.as_dictionary_mut().unwrap()["inventory"]
        .as_array_mut()
        .unwrap()
        .push(
            Dictionary::from_iter([
                ("CFBundleIdentifier", Value::from("example.system")),
                ("SBAppTags", Value::Array(vec!["hidden".into()])),
            ])
            .into(),
        );
    read
}

#[test]
fn archive_excludes_installed_apps_that_are_not_placed_including_offloaded_apps() {
    let mut before = multi_page();
    let root = before.source.as_dictionary_mut().unwrap();
    let inventory = root["inventory"].as_array_mut().unwrap();
    inventory.push(
        Dictionary::from_iter([
            ("CFBundleIdentifier", Value::from("example.archived")),
            ("IsPlaceholder", true.into()),
        ])
        .into(),
    );
    // A widget's provider is not a Home Screen app placement.
    root["iconState"].as_array_mut().unwrap()[1]
        .as_array_mut()
        .unwrap()[1]
        .as_dictionary_mut()
        .unwrap()
        .insert("bundleIdentifier".into(), "example.unplaced".into());
    // A web clip is not an app placement either.
    root["iconState"].as_array_mut().unwrap()[2]
        .as_array_mut()
        .unwrap()[1]
        .as_dictionary_mut()
        .unwrap()
        .insert("bundleIdentifier".into(), "example.system".into());
    let archive = before.archive().unwrap();
    let pages = before.source.as_dictionary().unwrap()["iconState"]
        .as_array()
        .unwrap();
    assert_eq!(archive["buttonBar"], pages[0]);
    assert_eq!(archive["iconLists"].as_array().unwrap(), &pages[1..]);
    assert_eq!(
        archive["ignored"],
        Value::Array(vec![
            "example.archived".into(),
            "example.system".into(),
            "example.unplaced".into()
        ])
    );
    assert_eq!(archive.len(), 3);
}

#[test]
fn readback_distinguishes_an_appended_page_and_lost_widget_selection_from_other_edits() {
    let mut approved = multi_page();
    let mut appended = Vec::new();
    for i in 0..12 {
        let id = format!("example.returned{i}");
        let key = if i == 11 {
            "displayIdentifier"
        } else {
            "bundleIdentifier"
        };
        appended.push(Value::Dictionary(Dictionary::from_iter([(
            key,
            Value::from(id.as_str()),
        )])));
        approved.source.as_dictionary_mut().unwrap()["inventory"]
            .as_array_mut()
            .unwrap()
            .push(Dictionary::from_iter([("CFBundleIdentifier", Value::from(id))]).into());
    }
    let mut observed = approved.source.clone();
    page(&mut observed)[1]
        .as_dictionary_mut()
        .unwrap()
        .remove("userSelectedElementIdentifier");
    assert_eq!(
        source_difference(&approved.source, &observed),
        Some("widget selection")
    );
    observed.as_dictionary_mut().unwrap()["iconState"]
        .as_array_mut()
        .unwrap()
        .push(Value::Array(appended));
    let delta = extra_page(&approved.source, &observed).unwrap();
    assert_eq!(
        (delta.number, delta.icons, delta.widget_changes),
        (3, 12, 1)
    );
    let mut reordered = observed.clone();
    reordered.as_dictionary_mut().unwrap()["iconState"]
        .as_array_mut()
        .unwrap()[0]
        .as_array_mut()
        .unwrap()
        .swap(0, 1);
    assert!(extra_page(&approved.source, &reordered).is_none());
    let mut changed = observed.clone();
    page(&mut changed)[1].as_dictionary_mut().unwrap()["gridSize"] = "medium".into();
    assert!(extra_page(&approved.source, &changed).is_none());
    let mut duplicate = observed;
    duplicate.as_dictionary_mut().unwrap()["iconState"]
        .as_array_mut()
        .unwrap()[3]
        .as_array_mut()
        .unwrap()[0]
        .as_dictionary_mut()
        .unwrap()["bundleIdentifier"] = "example.calls".into();
    assert!(extra_page(&approved.source, &duplicate).is_none());
}

#[test]
fn off_page_membership_follows_the_approved_draft_and_reverses_for_restore() {
    let (mut fake, before, mut draft) = setup();
    let page = List::Page(0);
    let old = draft.layout()[&page][0];
    let add = draft.layout()[&List::Library][0];
    draft
        .move_item(
            old,
            Position {
                list: List::Library,
                index: 0,
            },
        )
        .unwrap();
    draft
        .move_item(
            add,
            Position {
                list: page,
                index: 0,
            },
        )
        .unwrap();
    let approved = review(&before, &draft);
    assert_eq!(
        approved.approved().archive().unwrap()["ignored"],
        Value::Array(vec!["example.notes".into()])
    );
    let root = tempdir().unwrap();
    let path = root.path().join("before.plist");
    let after = approved
        .apply(&mut fake, &draft, true, &path)
        .unwrap()
        .observed
        .unwrap();
    let target = after.restore(&path).unwrap();
    let restore = Review::prepare_restore(&after, &target, &path)
        .unwrap()
        .unwrap();
    assert_eq!(
        restore.approved().archive().unwrap()["ignored"],
        Value::Array(vec!["example.unplaced".into()])
    );
}

#[test]
fn multi_page_apply_changes_only_the_dock_and_restores_the_original_copy() {
    let (mut phone, _, _) = setup();
    let before = multi_page();
    phone.connected = Some(before.clone());
    let mut draft = Draft::new(Snapshot::parse(before.source.clone()).unwrap());
    let first = draft.layout()[&List::Dock][0];
    draft
        .move_item(
            first,
            Position {
                list: List::Dock,
                index: 1,
            },
        )
        .unwrap();
    let mut expected = before.source.clone();
    expected.as_dictionary_mut().unwrap()["iconState"]
        .as_array_mut()
        .unwrap()[0]
        .as_array_mut()
        .unwrap()
        .swap(0, 1);
    let dir = tempdir().unwrap();
    let result = review(&before, &draft)
        .apply_recorded(&mut phone, &draft, dir.path())
        .unwrap();
    assert_eq!(result.status, Status::Verified);
    let after = result.observed.unwrap();
    assert_eq!(after.source, expected);
    assert_eq!(phone.sends, 1);
    let path = dir.path().join("before.plist");
    assert_eq!(load(&path, &before.device).unwrap(), before.source);
    let restore = after.restore(&path).unwrap();
    let undo = Review::prepare_restore(&after, &restore, &path)
        .unwrap()
        .unwrap();
    let second = tempdir().unwrap();
    let result = undo
        .apply_recorded(&mut phone, &restore, second.path())
        .unwrap();
    assert_eq!(result.status, Status::Verified);
    assert_eq!(result.observed.unwrap(), before);
    assert_eq!(phone.sends, 2);
    assert_eq!(
        load(&second.path().join("before.plist"), &after.device).unwrap(),
        expected
    );
    let mut incompatible = after.clone();
    incompatible.source.as_dictionary_mut().unwrap()["inventory"]
        .as_array_mut()
        .unwrap()
        .pop();
    assert!(matches!(incompatible.restore(&path), Err("inventory")));
}

#[test]
fn multi_page_folder_rename_and_reorder_use_the_real_request_frame_in_memory() {
    let before = multi_page();
    let mut draft = before.draft().unwrap();
    let folder = draft.layout()[&List::Page(0)][0];
    draft.rename_folder(folder, "New name").unwrap();
    let child = List::Folder(folder, 0);
    draft
        .move_item(
            draft.layout()[&child][0],
            Position {
                list: child,
                index: 1,
            },
        )
        .unwrap();
    let mut expected = before.source.clone();
    let record = page(&mut expected)[0].as_dictionary_mut().unwrap();
    record["displayName"] = "New name".into();
    record["iconLists"].as_array_mut().unwrap()[0]
        .as_array_mut()
        .unwrap()
        .swap(0, 1);
    let mut receiver = Simulator::replay(before.clone());
    let dir = tempdir().unwrap();
    let result = review(&before, &draft)
        .apply_recorded(&mut receiver, &draft, dir.path())
        .unwrap();
    assert_eq!(result.status, Status::Verified);
    assert_eq!(result.observed.unwrap().source, expected);
}

#[test]
fn a_new_folder_and_a_name_only_edit_can_be_applied_and_recovered() {
    let before = setup().1;
    let mut draft = before.draft().unwrap();
    let apps = draft.layout()[&List::Page(0)][..2].to_vec();
    draft.create_folder(&apps, "Travel").unwrap();
    let mut phone = Simulator::replay(before.clone());
    let first = tempdir().unwrap();
    let grouped = review(&before, &draft)
        .apply_recorded(&mut phone, &draft, first.path())
        .unwrap()
        .observed
        .unwrap();
    let mut rename = grouped.draft().unwrap();
    rename
        .rename_folder(rename.layout()[&List::Page(0)][0], "Trips")
        .unwrap();
    assert!(rename.preview().is_empty());
    let second = tempdir().unwrap();
    let renamed = review(&grouped, &rename)
        .apply_recorded(&mut phone, &rename, second.path())
        .unwrap()
        .observed
        .unwrap();
    let original = first.path().join("before.plist");
    let target = renamed.restore(&original).unwrap();
    let change = Review::prepare_restore(&renamed, &target, &original)
        .unwrap()
        .unwrap();
    let third = tempdir().unwrap();
    assert_eq!(
        change
            .apply_recorded(&mut phone, &target, third.path())
            .unwrap()
            .observed,
        Some(before)
    );
}

#[test]
fn a_multi_page_copy_cannot_be_overwritten_or_substituted() {
    let (_, mut read, _) = setup();
    read.source = Value::from_reader_xml(&include_bytes!("fixtures/phone.plist")[..]).unwrap();
    let root = tempdir().unwrap();
    let path = root.path().join("reference.plist");
    read.save(&path).unwrap();
    assert_eq!(load(&path, &read.device).unwrap(), read.source);
    assert!(read.save(&path).is_err());
    let mut damaged = Value::from_file(&path).unwrap();
    damaged.as_dictionary_mut().unwrap()["source"] = fixture();
    damaged.to_file_binary(&path).unwrap();
    assert!(load(&path, &read.device).is_err());
}

#[test]
fn recorded_attempts_preserve_the_original_target_and_uncertain_readback() {
    let (mut phone, before, draft) = setup();
    let root = tempdir().unwrap();
    let dir = root.path();
    phone.response = Response::Timeout;
    let report = review(&before, &draft)
        .apply_recorded(&mut phone, &draft, dir)
        .unwrap();
    assert!(matches!(report.status, Status::Unknown(_)));
    let original = dir.join("before.plist");
    assert_eq!(load(&original, &before.device).unwrap(), before.source);
    for file in ["approved.plist", "observed.plist"] {
        assert_eq!(
            load(&dir.join(file), &before.device).unwrap(),
            draft.materialize()
        );
    }
    let after = report.observed.unwrap();
    let restore = after.restore(&original).unwrap();
    let change = Review::prepare_restore(&after, &restore, &original)
        .unwrap()
        .unwrap();
    let second = tempdir().unwrap();
    fs::copy(dir.join("approved.plist"), &original).unwrap();
    assert!(
        change
            .apply_recorded(&mut phone, &restore, second.path())
            .is_err()
    );
    assert_eq!(phone.sends, 1);
    assert!(!second.path().join("before.plist").exists());
}

#[test]
fn opaque_app_fields_and_the_current_grid_survive_review() {
    let (_, mut read, _) = setup();
    let first = page(&mut read.source)[0].as_dictionary_mut().unwrap();
    first.remove("opaque");
    first.insert("unknownFlag".into(), true.into());

    read.source.as_dictionary_mut().unwrap()["metrics"]
        .as_dictionary_mut()
        .unwrap()["homeScreenIconColumns"] = 5.into();
    let mut draft = read.draft().unwrap();
    swap(&mut draft).unwrap();
    let mut expected = read.source.clone();
    page(&mut expected).swap(0, 1);
    assert_eq!(review(&read, &draft).approved().source, expected);
}

fn rebuild(draft: &Draft) -> Draft {
    let value = draft.materialize();
    let mut bytes = Vec::new();
    value.to_writer_binary(&mut bytes).unwrap();
    let decoded = Value::from_reader(std::io::Cursor::new(bytes)).unwrap();
    assert_eq!(decoded, value);
    Draft::new(Snapshot::parse(decoded).unwrap())
}

// IDs are local to a snapshot. Compare records at each cell, including empty cells.
fn records(draft: &Draft, list: List) -> Vec<Option<&Value>> {
    draft.layout()[&list]
        .iter()
        .map(|&id| draft.snapshot().record(id))
        .collect()
}

fn check_round_trip(draft: &Draft, expected: &Value) {
    let fresh = rebuild(draft);
    assert_eq!(fresh.snapshot().source(), expected);
    assert_eq!(&fresh.materialize(), expected);
    assert!(draft.layout().keys().eq(fresh.layout().keys()));
    for &list in draft.layout().keys() {
        assert_eq!(draft.slots(list), fresh.slots(list));
        assert_eq!(records(draft, list), records(&fresh, list));
    }
    let library = records(&fresh, List::Library);
    assert_eq!(library.len(), 1);
    assert_eq!(
        library[0].unwrap().as_dictionary().unwrap()["bundleIdentifier"],
        Value::from("example.unplaced")
    );
}

#[test]
fn simulated_springboard_exchanges_only_the_approved_icons_and_restores_them() {
    let dir = tempdir().unwrap();
    let backup = dir.path().join("original.plist");
    let mut phone = Simulator::default();
    let before = phone.read().unwrap();
    let mut draft = before.draft().unwrap();
    swap(&mut draft).unwrap();
    let applied = review(&before, &draft)
        .apply(&mut phone, &draft, true, &backup)
        .unwrap();
    assert_eq!(applied.status, Status::Verified);
    let after = applied.observed.unwrap();
    assert_eq!(after.source, draft.materialize());
    let restore = after.restore(&backup).unwrap();
    let restored = Review::prepare_restore(&after, &restore, &backup)
        .unwrap()
        .unwrap()
        .apply(
            &mut phone,
            &restore,
            true,
            &dir.path().join("reverse.plist"),
        )
        .unwrap();
    assert_eq!(restored.status, Status::Verified);
    assert_eq!(restored.observed, Some(before));
}

#[test]
fn apply_and_reviewed_restore_keep_separate_durable_copies() {
    let copies = tempdir().unwrap();
    let first = copies.path().join("before-apply.plist");
    let second = copies.path().join("before-restore.plist");
    let (mut phone, before, draft) = setup();
    let mut expected = fixture();
    page(&mut expected).swap(0, 1);
    check_round_trip(&draft, &expected);
    let change = review(&before, &draft);
    assert_eq!(change.changes(), draft.preview());
    assert_eq!(change.changes().len(), 2);
    let report = change.apply(&mut phone, &draft, true, &first).unwrap();
    assert_eq!(report.status, Status::Verified);
    assert_eq!((phone.sends, phone.reads), (1, 3));
    let after = phone.read().unwrap();
    assert_eq!(after.source, expected);
    let restore = after.restore(&first).unwrap();
    check_round_trip(&restore, &before.source);
    assert_eq!(phone.sends, 1);
    let change = Review::prepare_restore(&after, &restore, &first)
        .unwrap()
        .unwrap();
    assert_eq!(change.approved().source, before.source);
    let report = change.apply(&mut phone, &restore, true, &second).unwrap();
    assert_eq!(report.status, Status::Verified);
    assert_eq!((phone.sends, phone.reads), (2, 6));
    assert_eq!(phone.read(), Some(before.clone()));
    assert_eq!(load(&first, &before.device).unwrap(), before.source);
    assert_eq!(load(&second, &before.device).unwrap(), expected);
    let unchanged = before.restore(&first).unwrap();
    assert!(Review::prepare(&before, &unchanged).unwrap().is_none());
}

#[test]
fn a_gap_can_encode_the_same_swap_but_cannot_reuse_a_different_review() {
    let (mut phone, before, draft) = setup();
    let list = List::Page(0);
    let mut gapped = before.draft().unwrap();
    gapped
        .move_item(gapped.layout()[&list][0], Position { list, index: 2 })
        .unwrap();
    assert_eq!(gapped.revision(), draft.revision());
    assert_eq!(gapped.materialize(), draft.materialize());
    let fresh = rebuild(&gapped);
    assert_ne!(records(&gapped, list), records(&fresh, list));
    assert_eq!(records(&draft, list), records(&fresh, list));
    assert_eq!(gapped.rehearse_swap(), Err("Page gaps"));
    assert_ne!(review(&before, &draft), review(&before, &gapped));

    let copies = tempdir().unwrap();
    let path = copies.path().join("unused.plist");
    let approved = review(&before, &draft);
    assert_eq!(
        approved
            .apply(&mut phone, &gapped, true, &path)
            .unwrap_err(),
        "Draft changed"
    );
    assert_eq!(phone.sends, 0);
    assert!(!path.exists());
}

// Keeps what was sent and, like the phone, answers with the icons in order only.
struct Recorder(Reading, Option<Dictionary>);

impl Device for Recorder {
    fn read(&mut self) -> Option<Reading> {
        Some(self.0.clone())
    }

    fn send(&mut self, archive: &Dictionary) -> Result<(), &'static str> {
        let mut state = vec![archive["buttonBar"].clone()];
        state.extend_from_slice(archive["iconLists"].as_array().unwrap());
        self.0.source.as_dictionary_mut().unwrap()["iconState"] = Value::Array(state);
        self.1 = Some(archive.clone());
        Ok(())
    }
}

#[test]
fn a_gap_between_apps_is_sent_as_fixed_cells_and_put_back_on_the_next_read() {
    let (_, before, swapped) = setup();
    let list = List::Page(0);
    let mut draft = before.draft().unwrap();
    let notes = draft.layout()[&list][1];
    draft.move_item(notes, Position { list, index: 3 }).unwrap();
    // The same icons in the same order. Only the cell of Notes differs.
    assert_eq!(draft.materialize(), before.source);
    let pins = BTreeMap::from([(0, Pins::from([("example.notes".to_owned(), 3)]))]);
    assert_eq!(draft.pins(), pins);
    assert!(draft.repins());

    let copies = tempdir().unwrap();
    let mut phone = Recorder(before.clone(), None);
    let report = review(&before, &draft)
        .apply(&mut phone, &draft, true, &copies.path().join("gap.plist"))
        .unwrap();
    assert!(report.status == Status::Verified);
    assert_eq!(report.pins, pins);
    let sent = phone.1.take().unwrap();
    let icons = before.archive().unwrap();
    assert_eq!(sent.len(), 5);
    for key in ["buttonBar", "iconLists", "ignored"] {
        assert_eq!(sent[key], icons[key]);
    }
    let names = sent["listUniqueIdentifiers"].as_array().unwrap();
    assert_eq!(names.len(), 1);
    let name = names[0].as_string().unwrap();
    assert_eq!(name.len(), 36);
    let pages = sent["listMetadata"].as_dictionary().unwrap();
    assert_eq!(pages.len(), 1);
    let fixed = Dictionary::from_iter([("example.notes", Value::Integer(3.into()))]);
    assert_eq!(
        pages[name],
        Value::Dictionary(Dictionary::from_iter([
            ("fixedLocations", Value::Dictionary(fixed)),
            ("fixedLocationsGridColumns", Value::Integer(4.into())),
            ("fixedLocationsGridRows", Value::Integer(6.into())),
        ]))
    );

    // The phone reports the order only. The fixed cells put the gap back, and then nothing is
    // left to send.
    let after = phone.read().unwrap();
    assert_eq!(after.source, before.source);
    let read = || Snapshot::parse(after.source.clone()).unwrap();
    let shown = Draft::new(read().pinned(&report.pins));
    assert_eq!(shown.layout(), draft.layout());
    assert!(!shown.repins());
    assert_eq!(Review::prepare(&after, &shown), Ok(None));
    // Without them the page is packed, as the phone's own answer reads.
    assert_eq!(
        Draft::new(read()).layout(),
        before.draft().unwrap().layout()
    );

    // Closing the gap sends the icons alone.
    let mut closed = Draft::new(read().pinned(&report.pins));
    closed
        .move_item(notes, Position { list, index: 1 })
        .unwrap();
    assert!(closed.pins().is_empty() && closed.repins());
    let report = review(&after, &closed)
        .apply(
            &mut phone,
            &closed,
            true,
            &copies.path().join("closed.plist"),
        )
        .unwrap();
    assert!(report.status == Status::Verified && report.pins.is_empty());
    assert_eq!(phone.1.take().unwrap(), icons);

    // So does a draft that never had a gap.
    let mut phone = Recorder(before.clone(), None);
    let report = review(&before, &swapped)
        .apply(
            &mut phone,
            &swapped,
            true,
            &copies.path().join("swap.plist"),
        )
        .unwrap();
    assert!(report.status == Status::Verified && report.pins.is_empty());
    assert_eq!(phone.1.unwrap().len(), 3);
}

#[test]
fn only_apps_after_a_gap_are_fixed_and_a_folder_or_widget_after_one_packs_the_page() {
    let read = multi_page();
    let list = List::Page(0);
    let cell = |draft: &Draft, id| {
        let index = draft.layout()[&list].iter().position(|&x| x == id).unwrap();
        let cell = draft.slots(list)[index];
        (cell.row * 4 + cell.column) as u64
    };
    // Page 1 holds a folder, a small widget and Maps, in that order, with no gap.
    let mut draft = read.draft().unwrap();
    let (folder, maps) = (draft.layout()[&list][0], draft.layout()[&list][2]);
    assert!(draft.pins().is_empty());

    // Maps after a gap is fixed. The folder and the widget before the gap are not.
    draft.move_item(maps, Position { list, index: 6 }).unwrap();
    let at = cell(&draft, maps);
    assert!(at > 3);
    let pins = BTreeMap::from([(0, Pins::from([("example.maps".to_owned(), at)]))]);
    assert_eq!(draft.pins(), pins);
    let again = Snapshot::parse(draft.materialize()).unwrap().pinned(&pins);
    let names = |layout: &homefolio::Layout, draft: &Draft| -> Vec<_> {
        let cells = draft.cells(list, &layout[&list]);
        layout[&list]
            .iter()
            .zip(cells)
            .filter(|(id, _)| !id.is_gap())
            .map(|(_, cell)| (cell.row, cell.column))
            .collect()
    };
    let shown = Draft::new(again);
    assert_eq!(names(shown.layout(), &shown), names(draft.layout(), &draft));

    // A folder after a gap has no identifier to fix, so the page gets no cells at all.
    draft
        .move_item(folder, Position { list, index: 12 })
        .unwrap();
    assert!(cell(&draft, folder) > at);
    assert!(draft.pins().is_empty());

    // Cells that no longer fit the page leave it packed.
    let packed = Snapshot::parse(read.source.clone()).unwrap();
    let before = packed.original().clone();
    let off = BTreeMap::from([(0, Pins::from([("example.maps".to_owned(), 99)]))]);
    assert_eq!(packed.pinned(&off).original(), &before);
}

#[test]
fn parking_an_off_page_app_is_invisible_to_the_serializer() {
    let (_, before, mut draft) = setup();
    let swap = draft.materialize();
    let app = draft.layout()[&List::Library][0];
    draft
        .move_item(
            app,
            Position {
                list: List::Shelf,
                index: 0,
            },
        )
        .unwrap();
    assert_eq!(draft.materialize(), swap);
    assert_eq!(draft.shelf(), &[app]);
    assert!(rebuild(&draft).shelf().is_empty());
    assert_eq!(Review::prepare(&before, &draft), Err("Nonempty shelf"));
}

#[test]
fn an_empty_page_has_no_moves_but_is_not_an_unchanged_draft() {
    let (_, before, _) = setup();
    let mut draft = before.draft().unwrap();
    draft.add_page(1).unwrap();
    assert!(draft.preview().is_empty());
    check_round_trip(&draft, &draft.materialize());
    assert_eq!(draft.rehearse_swap(), Err("Page count"));
    assert_eq!(
        review(&before, &draft).approved().source,
        draft.materialize()
    );
    let mut extra_page = rebuild(&draft);
    extra_page.delete_page(1).unwrap();
    assert_eq!(extra_page.rehearse_swap(), Err("Page count"));
}

#[test]
fn the_only_page_must_start_with_exactly_two_apps() {
    let mut source = fixture();
    for count in [1, 0] {
        page(&mut source).truncate(count);
        let draft = Draft::new(Snapshot::parse(source.clone()).unwrap());
        assert_eq!(draft.rehearse_swap(), Err("Expected two page apps"));
    }
    let mut source = fixture();
    page(&mut source)
        .push(Dictionary::from_iter([("bundleIdentifier", "example.unplaced")]).into());
    let mut draft = Draft::new(Snapshot::parse(source).unwrap());
    swap(&mut draft).unwrap();
    assert_eq!(draft.rehearse_swap(), Err("Expected two page apps"));
}

#[test]
fn moving_apps_into_or_out_of_the_library_is_not_a_swap() {
    let (_, _, mut draft) = setup();
    let list = List::Page(0);
    let app = draft.layout()[&list][1];
    draft
        .move_item(
            app,
            Position {
                list: List::Library,
                index: 0,
            },
        )
        .unwrap();
    assert_eq!(records(&rebuild(&draft), List::Library).len(), 2);
    assert_eq!(draft.rehearse_swap(), Err("Off-page apps changed"));
    draft.undo();
    let unplaced = draft.layout()[&List::Library][0];
    draft
        .move_item(unplaced, Position { list, index: 2 })
        .unwrap();
    assert!(rebuild(&draft).layout()[&List::Library].is_empty());
    assert_eq!(draft.rehearse_swap(), Err("Off-page apps changed"));
}

#[test]
fn folder_changes_are_outside_the_two_app_rehearsal() {
    let (_, before, _) = setup();
    let mut draft = before.draft().unwrap();
    let list = List::Page(0);
    let apps = draft.layout()[&list][..2].to_vec();
    draft.create_folder(&apps, "Work").unwrap();
    assert_eq!(draft.rehearse_swap(), Err("Folders"));
    let mut existing = rebuild(&draft);
    let folder = existing.layout()[&list][0];
    assert_eq!(existing.folder_name(folder), Some("Work"));
    assert_eq!(existing.rehearse_swap(), Err("Folders"));
    existing.rename_folder(folder, "Travel").unwrap();
    assert!(existing.preview().is_empty());
    let renamed = rebuild(&existing);
    assert_eq!(
        renamed.folder_name(renamed.layout()[&list][0]),
        Some("Travel")
    );
    assert_eq!(existing.rehearse_swap(), Err("Folders"));
    existing.undo();
    existing.dissolve_folder(folder).unwrap();
    check_round_trip(&existing, &before.source);
    assert_eq!(existing.rehearse_swap(), Err("Folders"));
}

#[test]
fn untouched_widget_stack_clip_and_unknown_record_round_trip_outside_the_rehearsal() {
    let sample = Value::from_reader_xml(&include_bytes!("fixtures/phone.plist")[..]).unwrap();
    let lists = sample.as_dictionary().unwrap()["iconState"]
        .as_array()
        .unwrap();
    let second = lists[2].as_array().unwrap();
    for (record, reason) in [
        (&lists[1].as_array().unwrap()[1], "Widget or stack"),
        (&second[0], "Widget or stack"),
        (&second[1], "Unsupported record"),
        (&second[2], "Unsupported record"),
    ] {
        let mut source = fixture();
        page(&mut source).push(record.clone());
        let mut draft = Draft::new(Snapshot::parse(source.clone()).unwrap());
        swap(&mut draft).unwrap();
        page(&mut source).swap(0, 1);
        check_round_trip(&draft, &source);
        assert_eq!(draft.rehearse_swap(), Err(reason));
        swap(&mut draft).unwrap();
        check_round_trip(&draft, draft.snapshot().source());
        assert_eq!(draft.rehearse_swap(), Err(reason));
    }
}

#[test]
fn undo_then_redo_invalidates_an_approved_swap() {
    let (mut phone, before, mut draft) = setup();
    let change = review(&before, &draft);
    assert!(draft.undo());
    assert!(draft.redo());
    assert_eq!(draft.materialize(), change.approved().source);
    let copies = tempdir().unwrap();
    let path = copies.path().join("unused.plist");
    assert_eq!(
        change.apply(&mut phone, &draft, true, &path).unwrap_err(),
        "Draft changed"
    );
    assert_eq!(phone.sends, 0);
    assert!(!path.exists());
}

#[test]
fn unconfirmed_unchanged_or_stale_reviews_never_send() {
    let copies = tempdir().unwrap();
    let path = copies.path().join("unused.plist");
    let (mut phone, before, mut draft) = setup();
    let cancelled = review(&before, &draft);
    assert_eq!(
        cancelled
            .apply(&mut phone, &draft, false, &path)
            .unwrap_err(),
        "Confirmation required"
    );
    let changed = review(&before, &draft);
    draft.undo();
    assert!(Review::prepare(&before, &draft).unwrap().is_none());
    assert_eq!(
        changed.apply(&mut phone, &draft, true, &path).unwrap_err(),
        "Draft changed"
    );
    let list = List::Dock;
    let dock = draft.layout()[&list][0];
    draft.move_item(dock, Position { list, index: 1 }).unwrap();
    assert_eq!(draft.rehearse_swap(), Err("Dock changed"));
    assert_eq!(
        review(&before, &draft).approved().source,
        draft.materialize()
    );
    assert_eq!(phone.sends, 0);
    assert!(!path.exists());
}

#[test]
fn a_swap_requires_independent_inspection_and_a_valid_grid() {
    let (_, mut read, draft) = setup();
    read.inspected = false;
    assert!(read.draft().is_err());
    assert_eq!(Review::prepare(&read, &draft), Err("Unverified layout"));
    read.inspected = true;
    read.source = Value::from_reader_xml(&include_bytes!("fixtures/phone.plist")[..]).unwrap();
    assert!(read.draft().is_ok());
    read.source = fixture();
    read.source.as_dictionary_mut().unwrap()["metrics"]
        .as_dictionary_mut()
        .unwrap()["homeScreenIconDockMaxCount"] = 1.into();
    assert!(matches!(read.draft(), Err("Invalid snapshot")));
}

#[test]
fn ambiguous_placements_and_inventory_do_not_qualify_for_the_two_app_rehearsal() {
    fn inventory(source: &mut Value) -> &mut Vec<Value> {
        source.as_dictionary_mut().unwrap()["inventory"]
            .as_array_mut()
            .unwrap()
    }
    fn rejected(source: Value, reason: &str) {
        let mut draft = Draft::new(Snapshot::parse(source).unwrap());
        swap(&mut draft).unwrap();
        assert_eq!(draft.rehearse_swap(), Err(reason));
    }
    let mut source = fixture();
    let icons = page(&mut source);
    icons[1] = icons[0].clone();
    rejected(source, "Ambiguous app");
    let mut source = fixture();
    page(&mut source)[0]
        .as_dictionary_mut()
        .unwrap()
        .insert("displayIdentifier".into(), "example.notes".into());
    rejected(source, "Ambiguous app");
    let mut source = fixture();
    page(&mut source)[0].as_dictionary_mut().unwrap().insert(
        "metadata".into(),
        Dictionary::from_iter([("bundleIdentifier", "example.unplaced")]).into(),
    );
    rejected(source, "Unaccounted inventory");
    let mut source = fixture();
    inventory(&mut source).remove(2);
    rejected(source, "Ambiguous app");
    let mut source = fixture();
    let apps = inventory(&mut source);
    apps.push(apps[2].clone());
    rejected(source, "Ambiguous inventory");
    for (field, flag) in [
        ("IsPlaceholder", true.into()),
        ("IsDemotedApp", true.into()),
        ("IsPlaceholder", "false".into()),
        ("SBAppTags", "hidden".into()),
        ("SBAppTags", Value::Array(vec!["hidden".into()])),
    ] {
        let mut source = fixture();
        inventory(&mut source)[2]
            .as_dictionary_mut()
            .unwrap()
            .insert(field.into(), flag);
        rejected(source, "Ambiguous inventory");
    }
    let mut source = fixture();
    let app = page(&mut source)[0].as_dictionary_mut().unwrap();
    let id = app.remove("bundleIdentifier").unwrap();
    app.insert("displayIdentifier".into(), id);
    let draft = Draft::new(Snapshot::parse(source).unwrap());
    assert_eq!(draft.rehearse_swap(), Err("Unsupported record"));
}

fn changed(read: &Reading) -> Vec<(&'static str, Reading)> {
    let mut device = read.clone();
    device.device = "other fake".into();
    let mut visibility = read.clone();
    visibility.inspected = false;
    let mut layout = read.clone();
    page(&mut layout.source).swap(0, 1);
    let mut inventory = read.clone();
    inventory.source.as_dictionary_mut().unwrap()["inventory"]
        .as_array_mut()
        .unwrap()
        .pop();
    let mut metrics = read.clone();
    metrics.source.as_dictionary_mut().unwrap()["metrics"]
        .as_dictionary_mut()
        .unwrap()["homeScreenIconRows"] = 5.into();
    let mut metadata = read.clone();
    metadata
        .source
        .as_dictionary_mut()
        .unwrap()
        .insert("unknown".into(), true.into());
    vec![
        ("Device", device),
        ("Visibility", visibility),
        ("iconState", layout),
        ("inventory", inventory),
        ("metrics", metrics),
        ("Metadata", metadata),
    ]
}

#[test]
fn fresh_read_blocks_device_layout_inventory_grid_and_visibility_changes() {
    let copies = tempdir().unwrap();
    let path = copies.path().join("unused.plist");
    let (mut phone, before, draft) = setup();
    for (field, stale) in changed(&before) {
        let change = review(&before, &draft);
        phone.connected = Some(stale);
        assert_eq!(
            change.apply(&mut phone, &draft, true, &path).unwrap_err(),
            field
        );
    }
    phone.connected = None;
    assert_eq!(
        review(&before, &draft)
            .apply(&mut phone, &draft, true, &path)
            .unwrap_err(),
        "Disconnected"
    );
    assert_eq!(phone.sends, 0);
    assert!(!path.exists());
}

#[test]
fn failed_backup_or_invalid_restore_cannot_send_or_overwrite_a_prior_copy() {
    let copies = tempdir().unwrap();
    let path = copies.path().join("recovery.plist");
    let (mut phone, before, draft) = setup();
    let missing = copies.path().join("missing/draft.plist");
    assert!(
        review(&before, &draft)
            .apply(&mut phone, &draft, true, &missing)
            .is_err()
    );
    assert_eq!(phone.sends, 0);
    review(&before, &draft)
        .apply(&mut phone, &draft, true, &path)
        .unwrap();
    let after = phone.read().unwrap();
    let restore = after.restore(&path).unwrap();
    assert_eq!(
        Review::prepare_restore(&after, &restore, &path)
            .unwrap()
            .unwrap()
            .apply(&mut phone, &restore, true, &path)
            .unwrap_err(),
        "Cannot create recovery copy"
    );
    assert_eq!(before.source, load(&path, &before.device).unwrap());
    let mut other = after.clone();
    other.device = "other fake".into();
    assert!(matches!(other.restore(&path), Err("Wrong recovery device")));
    let mut damaged = Value::from_file(&path).unwrap();
    page(&mut damaged.as_dictionary_mut().unwrap()["source"]).pop();
    damaged.to_file_binary(&path).unwrap();
    assert!(matches!(
        after.restore(&path),
        Err("Invalid recovery layout")
    ));
    fs::write(&path, b"incomplete").unwrap();
    assert!(matches!(
        after.restore(&path),
        Err("Unreadable recovery copy")
    ));
    assert_eq!(phone.sends, 1);
    assert_eq!(phone.read(), Some(after));
}

#[test]
fn timeout_and_disconnect_are_unknown_even_when_the_change_landed() {
    let copies = tempdir().unwrap();
    for (reason, response) in [
        ("Timeout", Response::Timeout),
        ("Disconnected", Response::Disconnect),
    ] {
        let path = copies.path().join(reason);
        let (mut phone, before, draft) = setup();
        phone.response = response;
        let report = review(&before, &draft)
            .apply(&mut phone, &draft, true, &path)
            .unwrap();
        assert_eq!(report.status, Status::Unknown(reason));
        assert_eq!(report.approved.source, draft.materialize());
        assert_eq!((phone.sends, phone.reads), (1, 3));
        assert_eq!(load(&path, &before.device).unwrap(), before.source);
        if reason == "Timeout" {
            assert_eq!(report.observed, Some(report.approved));
        } else {
            assert_eq!(report.observed, None);
        }
    }
}

#[test]
fn unexpected_readback_retains_both_versions_without_retry_or_rollback() {
    let copies = tempdir().unwrap();
    let (_, before, draft) = setup();
    let expected = review(&before, &draft).approved().clone();
    for (field, observed) in changed(&expected) {
        let (mut phone, before, draft) = setup();
        phone.response = Response::Unexpected(observed.clone());
        let report = review(&before, &draft)
            .apply(&mut phone, &draft, true, &copies.path().join(field))
            .unwrap();
        assert_eq!(report.status, Status::Different(field));
        assert_eq!(report.approved, expected);
        assert_eq!(report.observed, Some(observed));
        assert_eq!((phone.sends, phone.reads), (1, 3));
    }
}
