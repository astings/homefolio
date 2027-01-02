use crate::Editor;
use gpui::{AsyncWindowContext, Context, Image, ImageFormat, Task, WeakEntity, Window};
use homefolio::{Draft, PlacementId, Snapshot, usb};
use plist::Value;
use std::{
    collections::{BTreeMap, BTreeSet},
    sync::Arc,
    time::{Duration, Instant},
};

// Pages show after every icon is answered, or this long after the layout arrived.
const LOADING: Duration = Duration::from_secs(8);

// A phone may be plugged in while the tests run. Only the opt-in USB test may reach it.
#[cfg(test)]
thread_local! {
    pub(crate) static USB_TEST: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

// Called where USB work is about to start. A test build stops here instead.
pub(crate) fn usb_guard(_what: &str) {
    #[cfg(test)]
    assert!(USB_TEST.get(), "tests must not start USB work: {_what}");
}

const CONNECTED: &str = "Connected";

#[derive(Default)]
pub(super) struct Connection {
    device: Option<(usb::DeviceKey, String)>,
    notice: &'static str,
    busy: bool,
    comparing: bool,
    // The session ended: a read failed or the phone disconnected. Reading starts a new one.
    pub(super) ended: bool,
    // Dropping the previous task cancels delivery of late artwork and connection events.
    session: Option<Task<()>>,
    // A new layout arrived at this time and this many of its icon requests are answered.
    pub loading: Option<(Instant, usize, usize)>,
    // A status to show once the next read has loaded or kept the draft.
    pub(super) after: Option<&'static str>,
}

impl Connection {
    pub fn storage_key(&self) -> String {
        self.device
            .as_ref()
            .map_or_else(|| "demo".into(), |(key, _)| key.storage_key())
    }

    // The toolbar's title: the phone, or what the window holds before one is read.
    pub fn label(&self) -> &str {
        match &self.device {
            Some((_, label)) => label,
            #[cfg(any(debug_assertions, test))]
            None if crate::development() => "Offline sample",
            None => "Homefolio",
        }
    }

    pub fn live(&self) -> bool {
        self.device.is_some()
    }

    pub(super) fn selected(&self) -> Option<&(usb::DeviceKey, String)> {
        self.device.as_ref()
    }

    // A phone has been read and its session has not ended.
    pub fn ready(&self) -> bool {
        self.live() && !self.ended
    }

    #[cfg(test)]
    pub(crate) fn connect_fixture(&mut self) {
        self.device = Some((usb::DeviceKey::fixture(), "Test iPhone".into()));
        self.ended = false;
        self.notice = CONNECTED;
    }

    pub fn busy(&self) -> bool {
        self.busy || self.comparing
    }

    pub fn notice(&self) -> &str {
        self.notice
    }

    pub fn button(&self) -> &'static str {
        if self.comparing {
            "Comparing…"
        } else if self.busy {
            "Reading…"
        } else {
            "Read iPhone"
        }
    }
}

impl Editor {
    // Compare the draft with a fresh read. The result goes to the status pill, so a modal
    // sheet, which covers it, takes no comparison. Nor does a device job in progress.
    pub(super) fn compare_iphone(&mut self, _: &mut Window, cx: &mut Context<Self>) {
        if self.modal() || self.connection.busy() {
            return;
        }
        // The Review sheet would cover the result.
        self.review = false;
        cx.notify();
        let key = match &self.connection.device {
            Some((key, _)) if self.connection.ready() => key.clone(),
            _ => {
                self.status = "Read an iPhone to compare".into();
                return;
            }
        };
        if !self.draft.shelf().is_empty() {
            self.status = "Move everything off the shelf to compare".into();
            return;
        }
        let revision = self.draft.revision();
        self.connection.comparing = true;
        self.status = "Comparing with the iPhone…".into();
        usb_guard("compare_iphone");
        cx.spawn(async move |this, cx| {
            let result = cx
                .background_executor()
                .spawn(async move { usb::read_source(&key) })
                .await;
            let _ = this.update(cx, |editor, cx| {
                editor.connection.comparing = false;
                editor.status = match result {
                    Ok(source) => comparison(&editor.draft, revision, &source),
                    Err(message) => message.into(),
                };
                cx.notify();
            });
        })
        .detach();
    }

