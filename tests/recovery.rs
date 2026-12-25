//! S05 rehearsal. Only the in-memory fake below can receive a change.
use homefolio::{Change, Draft, List, Position, Snapshot};
use plist::{Dictionary, Value};
use std::{
    fs::{self, File},
    path::Path,
};
use tempfile::{NamedTempFile, tempdir};

type Check<T> = Result<T, &'static str>;

fn fixture() -> Value {
    Value::from_reader_xml(&include_bytes!("fixtures/recovery.plist")[..]).unwrap()
}

fn page(source: &mut Value) -> &mut Vec<Value> {
    source.as_dictionary_mut().unwrap()["iconState"]
        .as_array_mut()
        .unwrap()[1]
        .as_array_mut()
        .unwrap()
}

// Only two inspected states, including the complete dock, metadata and off-page inventory.
fn supported(source: &Value) -> bool {
    let mut known = fixture();
    if source == &known {
        return true;
    }
    page(&mut known).swap(0, 1);
    source == &known
}

#[derive(Clone, Debug, PartialEq)]
struct Reading {
    device: &'static str,
    source: Value,
    // The ordered lists alone cannot prove visibility or the absence of gaps.
    inspected: bool,
}

impl Reading {
    fn difference(&self, actual: &Self) -> Option<&'static str> {
        if actual == self {
            return None;
        }
        if actual.device != self.device {
            return Some("Device");
        }
        if actual.inspected != self.inspected {
            return Some("Visibility");
        }
        let expected = self.source.as_dictionary().unwrap();
        let observed = actual.source.as_dictionary();
        for key in ["iconState", "metrics", "inventory"] {
            if observed.and_then(|root| root.get(key)) != expected.get(key) {
                return Some(key);
            }
        }
        Some("Metadata")
    }

    fn draft(&self) -> Check<Draft> {
        let snapshot = Snapshot::parse(self.source.clone()).map_err(|_| "Invalid snapshot")?;
        if !self.inspected || !supported(&self.source) {
            return Err("Unverified layout");
        }
        Ok(Draft::new(snapshot))
    }

    fn restore(&self, path: &Path) -> Check<Draft> {
        let target = load(path, self.device)?;
        let mut draft = self.draft()?;
        if self.source != target {
            swap(&mut draft)?;
        }
        if draft.materialize() != target {
            return Err("Incompatible recovery copy");
        }
        Ok(draft)
    }

    fn save(&self, path: &Path) -> Check<()> {
        let copy = Value::Dictionary(Dictionary::from_iter([
            ("device", Value::from(self.device)),
            ("source", self.source.clone()),
        ]));
        let parent = path.parent().ok_or("Missing recovery directory")?;
        let file = NamedTempFile::new_in(parent).map_err(|_| "Cannot create recovery copy")?;
        copy.to_writer_binary(file.as_file())
            .map_err(|_| "Cannot write recovery copy")?;
        file.as_file()
            .sync_all()
            .map_err(|_| "Cannot sync recovery copy")?;
        file.persist_noclobber(path)
            .map_err(|_| "Cannot create recovery copy")?;
        File::open(parent)
            .and_then(|dir| dir.sync_all())
            .map_err(|_| "Cannot sync recovery directory")
    }
}

fn load(path: &Path, device: &str) -> Check<Value> {
    let mut copy = Value::from_file(path)
        .ok()
        .and_then(Value::into_dictionary)
        .ok_or("Unreadable recovery copy")?;
    if copy.get("device").and_then(Value::as_string) != Some(device) {
        return Err("Wrong recovery device");
    }
    let source = copy
        .remove("source")
        .filter(supported)
        .ok_or("Invalid recovery layout")?;
    Snapshot::parse(source.clone()).map_err(|_| "Invalid recovery snapshot")?;
    Ok(source)
}

