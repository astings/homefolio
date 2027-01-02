//! Single-use review and durable recovery. A readable backup never authorizes a send.
use crate::{Change, Draft, Layout, List, Pins, Position, Snapshot};
use plist::{Dictionary, Value};
use ring::rand::SecureRandom;
use std::{
    collections::{BTreeMap, BTreeSet},
    fs::File,
    path::{Path, PathBuf},
};
use tempfile::NamedTempFile;

type Check<T> = Result<T, &'static str>;

pub fn fixture() -> Value {
    Value::from_reader_xml(&include_bytes!("../tests/fixtures/recovery.plist")[..]).unwrap()
}

// Only iconState is sent. The grid, inventory and other metadata must still match.
fn compatible(source: &Value, target: &Value) -> Check<()> {
    let mut expected = source.clone();
    let icons = target
        .as_dictionary()
        .and_then(|d| d.get("iconState"))
        .ok_or("Invalid snapshot")?;
    expected
        .as_dictionary_mut()
        .ok_or("Invalid snapshot")?
        .insert("iconState".into(), icons.clone());
    if let Some(field) = source_difference(&expected, target) {
        return Err(field);
    }
    Ok(())
}

fn reconstruct(source: &Value) -> Check<Draft> {
    let snapshot = Snapshot::parse(source.clone()).map_err(|_| "Invalid snapshot")?;
    let draft = Draft::new(snapshot);
    if draft.materialize() != *source {
        return Err("Cannot reconstruct layout");
    }
    Ok(draft)
}

#[derive(Clone, Debug, PartialEq)]
pub struct Reading {
    pub device: String,
    pub source: Value,
    // The ordered lists alone cannot prove visibility or the absence of gaps.
    pub inspected: bool,
}