    // Read first, then `replace_draft` decides what happens to the draft. `force` is the
    // dialog's Load iPhone Layout.
    pub(super) fn read_usb(&mut self, force: bool, window: &mut Window, cx: &mut Context<Self>) {
        if self.connection.busy() {
            return;
        }
        self.confirm_read = false;
        // A comparison with the earlier read no longer holds.
        self.status.clear();
        self.connection.loading = None;
        let confirmed = self.draft.revision();
        self.revoke();
        self.connection.busy = true;
        self.connection.ended = false;
        self.connection.notice = "Reading iPhone…";
        usb_guard("read_usb");
        self.connection.session = Some(cx.spawn_in(window, async move |this, cx| {
            if let Err(message) = read_and_watch(&this, confirmed, force, cx).await {
                let _ = this.update_in(cx, |editor, window, cx| {
                    editor.read_ended(message, window, cx);
                });
            }
        }));
        cx.notify();
    }

    // A read failed, asked or lost the phone, and the session with it. A write verified just
    // before is still reported.
    fn read_ended(&mut self, message: &'static str, window: &mut Window, cx: &mut Context<Self>) {
        self.connection.busy = false;
        self.connection.ended = true;
        self.connection.loading = None;
        self.connection.notice = message;
        if let Some(done) = self.connection.after.take() {
            self.status = done.into();
        }
        self.done_reading(window, cx);
        cx.notify();
    }

    // A layout read from the phone replaces the draft. The page in view stays in view when
    // the new layout has it.
    fn install_read(&mut self, draft: Draft, window: &mut Window, cx: &mut Context<Self>) {
        let active = self.active;
        self.install(draft, window, cx);
        if self.active != active {
            self.jump(active, window, cx);
        }
    }

    // Icons answered and requested while the loading indicator replaces the pages.
    pub(super) fn loading(&self, cx: &gpui::App) -> Option<(usize, usize)> {
        let (start, done, total) = self.connection.loading?;
        let now = cx.background_executor().now();
        (done < total && now.duration_since(start) < LOADING).then_some((done, total))
    }

    // The dialog's second line: what loading the iPhone's layout would lose.
    pub(super) fn read_loss(&self) -> String {
        match self.draft.preview().len() + self.draft.folder_edits().len() {
            0 => "Loading it clears this draft's undo history.".into(),
            1 => "Loading it replaces 1 unsaved change.".into(),
            n => format!("Loading it replaces {n} unsaved changes."),
        }
    }

    // The dialog's Keep Draft and Esc. The session ends, so the toolbar offers Read iPhone.
    pub(super) fn keep_draft(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.confirm_read = false;
        self.connection.ended = true;
        // The keyboard goes back to the page, unless a sheet was open under the dialog.
        if !self.modal() && !self.review {
            self.jump(self.active, window, cx);
        }
        cx.notify();
    }
}

fn comparison(draft: &Draft, revision: u64, source: &Value) -> String {
    if revision != draft.revision() {
        return "Draft edited during the read. Compare again.".into();
    }
    let expected = draft.materialize();
    match homefolio::recovery::source_difference(&expected, source) {
        Some("metrics") => "The iPhone grid differs. Your draft is unchanged.",
        Some("inventory") => "The app inventory differs. Your draft is unchanged.",
        Some("widget selection") => "A widget selection is missing from the USB records. Check your widgets.",
        Some("iconState") => {
            if let Some(delta) = homefolio::recovery::extra_page(&expected, source) {
                return crate::device::extra_message(delta);
            }
            fn lists(value: &Value) -> Option<&Vec<Value>> {
                value.as_dictionary()?.get("iconState")?.as_array()
            }
            if let (Some(wanted), Some(actual)) = (lists(&expected), lists(source)) {
                if wanted.len() != actual.len() {
                    return "The page count differs. Your draft is unchanged.".into();
                }
                match wanted.iter().zip(actual).position(|(a, b)| a != b) {
                    Some(0) => return "The dock differs. Your draft is unchanged.".into(),
                    Some(page) => return format!("First difference on page {page}. Your draft is unchanged."),
                    None => {}
                }
            }
            "The iPhone layout differs. Your draft is unchanged."
        }
        Some(_) => "The phone data differs. Your draft is unchanged.",
        None => {
            "Same icon order as the iPhone. Spacing, hidden pages and widget settings can't be checked."
        }
    }.into()
}

#[derive(Debug, PartialEq)]
enum Load {
    Keep,
    Replace,
    Ask,
}