fn swap(draft: &mut Draft) -> Check<()> {
    let list = List::Page(0);
    draft
        .move_item(draft.layout()[&list][0], Position { list, index: 1 })
        .map_err(|_| "Invalid move")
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

impl FakePhone {
    fn read(&mut self) -> Option<Reading> {
        self.reads += 1;
        self.connected.clone()
    }

    fn send(&mut self, icons: &Value) -> Check<()> {
        self.sends += 1;
        let source = &mut self.connected.as_mut().unwrap().source;
        source.as_dictionary_mut().unwrap()["iconState"] = icons.clone();
        match &self.response {
            Response::Accept => {}
            Response::Timeout => return Err("Timeout"),
            Response::Disconnect => self.connected = None,
            Response::Unexpected(actual) => self.connected = Some(actual.clone()),
        }
        Ok(())
    }
}

struct Review {
    before: Reading,
    approved: Reading,
    changes: Vec<Change>,
}

#[derive(Debug, PartialEq)]
enum Status {
    Verified,
    Different(&'static str),
    Unknown(&'static str),
}

#[derive(Debug)]
struct Report {
    status: Status,
    approved: Reading,
    observed: Option<Reading>,
}

impl Review {
    fn prepare(read: &Reading, draft: &Draft) -> Check<Option<Self>> {
        if read.source != *draft.snapshot().source() {
            return Err("Different draft source");
        }
        draft
            .snapshot()
            .validate(draft.layout())
            .map_err(|_| "Invalid placements")?;
        let changes = draft.preview();
        if changes.is_empty() {
            return Ok(None);
        }
        let approved = Reading {
            source: draft.materialize(),
            ..read.clone()
        };
        if !read.inspected || !supported(&read.source) || !supported(&approved.source) {
            return Err("Unverified layout");
        }
        Ok(Some(Self {
            before: read.clone(),
            approved,
            changes,
        }))
    }

    // Consume this review on every attempt. Restore follows exactly the same path.
    fn apply(
        self,
        phone: &mut FakePhone,
        draft: &Draft,
        confirmed: bool,
        path: &Path,
    ) -> Check<Report> {
        if !confirmed {
            return Err("Confirmation required");
        }
        if draft.snapshot().source() != &self.before.source
            || draft.materialize() != self.approved.source
        {
            return Err("Draft changed");
        }
        let fresh = phone.read().ok_or("Disconnected")?;
        if let Some(field) = self.before.difference(&fresh) {
            return Err(field);
        }
        fresh.save(path)?;
        // Prove the reopened copy can undo this exact change before sending.
        if self.approved.restore(path)?.materialize() != fresh.source {
            return Err("Recovery copy differs");
        }
        let sent = phone.send(&self.approved.source.as_dictionary().unwrap()["iconState"]);
        let observed = phone.read();
        let status = match (sent, &observed) {
            (Err(error), _) => Status::Unknown(error),
            (_, None) => Status::Unknown("Disconnected"),
            (_, Some(actual)) => self
                .approved
                .difference(actual)
                .map_or(Status::Verified, Status::Different),
        };
        Ok(Report {
            status,
            approved: self.approved,
            observed,
        })
    }
}

fn setup() -> (FakePhone, Reading, Draft) {
    let mut phone = FakePhone {
        connected: Some(Reading {
            device: "fake",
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
fn apply_and_reviewed_restore_keep_separate_durable_copies() {
    let copies = tempdir().unwrap();
    let first = copies.path().join("before-apply.plist");
    let second = copies.path().join("before-restore.plist");
    let (mut phone, before, draft) = setup();
    let mut expected = fixture();
    page(&mut expected).swap(0, 1);
    let change = review(&before, &draft);
    assert_eq!(change.changes, draft.preview());
    assert_eq!(change.changes.len(), 2);
    let report = change.apply(&mut phone, &draft, true, &first).unwrap();
    assert_eq!(report.status, Status::Verified);
    assert_eq!((phone.sends, phone.reads), (1, 3));
    let after = phone.read().unwrap();
    assert_eq!(after.source, expected);
    let restore = after.restore(&first).unwrap();
    assert_eq!(restore.materialize(), before.source);
    assert_eq!(phone.sends, 1);
    let change = review(&after, &restore);
    assert_eq!(change.changes.len(), 2);
    let report = change.apply(&mut phone, &restore, true, &second).unwrap();
    assert_eq!(report.status, Status::Verified);
    assert_eq!((phone.sends, phone.reads), (2, 6));
    assert_eq!(phone.read(), Some(before.clone()));
    assert_eq!(load(&first, before.device).unwrap(), before.source);
    assert_eq!(load(&second, before.device).unwrap(), expected);
    let unchanged = before.restore(&first).unwrap();
    assert!(Review::prepare(&before, &unchanged).unwrap().is_none());
}

#[test]
fn no_confirmation_no_change_changed_review_or_edited_dock_never_send() {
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
    assert!(matches!(
        Review::prepare(&before, &draft),
        Err("Unverified layout")
    ));
    assert_eq!(phone.sends, 0);
    assert!(!path.exists());
}

#[test]
fn unsupported_or_ambiguous_layouts_are_read_only() {
    let (_, mut read, _) = setup();
    read.inspected = false;
    assert!(read.draft().is_err());
    read.inspected = true;
    read.source = Value::from_reader_xml(&include_bytes!("fixtures/phone.plist")[..]).unwrap();
    assert!(read.draft().is_err());
    read.source = fixture();
    let icons = page(&mut read.source);
    icons[1] = icons[0].clone();
    assert!(read.draft().is_err());
    read.source = fixture();
    read.source.as_dictionary_mut().unwrap()["inventory"]
        .as_array_mut()
        .unwrap()[2]
        .as_dictionary_mut()
        .unwrap()
        .insert("IsPlaceholder".into(), true.into());
    assert!(read.draft().is_err());
    read.source = fixture();
    read.source.as_dictionary_mut().unwrap()["metrics"]
        .as_dictionary_mut()
        .unwrap()["homeScreenIconDockMaxCount"] = 1.into();
    assert!(matches!(read.draft(), Err("Invalid snapshot")));
}

fn changed(read: &Reading) -> Vec<(&'static str, Reading)> {
    let mut device = read.clone();
    device.device = "other fake";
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
        review(&after, &restore)
            .apply(&mut phone, &restore, true, &path)
            .unwrap_err(),
        "Cannot create recovery copy"
    );
    assert_eq!(before.source, load(&path, before.device).unwrap());
    let mut other = after.clone();
    other.device = "other fake";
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
        assert_eq!(load(&path, before.device).unwrap(), before.source);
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
    let expected = review(&before, &draft).approved;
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