fn off_page(snapshot: &Snapshot) -> Check<BTreeSet<&str>> {
    let root = snapshot
        .source()
        .as_dictionary()
        .ok_or("Invalid snapshot")?;
    let mut ignored = BTreeSet::new();
    for app in root["inventory"].as_array().ok_or("Invalid inventory")? {
        let id = app
            .as_dictionary()
            .and_then(|d| d.get("CFBundleIdentifier"))
            .and_then(Value::as_string)
            .filter(|s| !s.is_empty())
            .ok_or("Missing inventory identifier")?;
        ignored.insert(id);
    }
    for (_, id) in snapshot.placed_apps() {
        ignored.remove(id);
    }
    Ok(ignored)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ExtraPage {
    pub number: usize,
    pub icons: usize,
    pub widget_changes: usize,
}

// iOS can omit the selected widget element on export. Reject any other change.
fn missing_selections(expected: &[Value], actual: &[Value]) -> Option<usize> {
    if expected.len() != actual.len() {
        return None;
    }
    let mut widget_changes = 0;
    for (a, b) in expected.iter().zip(actual) {
        if a == b {
            continue;
        }
        let (a, b) = (a.as_array()?, b.as_array()?);
        if a.len() != b.len() {
            return None;
        }
        for (want, got) in a.iter().zip(b) {
            if want == got {
                continue;
            }
            let mut widget = want.as_dictionary()?.clone();
            if !widget.contains_key("gridSize") {
                return None;
            }
            widget.remove("userSelectedElementIdentifier")?;
            if &widget != got.as_dictionary()? {
                return None;
            }
            widget_changes += 1;
        }
    }
    Some(widget_changes)
}

/// Recognize a single appended page of previously unplaced apps.
pub fn extra_page(approved: &Value, observed: &Value) -> Option<ExtraPage> {
    let expected = approved.as_dictionary()?.get("iconState")?.as_array()?;
    let actual = observed.as_dictionary()?.get("iconState")?.as_array()?;
    let widget_changes = missing_selections(expected, actual.split_last()?.1)?;
    compatible(approved, observed).ok()?;
    let previous = Snapshot::parse(approved.clone()).ok()?;
    let mut available = off_page(&previous).ok()?;
    let current = Snapshot::parse(observed.clone()).ok()?;
    let number = expected.len();
    let mut icons = 0;
    for &id in current
        .original()
        .get(&List::Page(number - 1))?
        .iter()
        .filter(|id| !id.is_gap())
    {
        if !available.remove(current.app_identifier(id)?) {
            return None;
        }
        icons += 1;
    }
    (icons > 0).then_some(ExtraPage {
        number,
        icons,
        widget_changes,
    })
}

impl Reading {
    /// The USB list omits the App Library. An archive explicitly accounts for unplaced apps.
    pub fn archive(&self) -> Check<Dictionary> {
        let snapshot = Snapshot::parse(self.source.clone()).map_err(|_| "Invalid snapshot")?;
        let ignored = off_page(&snapshot)?;
        let root = self.source.as_dictionary().ok_or("Invalid snapshot")?;
        let (dock, pages) = root["iconState"]
            .as_array()
            .and_then(|v| v.split_first())
            .ok_or("Invalid icon state")?;
        Ok(Dictionary::from_iter([
            ("buttonBar", dock.clone()),
            ("iconLists", Value::Array(pages.to_vec())),
            (
                "ignored",
                Value::Array(ignored.into_iter().map(Value::from).collect()),
            ),
        ]))
    }

    pub fn difference(&self, actual: &Self) -> Option<&'static str> {
        if actual == self {
            return None;
        }
        if actual.device != self.device {
            return Some("Device");
        }
        if actual.inspected != self.inspected {
            return Some("Visibility");
        }
        source_difference(&self.source, &actual.source)
    }

    pub fn draft(&self) -> Check<Draft> {
        if !self.inspected || self.device.is_empty() {
            return Err("Unverified layout");
        }
        reconstruct(&self.source)
    }

    /// Restore the exact saved icon records. Placement IDs belong to one snapshot only.
    pub fn restore(&self, path: &Path) -> Check<Draft> {
        let target = load(path, &self.device)?;
        compatible(&self.source, &target)?;
        reconstruct(&target)
    }

    pub fn save(&self, path: &Path) -> Check<()> {
        let copy = Value::Dictionary(Dictionary::from_iter([
            ("device", Value::from(self.device.as_str())),
            ("source", self.source.clone()),
            ("checksum", checksum(&self.device, &self.source)?),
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
            .map_err(|_| "Cannot sync recovery directory")?;
        if load(path, &self.device)? != self.source {
            return Err("Recovery copy differs");
        }
        Ok(())
    }
}

// Detect disk corruption, including changes that still parse as a valid layout.
fn checksum(device: &str, source: &Value) -> Check<Value> {
    let mut bytes = device.as_bytes().to_vec();
    source
        .to_writer_binary(&mut bytes)
        .map_err(|_| "Cannot encode recovery copy")?;
    Ok(Value::Data(
        ring::digest::digest(&ring::digest::SHA256, &bytes)
            .as_ref()
            .to_vec(),
    ))
}

pub fn source_difference(expected: &Value, actual: &Value) -> Option<&'static str> {
    if expected == actual {
        return None;
    }
    let expected = expected.as_dictionary();
    let observed = actual.as_dictionary();
    for key in ["metrics", "inventory", "iconState"] {
        let a = expected.and_then(|root| root.get(key));
        let b = observed.and_then(|root| root.get(key));
        if a != b {
            if key == "iconState"
                && let (Some(a), Some(b)) =
                    (a.and_then(Value::as_array), b.and_then(Value::as_array))
                && missing_selections(a, b).is_some()
            {
                return Some("widget selection");
            }
            return Some(key);
        }
    }
    Some("Metadata")
}

pub fn load(path: &Path, device: &str) -> Check<Value> {
    let mut copy = Value::from_file(path)
        .ok()
        .and_then(Value::into_dictionary)
        .ok_or("Unreadable recovery copy")?;
    if copy.get("device").and_then(Value::as_string) != Some(device) {
        return Err("Wrong recovery device");
    }
    let source = copy.remove("source").ok_or("Invalid recovery layout")?;
    if copy.get("checksum") != Some(&checksum(device, &source)?) {
        return Err("Invalid recovery layout");
    }
    reconstruct(&source)?;
    Ok(source)
}

pub fn swap(draft: &mut Draft) -> Check<()> {
    let list = List::Page(0);
    draft
        .move_item(draft.layout()[&list][0], Position { list, index: 1 })
        .map_err(|_| "Invalid move")
}

#[derive(Debug, PartialEq)]
pub struct Review {
    before: Reading,
    approved: Reading,
    revision: u64,
    changes: Vec<Change>,
    layout: Layout,
    restore_from: Option<PathBuf>,
}

#[derive(Debug, PartialEq)]
pub enum Status {
    Verified,
    Different(&'static str),
    Unknown(&'static str),
}

#[derive(Debug)]
pub struct Report {
    pub status: Status,
    pub approved: Reading,
    pub observed: Option<Reading>,
    pub recording_error: Option<&'static str>,
    /// The cells sent as fixed. The phone never reports them, so no read-back confirms them.
    pub pins: BTreeMap<usize, Pins>,
    /// The write changed no icon, only fixed cells. A later read cannot tell whether it landed.
    pub unseen: bool,
}

impl Review {
    pub fn changes(&self) -> &[Change] {
        &self.changes
    }

    pub fn approved(&self) -> &Reading {
        &self.approved
    }

    pub fn prepare(read: &Reading, draft: &Draft) -> Check<Option<Self>> {
        Self::build(read, draft, None)
    }

    pub fn prepare_restore(read: &Reading, draft: &Draft, path: &Path) -> Check<Option<Self>> {
        Self::build(read, draft, Some(path))
    }

    fn build(read: &Reading, draft: &Draft, restore_from: Option<&Path>) -> Check<Option<Self>> {
        if !draft.shelf().is_empty() {
            return Err("Nonempty shelf");
        }
        draft
            .snapshot()
            .validate(draft.layout())
            .map_err(|_| "Invalid placements")?;
        read.draft()?;
        let source = draft.materialize();
        if let Some(path) = restore_from {
            if source != *draft.snapshot().source() || load(path, &read.device)? != source {
                return Err("The selected recovery copy changed. Review it again.");
            }
        } else if read.source != *draft.snapshot().source() {
            return Err("Different draft source");
        }
        // The same icons in the same order are still a change when other cells are fixed.
        if source == read.source && !draft.repins() {
            return Ok(None);
        }
        compatible(&read.source, &source)?;
        reconstruct(&source)?;
        Ok(Some(Self {
            before: read.clone(),
            approved: Reading {
                source,
                ..read.clone()
            },
            revision: draft.revision(),
            changes: draft.preview(),
            layout: draft.layout().clone(),
            restore_from: restore_from.map(Path::to_owned),
        }))
    }

    /// One fresh directory per confirmed attempt. Errors after sending stay in the report.
    pub fn apply_recorded(
        self,
        phone: &mut impl Device,
        draft: &Draft,
        dir: &Path,
    ) -> Check<Report> {
        self.approved.save(&dir.join("approved.plist"))?;
        let mut report = self.apply(phone, draft, true, &dir.join("before.plist"))?;
        if let Some(actual) = &report.observed {
            report.recording_error = actual.save(&dir.join("observed.plist")).err();
        }
        Ok(report)
    }

    // Consume this review on every attempt. Restore follows exactly the same path.
    pub fn apply(
        self,
        phone: &mut impl Device,
        draft: &Draft,
        confirmed: bool,
        path: &Path,
    ) -> Check<Report> {
        if !confirmed {
            return Err("Confirmation required");
        }
        let current = Self::build(&self.before, draft, self.restore_from.as_deref())?;
        if current.as_ref() != Some(&self) {
            return Err("Draft changed");
        }
        let fresh = phone.read().ok_or("Disconnected")?;
        if let Some(field) = self.before.difference(&fresh) {
            return Err(field);
        }
        let pins = draft.pins();
        let unseen = self.approved.source == self.before.source;
        let mut archive = self.approved.archive()?;
        fix(&mut archive, draft.snapshot().grid(List::Page(0)), &pins)?;
        fresh.save(path)?;
        // Prove the reopened copy can undo this exact change before sending.
        if self.approved.restore(path)?.materialize() != fresh.source {
            return Err("Recovery copy differs");
        }
        let sent = phone.send(&archive);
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
            recording_error: None,
            pins,
            unseen,
        })
    }
}

// A random version 4 identifier in the form iOS gives its pages.
fn page_name() -> Check<String> {
    let mut bytes = [0u8; 16];
    ring::rand::SystemRandom::new()
        .fill(&mut bytes)
        .map_err(|_| "Cannot name the pages")?;
    bytes[6] = bytes[6] & 0x0f | 0x40;
    bytes[8] = bytes[8] & 0x3f | 0x80;
    let hex: String = bytes.iter().map(|byte| format!("{byte:02X}")).collect();
    Ok([
        &hex[..8],
        &hex[8..12],
        &hex[12..16],
        &hex[16..20],
        &hex[20..],
    ]
    .join("-"))
}

/// Name every page and list the cells fixed on it. iOS keeps a page's gaps only when told
/// which icons stay in which cell, and packs the page otherwise. An archive without fixed
/// cells is sent as it always was.
fn fix(
    archive: &mut Dictionary,
    (columns, rows): (usize, usize),
    pins: &BTreeMap<usize, Pins>,
) -> Check<()> {
    if pins.is_empty() {
        return Ok(());
    }
    let pages = archive
        .get("iconLists")
        .and_then(Value::as_array)
        .map_or(0, Vec::len);
    let names = (0..pages).map(|_| page_name()).collect::<Check<Vec<_>>>()?;
    let mut metadata = Dictionary::new();
    for (&page, fixed) in pins {
        let name = names.get(page).ok_or("Invalid placements")?;
        let cells = fixed
            .iter()
            .map(|(app, &cell)| (app.clone(), Value::Integer(cell.into())))
            .collect();
        metadata.insert(
            name.clone(),
            Value::Dictionary(Dictionary::from_iter([
                ("fixedLocations", Value::Dictionary(cells)),
                (
                    "fixedLocationsGridColumns",
                    Value::Integer((columns as u64).into()),
                ),
                (
                    "fixedLocationsGridRows",
                    Value::Integer((rows as u64).into()),
                ),
            ])),
        );
    }
    archive.insert(
        "listUniqueIdentifiers".into(),
        Value::Array(names.into_iter().map(Value::from).collect()),
    );
    archive.insert("listMetadata".into(), Value::Dictionary(metadata));
    Ok(())
}

/// The real transport stays private to the USB module.
pub trait Device {
    fn read(&mut self) -> Option<Reading>;
    fn send(&mut self, archive: &Dictionary) -> Check<()>;
}

pub struct Simulator(Reading);

impl Simulator {
    /// Replay a snapshot without holding a USB key, service or connection.
    pub fn replay(read: Reading) -> Self {
        Self(read)
    }
}

impl Default for Simulator {
    fn default() -> Self {
        Self(Reading {
            device: "simulation".into(),
            source: fixture(),
            inspected: true,
        })
    }
}

impl Device for Simulator {
    fn read(&mut self) -> Option<Reading> {
        Some(self.0.clone())
    }

    fn send(&mut self, archive: &Dictionary) -> Check<()> {
        use idevice::{Idevice, springboardservices::SpringBoardServicesClient};
        use tokio::io::AsyncReadExt;

        // Exercise the pinned client's actual framing over an in-memory pipe only.
        let runtime = tokio::runtime::Builder::new_current_thread()
            .enable_time()
            .build()
            .map_err(|_| "Cannot start simulation")?;
        let (client, mut server) = tokio::io::duplex(8192);
        let mut board = SpringBoardServicesClient::new(Idevice::new(Box::new(client), "sample"));
        let bytes = runtime.block_on(async {
            let receive = tokio::spawn(async move {
                let mut bytes = Vec::new();
                let size = server.read_u32().await.map_err(|_| "Missing frame")?;
                server
                    .read_to_end(&mut bytes)
                    .await
                    .map_err(|_| "Broken frame")?;
                if size as usize != bytes.len() {
                    return Err("Expected exactly one frame");
                }
                Ok(bytes)
            });
            crate::usb::send_icons(&mut board, archive).await?;
            drop(board);
            receive.await.map_err(|_| "Receiver failed")?
        })?;
        let request =
            Value::from_reader(std::io::Cursor::new(bytes)).map_err(|_| "Invalid request")?;
        let expected = Dictionary::from_iter([
            ("command", "setIconState".into()),
            ("iconState", Value::Dictionary(archive.clone())),
        ]);
        if request != Value::Dictionary(expected) {
            return Err("Unexpected request");
        }
        let mut state = vec![archive.get("buttonBar").ok_or("Missing dock")?.clone()];
        state.extend_from_slice(
            archive
                .get("iconLists")
                .and_then(Value::as_array)
                .ok_or("Missing pages")?,
        );
        let mut next = self.0.clone();
        next.source
            .as_dictionary_mut()
            .ok_or("Invalid sample")?
            .insert("iconState".into(), Value::Array(state));
        // Page names and fixed cells ride along. They are not icons.
        let mut icons = archive.clone();
        icons.remove("listUniqueIdentifiers");
        icons.remove("listMetadata");
        if next.archive()? != icons {
            return Err("Unaccounted off-page apps");
        }
        reconstruct(&next.source)?;
        self.0 = next;
        Ok(())
    }
}