// What a read does to the draft. The same icons from the same phone keep the draft and its
// history. Edits made since the read began (`confirmed`) are kept too. Another layout loads
// when that loses nothing: no history, a `first` read, which replaces the offline sample or
// no layout at all, or a phone that already holds the draft's layout, as after Apply. That
// layout leaves out the shelf, so the shelf must be empty, and it has the draft's `gaps`: the
// cells recorded as fixed for this read. Otherwise ask, unless the owner already chose to load.
fn replace_draft(
    draft: &Draft,
    source: &Value,
    same_phone: bool,
    first: bool,
    confirmed: u64,
    force: bool,
    gaps: &std::collections::BTreeMap<usize, homefolio::Pins>,
) -> Result<Load, &'static str> {
    let snapshot = draft.snapshot();
    let held = draft.shelf().is_empty() && *source == draft.materialize() && draft.pins() == *gaps;
    if same_phone && snapshot.source() == source {
        // The draft started from these icons. It also started from these gaps unless a write
        // since then recorded others, or dropped the record. Only then does it load again, and
        // only when that loses nothing.
        let settled = snapshot.pins(snapshot.original()) == *gaps;
        Ok(if settled || (draft.has_history() && !held) {
            Load::Keep
        } else {
            Load::Replace
        })
    } else if draft.revision() != confirmed && draft.has_history() {
        Err("Edited during the read · Read again to load the iPhone")
    } else if force || first || !draft.has_history() || held {
        Ok(Load::Replace)
    } else {
        Ok(Load::Ask)
    }
}

async fn read_and_watch(
    this: &WeakEntity<Editor>,
    confirmed: u64,
    force: bool,
    cx: &mut AsyncWindowContext,
) -> Result<(), &'static str> {
    let executor = cx.background_executor().clone();
    let mut phone = executor.spawn(async { usb::read() }).await?;
    let source = std::mem::replace(&mut phone.source, Value::Array(Vec::new()));
    let mut pending = this
        .update_in(cx, |editor, window, cx| {
            let same_phone = editor
                .connection
                .device
                .as_ref()
                .is_some_and(|(key, _)| *key == phone.key);
            let first = !editor.connection.live();
            // The gaps this phone was last told to keep.
            let root = editor.data_dir().with_file_name(phone.key.storage_key());
            let gaps = crate::gaps::recall(&root, &source);
            let load = replace_draft(
                &editor.draft,
                &source,
                same_phone,
                first,
                confirmed,
                force,
                &gaps,
            )?;
            let snapshot = match load {
                Load::Replace => Some(
                    Snapshot::parse_named(source, &phone.names)
                        .map_err(|_| "Unsupported layout. The current draft was kept.")?
                        .pinned(&gaps),
                ),
                Load::Keep => None,
                // The dialog asks. Its answer starts a new read, so this one ends here.
                Load::Ask => {
                    editor.popup = None;
                    editor.confirm_read = true;
                    return Err("The iPhone's layout changed · Draft kept");
                }
            };
            // Set first: installing loads the wallpaper saved for this phone.
            editor.connection.device = Some((phone.key.clone(), phone.label.clone()));
            let requests = snapshot.is_some();
            if let Some(snapshot) = snapshot {
                editor.install_read(Draft::new(snapshot), window, cx);
            }
            editor.done_reading(window, cx);
            if let Some(done) = editor.connection.after.take() {
                editor.status = done.into();
            }
            editor.connection.busy = false;
            editor.connection.notice = "Connected · Loading icons";
            let pending = artwork(&editor.draft);
            if requests {
                let now = cx.background_executor().now();
                editor.connection.loading = Some((now, 0, pending.len()));
            }
            cx.notify();
            Ok::<_, &'static str>(pending)
        })
        .map_err(|_| "Window closed")??;

    // One read of the wallpaper before the icons. A miss only sets a notice, and only when
    // nothing else is said: "iPhone updated" stays. `Err` means the session could not continue,
    // so the read ends with that message.
    let wallpaper;
    (phone, wallpaper) = executor
        .spawn(async move {
            let wallpaper = phone.wallpaper();
            (phone, wallpaper)
        })
        .await;
    let wallpaper = wallpaper?;
    this.update(cx, |editor, cx| {
        match wallpaper {
            Some((kind, png)) => editor.save_phone_wallpaper(kind, png, cx),
            None if editor.status.is_empty() => {
                editor.status = "The iPhone did not provide its wallpaper".into()
            }
            None => {}
        }
        cx.notify();
    })
    .map_err(|_| "Window closed")?;

    while !pending.is_empty() {
        let visible = this
            .read_with(cx, |editor, _| editor.visible())
            .map_err(|_| "Window closed")?;
        pending.sort_by_key(|(_, ids)| !ids.iter().any(|id| visible.contains(id)));
        let batch: Vec<_> = pending.drain(..pending.len().min(4)).collect();
        let updates;
        (phone, updates) = executor
            .spawn(async move {
                let mut updates = Vec::new();
                for (identifier, ids) in batch {
                    let image = phone
                        .icon(&identifier)?
                        .map(|png| Arc::new(Image::from_bytes(ImageFormat::Png, png)));
                    updates.push((ids, image));
                }
                Ok::<_, &'static str>((phone, updates))
            })
            .await?;
        this.update_in(cx, |editor, window, cx| {
            let shown = editor.loading(cx).is_some();
            if let Some((_, done, _)) = &mut editor.connection.loading {
                *done += updates.len();
            }
            // The pages appear: give the keyboard its page back.
            if shown && editor.loading(cx).is_none() {
                editor.jump(editor.active, window, cx);
            }
            for (ids, image) in updates {
                for id in ids {
                    if let Some(icon) = &image {
                        editor.icons.insert(id, icon.clone());
                    } else {
                        editor.icons.remove(&id);
                    }
                }
            }
            cx.notify();
        })
        .map_err(|_| "Window closed")?;
    }
    this.update(cx, |editor, cx| {
        editor.connection.notice = CONNECTED;
        editor.connection.loading = None;
        cx.notify();
    })
    .map_err(|_| "Window closed")?;
    loop {
        executor.timer(Duration::from_secs(2)).await;
        phone = executor
            .spawn(async move { phone.connected().then_some(phone) })
            .await
            .ok_or("Disconnected · Your changes are kept")?;
    }
}

// Request each identifier once per read, even when the app has several placements.
fn artwork(draft: &Draft) -> Vec<(String, Vec<PlacementId>)> {
    let snapshot = draft.snapshot();
    let inventory: BTreeSet<_> = snapshot.source().as_dictionary().unwrap()["inventory"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(|item| item.as_dictionary()?.get("CFBundleIdentifier")?.as_string())
        .collect();
    let mut requests = BTreeMap::<_, Vec<_>>::new();
    for &id in draft.layout().values().flatten().filter(|id| !id.is_gap()) {
        // A created folder has no record and no artwork.
        let Some(item) = snapshot.record(id).and_then(Value::as_dictionary) else {
            continue;
        };
        if item.contains_key("gridSize") {
            continue;
        }
        let identifier = item
            .get("bundleIdentifier")
            .and_then(Value::as_string)
            .or_else(|| {
                item.get("displayIdentifier")?
                    .as_string()
                    .filter(|key| inventory.contains(key))
            });
        if let Some(key) = identifier.filter(|s| !s.is_empty()) {
            requests.entry(key.to_owned()).or_default().push(id);
        }
    }
    requests.into_iter().collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use homefolio::{List, Position};

    #[test]
    fn a_busy_device_postpones_restart_with_a_clean_draft() {
        use crate::device::Panel;
        let mut app = gpui::TestAppContext::single();
        let editor = app.add_window(Editor::new);
        // A read, a comparison, a job on the phone, its result on screen and an App Store
        // lookup, one at a time. Each lets the restart go once it is over.
        let jobs: [fn(&mut Editor, bool); 5] = [
            |e, on| e.connection.busy = on,
            |e, on| e.connection.comparing = on,
            |e, on| e.device_panel = on.then_some(Panel::Working("Applying to iPhone…")),
            |e, on| e.device_panel = on.then_some(Panel::Stopped("Not sent", "Device")),
            |e, on| e.lookup = on.then(|| Task::ready(())),
        ];
        for job in jobs {
            assert!(app.read(crate::updates::can_restart));
            editor.update(&mut app, |e, _, _| job(e, true)).unwrap();
            assert!(!app.read(crate::updates::can_restart));
            editor.update(&mut app, |e, _, _| job(e, false)).unwrap();
        }
        assert!(app.read(crate::updates::can_restart));
    }

    #[cfg(debug_assertions)]
    #[test]
    fn mcp_opens_a_separate_unshared_sample_during_a_phone_read() {
        let mut app = gpui::TestAppContext::single();
        let (editor, cx) = app.add_window_view(Editor::new);
        let original = cx.windows()[0];
        cx.simulate_resize(gpui::size(gpui::px(610.), gpui::px(650.)));
        cx.simulate_keystrokes("d space right enter");
        editor.update(cx, |e, cx| {
            e.connection.busy = true;
            cx.notify();
        });
        cx.simulate_keystrokes("cmd-k");
        cx.update(|w, app| w.draw(app).clear(app));
        assert!(cx.debug_bounds("test-server").is_some());
        assert!(cx.debug_bounds("share-start").is_none());
        let open = cx.debug_bounds("open-sample").expect("Open offline sample");
        cx.simulate_click(open.center(), Default::default());
        cx.run_until_parked();
        assert_eq!(cx.windows().len(), 2);
        let other = cx.windows().into_iter().find(|w| *w != original).unwrap();
        let mut sample = gpui::VisualTestContext::from_window(other, cx);
        sample.update(|w, app| w.draw(app).clear(app));
        let start = sample
            .debug_bounds("share-start")
            .expect("Share sample draft");
        assert!(sample.debug_bounds("share-revoke").is_none());
        sample.simulate_click(start.center(), Default::default());
        sample.update(|w, app| w.draw(app).clear(app));
        assert!(sample.debug_bounds("share-revoke").is_some());
        editor.read_with(cx, |e, _| assert!(e.share.is_none()));
        sample.simulate_keystrokes("cmd-w");
        cx.run_until_parked();
        assert_eq!(cx.windows(), [original]);
        cx.simulate_keystrokes("escape cmd-k");
        editor.read_with(cx, |e, _| {
            assert!(e.sharing && e.share.is_none() && e.connection.busy());
            assert_eq!(e.draft.preview().len(), 2);
        });
    }

    // Explicit opt-in only. Editor tests store the reference under a temporary home.
    #[cfg(debug_assertions)]
    #[test]
    #[ignore = "requires one trusted multi-page USB iPhone and writes a temporary local copy"]
    fn usb_multi_page_review_and_in_memory_restore_are_read_only() {
        use homefolio::recovery::{Device, Review, Simulator, Status};
        USB_TEST.set(true);
        let phone = usb::read().expect("Read one unlocked phone");
        let draft = Draft::new(Snapshot::parse_named(phone.source.clone(), &phone.names).unwrap());
        assert!(draft.layout().contains_key(&List::Page(1)));
        let mut before = usb::recovery_read(&phone.key, &phone.label).unwrap();
        assert!(before.source == phone.source);
        before.inspected = true;
        let mut app = gpui::TestAppContext::single();
        let (editor, cx) = app.add_window_view(Editor::new);
        cx.simulate_resize(gpui::size(gpui::px(610.), gpui::px(650.)));
        editor.update_in(cx, |e, w, cx| {
            e.connection.device = Some((phone.key.clone(), phone.label.clone()));
            e.install(draft, w, cx);
        });
        drop(phone);
        cx.simulate_keystrokes("d space right enter cmd-i");
        let click = |cx: &mut gpui::VisualTestContext, id: &'static str| {
            cx.run_until_parked();
            cx.update(|w, app| w.draw(app).clear(app));
            assert!(cx.debug_bounds("send-test").is_none());
            let btn = cx
                .debug_bounds(id)
                .unwrap_or_else(|| panic!("missing {id}"));
            assert!(btn.bottom() <= gpui::px(650.));
            cx.simulate_click(btn.center(), Default::default());
        };
        cx.run_until_parked();
        cx.update(|w, app| w.draw(app).clear(app));
        // The sheet offers Apply. Never press it, or ⌘Return: only an in-memory pipe receives
        // the frames of the change that Apply would send.
        let apply = cx.debug_bounds("apply-iphone").expect("visible Apply");
        assert!(apply.bottom() <= gpui::px(650.));
        let (review, approved) = editor.read_with(cx, |e, _| e.approve().unwrap());
        assert!(review.approved().device == before.device);
        let mut receiver = Simulator::replay(before.clone());
        let dir = tempfile::tempdir().unwrap();
        let result = review
            .apply_recorded(&mut receiver, &approved, dir.path())
            .unwrap();
        assert!(result.status == Status::Verified);
        let after = receiver.read().unwrap();
        assert!(after.source == approved.materialize());
        let path = dir.path().join("before.plist");
        let target = after.restore(&path).unwrap();
        let review = Review::prepare_restore(&after, &target, &path)
            .unwrap()
            .unwrap();
        let second = tempfile::tempdir().unwrap();
        let restored = review
            .apply_recorded(&mut receiver, &target, second.path())
            .unwrap();
        assert!(restored.status == Status::Verified);
        assert!(receiver.read() == Some(before));
        editor.update_in(cx, |e, w, cx| e.open_backups(w, cx));
        click(cx, "backup-iphone");
        click(cx, "review-iphone-restore");
        cx.run_until_parked();
        editor.read_with(cx, |e, _| {
            assert!(matches!(
                e.device_panel,
                Some(crate::device::Panel::Stopped(
                    _,
                    "The iPhone already has this layout. No restore is needed."
                ))
            ));
            assert_eq!(e.draft.preview().len(), 2);
        });
        cx.simulate_keystrokes("escape escape cmd-z");
        assert!(editor.read_with(cx, |e, _| e.draft.preview().is_empty()));
    }

    fn sample() -> Draft {
        let source =
            Value::from_reader_xml(&include_bytes!("../../tests/fixtures/phone.plist")[..])
                .unwrap();
        Draft::new(Snapshot::parse(source).unwrap())
    }

    // Only a read that lands takes an applied draft off the disk otherwise, and the next
    // launch would bring it back as an edit.
    #[test]
    fn a_verified_apply_forgets_the_kept_draft_without_the_read_after_it() {
        use crate::device::Panel;
        use homefolio::recovery::{Reading, Report, Status, swap};
        let mut app = gpui::TestAppContext::single();
        let (editor, cx) = app.add_window_view(Editor::new);
        editor.update_in(cx, |e, w, cx| {
            e.connection.connect_fixture();
            let app = |name| crate::sample::record("bundleIdentifier", name);
            let page = vec![app("Alpha"), app("Bravo"), app("Charlie")];
            e.install(crate::sample::phone(4, 6, vec![page]), w, cx);
            let kept = e.data_dir().join("draft.plist");
            swap(&mut e.draft).unwrap();
            e.sync_slots(cx);
            assert!(kept.exists());
            let result = |status, source| {
                let read = Reading {
                    device: "test".into(),
                    source,
                    inspected: true,
                };
                let report = Report {
                    status,
                    approved: read.clone(),
                    observed: Some(read),
                    recording_error: None,
                    pins: Default::default(),
                    unseen: false,
                };
                Ok(Panel::Result(Box::new(report), None))
            };
            // The phone may not hold the draft, so the work stays on disk.
            let unknown = result(Status::Unknown("Send timed out"), e.draft.materialize());
            e.finish_device(unknown, "iPhone updated", w, cx);
            assert!(kept.exists());
            // No read can start after these two. A restore put another layout on the phone.
            e.connection.busy = true;
            let restored = result(Status::Verified, e.draft.snapshot().source().clone());
            e.finish_device(restored, "iPhone restored", w, cx);
            assert!(kept.exists());
            let applied = result(Status::Verified, e.draft.materialize());
            e.finish_device(applied, "iPhone updated", w, cx);
            assert!(!kept.exists());
            assert_eq!(e.status, "iPhone updated");
            // The applied draft is not written back. The next edit is kept.
            e.sync_slots(cx);
            assert!(!kept.exists());
            let list = List::Page(0);
            let first = e.draft.layout()[&list][0];
            e.draft
                .move_item(first, Position { list, index: 2 })
                .unwrap();
            e.sync_slots(cx);
            assert!(kept.exists());
        });
    }

    // The read that follows a verified write is what says so. The write is still reported
    // when that read cannot start or does not land.
    #[test]
    fn a_verified_write_is_reported_whatever_happens_to_the_read_after_it() {
        use crate::device::{Panel, READING};
        use homefolio::recovery::{Reading, Report, Status, fixture};
        let mut app = gpui::TestAppContext::single();
        let (editor, cx) = app.add_window_view(Editor::new);
        editor.update_in(cx, |e, w, cx| {
            e.connection.connect_fixture();
            let read = Reading {
                device: "test".into(),
                source: fixture(),
                inspected: true,
            };
            let verified = Panel::Result(
                Box::new(Report {
                    status: Status::Verified,
                    approved: read.clone(),
                    observed: Some(read),
                    recording_error: None,
                    pins: Default::default(),
                    unseen: false,
                }),
                None,
            );
            // Something else holds the connection, so no read can start and none will take
            // a dialog down.
            e.connection.busy = true;
            e.device_panel = Some(Panel::Working("Applying to iPhone…"));
            e.finish_device(Ok(verified), "iPhone updated", w, cx);
            assert!(e.device_panel.is_none() && e.connection.after.is_none());
            assert_eq!(e.status, "iPhone updated");

            // The read fails. Its dialog comes down and the status says what the write did.
            e.status.clear();
            e.connection.after = Some("iPhone restored");
            e.device_panel = Some(Panel::Working(READING));
            e.read_ended("Unlock the iPhone and retry", w, cx);
            assert!(e.device_panel.is_none() && e.connection.after.is_none());
            assert!(!e.connection.busy() && !e.connection.ready());
            assert_eq!(e.status, "iPhone restored");
            assert_eq!(e.connection.notice(), "Unlock the iPhone and retry");

            // A phone unplugged during a job ends the session and leaves the job's dialog.
            e.device_panel = Some(Panel::Working("Applying to iPhone…"));
            e.read_ended("Disconnected · Your changes are kept", w, cx);
            assert!(matches!(e.device_panel, Some(Panel::Working(_))));

            // The read asks, as after a restore over an edited draft.
            e.status.clear();
            e.connection.after = Some("iPhone restored");
            e.device_panel = Some(Panel::Working(READING));
            e.confirm_read = true;
            e.read_ended("The iPhone's layout changed · Draft kept", w, cx);
            assert!(e.confirm_read && e.device_panel.is_none());
            assert_eq!(e.status, "iPhone restored");
        });
        // The question is on screen once the dialog is down.
        cx.run_until_parked();
        cx.update(|w, app| w.draw(app).clear(app));
        assert!(cx.debug_bounds("keep-draft").is_some());
    }

    #[test]
    fn a_read_keeps_the_page_in_view() {
        let mut app = gpui::TestAppContext::single();
        let (editor, cx) = app.add_window_view(Editor::new);
        editor.update_in(cx, |e, w, cx| {
            e.install(sample(), w, cx);
            e.jump(List::Page(1), w, cx);
            assert_eq!(e.active, List::Page(1));
            e.install_read(sample(), w, cx);
            assert_eq!(e.active, List::Page(1));
            // A layout without that page opens on its first.
            let one = Snapshot::parse(homefolio::recovery::fixture()).unwrap();
            assert!(!one.original().contains_key(&List::Page(1)));
            e.install_read(Draft::new(one), w, cx);
            assert_eq!(e.active, List::Page(0));
        });
    }

    #[test]
    fn a_write_that_only_fixed_cells_reloads_the_draft_with_its_gaps() {
        let source = homefolio::recovery::fixture();
        let none = std::collections::BTreeMap::new();
        let list = List::Page(0);
        let read = |gaps| Draft::new(Snapshot::parse(source.clone()).unwrap().pinned(gaps));
        let mut draft = read(&none);
        // Notes moves two cells on, leaving a gap. The phone's icon order stays the same.
        let notes = draft.layout()[&list][1];
        draft.move_item(notes, Position { list, index: 3 }).unwrap();
        let (confirmed, gaps) = (draft.revision(), draft.pins());
        assert_eq!(draft.materialize(), source);
        let load = |draft: &Draft, gaps| {
            replace_draft(draft, &source, true, false, confirmed, false, gaps)
        };
        // Before the write nothing is recorded, so a read keeps the draft and its history.
        assert_eq!(load(&draft, &none), Ok(Load::Keep));
        // After it the read puts the gap back, which the draft did not start from. The phone
        // holds the draft, so it loads without asking and the gap is no longer a change.
        assert_eq!(load(&draft, &gaps), Ok(Load::Replace));
        let loaded = read(&gaps);
        assert_eq!(loaded.layout(), draft.layout());
        assert!(!loaded.repins() && loaded.preview().is_empty());
        assert_eq!(load(&loaded, &gaps), Ok(Load::Keep));

        // The record is gone, as after a write that could not be confirmed. A draft without
        // history loads the packed page. One with edits stays, whether they moved icons or
        // only gaps: the phone does not hold it.
        assert_eq!(load(&loaded, &none), Ok(Load::Replace));
        let mut closed = read(&gaps);
        closed
            .move_item(notes, Position { list, index: 1 })
            .unwrap();
        assert_eq!(closed.materialize(), source);
        let mut moved = read(&gaps);
        let clock = moved.layout()[&list][0];
        moved.move_item(clock, Position { list, index: 5 }).unwrap();
        for (edited, gaps) in [(&closed, &gaps), (&moved, &none), (&moved, &gaps)] {
            let kept = replace_draft(edited, &source, true, false, edited.revision(), false, gaps);
            assert_eq!(kept, Ok(Load::Keep));
        }
        // Closing the gap, once the phone is known to be packed, is what the phone holds.
        let packed = replace_draft(
            &closed,
            &source,
            true,
            false,
            closed.revision(),
            false,
            &none,
        );
        assert_eq!(packed, Ok(Load::Replace));
    }

    #[test]
    fn a_read_keeps_loads_or_asks_by_what_would_be_lost() {
        let mut draft = sample();
        let source = draft.snapshot().source().clone();
        // What the iPhone holds after a change made elsewhere: one icon fewer on page 2.
        let mut other = source.clone();
        other.as_dictionary_mut().unwrap()["iconState"]
            .as_array_mut()
            .unwrap()[2]
            .as_array_mut()
            .unwrap()
            .pop();
        // Nothing to lose: any other layout or phone loads.
        let fresh = draft.revision();
        assert_eq!(
            replace_draft(
                &draft,
                &source,
                true,
                false,
                fresh,
                false,
                &Default::default()
            ),
            Ok(Load::Keep)
        );
        assert_eq!(
            replace_draft(
                &draft,
                &other,
                true,
                false,
                fresh,
                false,
                &Default::default()
            ),
            Ok(Load::Replace)
        );
        assert_eq!(
            replace_draft(
                &draft,
                &source,
                false,
                false,
                fresh,
                false,
                &Default::default()
            ),
            Ok(Load::Replace)
        );
        let calls = draft.layout()[&List::Dock][0];
        let dock = |index| Position {
            list: List::Dock,
            index,
        };
        draft.move_item(calls, dock(1)).unwrap();
        let confirmed = draft.revision();
        // The same layout from the same phone keeps the draft and its history.
        assert_eq!(
            replace_draft(
                &draft,
                &source,
                true,
                false,
                confirmed,
                false,
                &Default::default()
            ),
            Ok(Load::Keep)
        );
        // Another layout would replace the changes, so ask.
        assert_eq!(
            replace_draft(
                &draft,
                &other,
                true,
                false,
                confirmed,
                false,
                &Default::default()
            ),
            Ok(Load::Ask)
        );
        assert_eq!(
            replace_draft(
                &draft,
                &source,
                false,
                false,
                confirmed,
                false,
                &Default::default()
            ),
            Ok(Load::Ask)
        );
        // The iPhone already holds the draft's layout, as after Apply: nothing is lost.
        let applied = draft.materialize();
        assert_eq!(
            replace_draft(
                &draft,
                &applied,
                true,
                false,
                confirmed,
                false,
                &Default::default()
            ),
            Ok(Load::Replace)
        );
        // A parked item is in no layout the iPhone can hold, so loading would lose it.
        let mut parked = draft.clone();
        let shelf = Position {
            list: List::Shelf,
            index: 0,
        };
        parked.move_item(calls, shelf).unwrap();
        assert_eq!(
            replace_draft(
                &parked,
                &parked.materialize(),
                true,
                false,
                parked.revision(),
                false,
                &Default::default()
            ),
            Ok(Load::Ask)
        );
        // The offline sample makes way for a phone, and Load iPhone Layout was the answer.
        assert_eq!(
            replace_draft(
                &draft,
                &other,
                false,
                true,
                confirmed,
                false,
                &Default::default()
            ),
            Ok(Load::Replace)
        );
        assert_eq!(
            replace_draft(
                &draft,
                &other,
                true,
                false,
                confirmed,
                true,
                &Default::default()
            ),
            Ok(Load::Replace)
        );
        // An edit made during the read stays, even when loading was the answer.
        draft.move_item(calls, dock(0)).unwrap();
        assert!(
            replace_draft(
                &draft,
                &other,
                true,
                false,
                confirmed,
                false,
                &Default::default()
            )
            .is_err()
        );
        assert!(
            replace_draft(
                &draft,
                &other,
                true,
                false,
                confirmed,
                true,
                &Default::default()
            )
            .is_err()
        );
        // Undone edits leave no changes, but a history to protect.
        assert!(draft.undo() && draft.undo() && draft.preview().is_empty());
        let undone = draft.revision();
        assert_eq!(
            replace_draft(
                &draft,
                &other,
                true,
                false,
                undone,
                false,
                &Default::default()
            ),
            Ok(Load::Ask)
        );
    }

    #[test]
    fn comparing_a_hand_edit_never_replaces_the_draft_or_overstates_a_match() {
        let mut draft = sample();
        let original = draft.snapshot().source().clone();
        let dock = List::Dock;
        draft
            .move_item(
                draft.layout()[&dock][0],
                Position {
                    list: dock,
                    index: 1,
                },
            )
            .unwrap();
        let changed = draft.materialize();
        let revision = draft.revision();
        assert!(comparison(&draft, revision, &original).contains("dock differs"));
        assert!(comparison(&draft, revision, &changed).contains("can't be checked"));
        let mut phone = changed.clone();
        let icons = phone.as_dictionary_mut().unwrap()["iconState"]
            .as_array_mut()
            .unwrap();
        icons[2].as_array_mut().unwrap().pop();
        assert!(comparison(&draft, revision, &phone).contains("page 2"));
        phone.as_dictionary_mut().unwrap()["iconState"]
            .as_array_mut()
            .unwrap()
            .pop();
        assert!(comparison(&draft, revision, &phone).contains("page count"));
        let mut stale = changed;
        stale.as_dictionary_mut().unwrap()["inventory"]
            .as_array_mut()
            .unwrap()
            .pop();
        assert!(comparison(&draft, revision, &stale).contains("inventory"));
        assert_eq!(draft.revision(), revision);
        assert!(draft.undo());
        assert!(comparison(&draft, revision, &original).contains("edited"));
        assert_eq!(draft.materialize(), original);
    }

    #[test]
    fn icon_requests_cover_folders_repeated_placements_and_the_app_library() {
        let requests: BTreeMap<_, _> = artwork(&sample()).into_iter().collect();
        assert_eq!(requests.len(), 7);
        assert_eq!(requests["example.maps"].len(), 2);
        assert_ne!(requests["example.bus"], requests["example.trains"]);
        assert!(requests.contains_key("example.meter"));
        assert!(!requests.contains_key("example.opaque"));
        // The App Library panel shows unplaced apps, so they need art too.
        assert!(requests.contains_key("example.unplaced"));
    }
}
