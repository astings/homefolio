use super::*;
use board::{ACCENT, FILL, LINE, accent, button, disclosure, row};
use gpui::{Div, FontWeight, Role, div, rgb, rgba};
use homefolio::{
    Snapshot,
    recovery::{ExtraPage, Reading, Report, Review, Status, extra_page, load},
    usb,
};
use std::{
    fs,
    path::{Path, PathBuf},
    time::SystemTime,
};

type Check<T> = Result<T, &'static str>;

const NO_BACKUPS: &str = "No backups yet. One is saved before every change to the iPhone.";
const BACKUPS_NOTE: &str = "Backups stay on this Mac, unencrypted. They hold your app list and layout. Spacing, hidden pages and widget settings may be missing.";

// The draft holds the phone's icons in the phone's order and fixes the cells the phone holds.
const UNCHANGED: &str = "No change to send.";
// A fresh read after an unknown result found another layout.
const DIFFERS: &str = "The iPhone differs from what was sent.";
// A fresh read after an unknown result of a write that changed gaps only.
const UNSEEN: &str = "Gaps can't be checked over USB.";
// Heads a stopped Apply, Restore or restore check.
const NOT_SENT: &str = "Nothing was sent";
// Heads the dialog that stays up while the phone is read again after a verified write.
pub(super) const READING: &str = "Reading iPhone…";

pub(super) struct Pending {
    before: Reading,
    draft: Draft,
    restore: Option<PathBuf>,
}

impl Pending {
    fn new(device: String, draft: Draft) -> Check<Self> {
        if !draft.shelf().is_empty() {
            return Err("Nonempty shelf");
        }
        let source = draft.snapshot().source().clone();
        if source == draft.materialize() && !draft.repins() {
            return Err(UNCHANGED);
        }
        Ok(Self {
            before: Reading {
                device,
                source,
                inspected: false,
            },
            draft,
            restore: None,
        })
    }

    fn cleanup(read: Reading, original: &Path) -> Check<Self> {
        let path = original.with_file_name("approved.plist");
        let observed = load(&original.with_file_name("observed.plist"), &read.device)?;
        let draft = read.restore(&path)?;
        if read.source != observed || extra_page(draft.snapshot().source(), &observed).is_none() {
            return Err("The phone no longer matches the extra page recorded after this change.");
        }
        Ok(Self {
            before: read,
            draft,
            restore: Some(path),
        })
    }

    // Sends the layout that was applied again, to clear the page iOS added after it.
    fn extra_page(&self) -> bool {
        self.restore
            .as_ref()
            .is_some_and(|path| path.ends_with("approved.plist"))
    }

    fn removals(&self) -> Vec<String> {
        if self.restore.is_none() {
            return self
                .draft
                .preview()
                .iter()
                .filter(|change| change.to.list == List::Library)
                .map(|change| layout::name(&self.draft, change.id).to_owned())
                .collect();
        }
        let Ok(current) = Snapshot::parse(self.before.source.clone()) else {
            return Vec::new();
        };
        let current = Draft::new(current);
        let kept: std::collections::BTreeSet<_> = self
            .draft
            .snapshot()
            .placed_apps()
            .map(|(_, app)| app)
            .collect();
        current
            .snapshot()
            .placed_apps()
            .filter(|(_, app)| !kept.contains(app))
            .map(|(id, _)| layout::name(&current, id).to_owned())
            .collect()
    }

    pub(super) fn check(&self, device: &str, editor: &Draft) -> Check<Review> {
        if self.before.device != device {
            return Err("Device");
        }
        if !editor.shelf().is_empty() {
            return Err("Nonempty shelf");
        }
        let mut read = self.before.clone();
        read.inspected = true;
        if let Some(path) = &self.restore {
            return Review::prepare_restore(&read, &self.draft, path)?.ok_or("Already restored.");
        }
        let review = Review::prepare(&read, &self.draft)?.ok_or("No changes to send.")?;
        if Review::prepare(&read, editor)?.as_ref() != Some(&review) {
            return Err("Draft changed. Review it again.");
        }
        Ok(review)
    }
}

pub(super) enum Panel {
    // A job is running, under this heading.
    Working(&'static str),
    // A job did not run or did not finish: its heading and the reason.
    Stopped(&'static str, &'static str),
    Copies {
        paths: Vec<Backup>,
        index: usize,
        layout: Check<Box<Draft>>,
        extra: Option<ExtraPage>,
    },
    // A restore to confirm, with the backup's age and kind.
    Pending(Box<Pending>, String),
    Result(Box<Report>, Option<&'static str>),
}

// One row of the Backups list.
#[derive(Clone)]
pub(super) struct Backup {
    path: PathBuf,
    modified: Option<SystemTime>,
    // Saved by a write: its folder also holds the layout that was sent.
    before_change: bool,
}

impl Backup {
    // "2 hours ago · Before a change"
    fn label(&self, now: SystemTime) -> String {
        let kind = if self.before_change {
            "Before a change"
        } else {
            "Saved by hand"
        };
        match self.modified {
            Some(then) => format!("{} · {kind}", age(now, then)),
            None => kind.into(),
        }
    }
}

// "1 page", "3 pages"
fn count(n: usize, unit: &str) -> String {
    format!("{n} {unit}{}", if n == 1 { "" } else { "s" })
}

// ponytail: relative ages only, and months of 30 days. Absolute local dates need a
// time-zone crate.
fn age(now: SystemTime, then: SystemTime) -> String {
    // A file dated after now counts as new.
    let minutes = now.duration_since(then).map_or(0, |d| d.as_secs() / 60) as usize;
    let (hours, days) = (minutes / 60, minutes / (60 * 24));
    let (n, unit) = match () {
        _ if minutes < 1 => return "Just now".into(),
        _ if hours < 1 => (minutes, "minute"),
        _ if days < 1 => (hours, "hour"),
        _ if days < 2 => return "Yesterday".into(),
        _ if days < 60 => (days, "day"),
        _ => (days / 30, "month"),
    };
    format!("{} ago", count(n, unit))
}

// "8 pages · 5 folders · 3 widgets"
fn counts(draft: &Draft) -> String {
    let layout = draft.layout();
    let pages = layout.keys().filter(|l| matches!(l, List::Page(_))).count();
    let folders = layout
        .keys()
        .filter(|l| matches!(l, List::Folder(_, 0)))
        .count();
    let widgets = layout
        .values()
        .flatten()
        .filter(|&&id| draft.snapshot().widget(id))
        .count();
    [
        count(pages, "page"),
        count(folders, "folder"),
        count(widgets, "widget"),
    ]
    .join(" · ")
}

// Newest first.
fn copies(root: &Path) -> Check<Vec<Backup>> {
    let entries = match fs::read_dir(root) {
        Ok(entries) => entries,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(_) => return Err("Cannot open the backups folder."),
    };
    let mut files = Vec::new();
    for entry in entries.flatten() {
        if !entry.file_type().is_ok_and(|t| t.is_dir()) {
            continue;
        }
        let path = entry.path().join("before.plist");
        if let Ok(meta) = path.symlink_metadata()
            && meta.is_file()
        {
            files.push(Backup {
                modified: meta.modified().ok(),
                before_change: path
                    .with_file_name("approved.plist")
                    .symlink_metadata()
                    .is_ok_and(|sent| sent.is_file()),
                path,
            });
        }
    }
    files.sort_by(|a, b| (b.modified, &b.path).cmp(&(a.modified, &a.path)));
    Ok(files)
}

fn selected_copy(paths: Vec<Backup>, index: usize, device: &str) -> Panel {
    let layout = paths
        .get(index)
        .ok_or(NO_BACKUPS)
        .and_then(|backup| load(&backup.path, device))
        .and_then(|source| Snapshot::parse(source).map_err(|_| "Cannot open the layout."))
        .map(|snapshot| Box::new(Draft::new(snapshot)));
    // Only a development build offers to clear an extra page. Such a page came from its first
    // write, which did not yet name the apps to keep off the Home Screen.
    let extra = paths
        .get(index)
        .filter(|_| layout.is_ok() && crate::development())
        .and_then(|backup| {
            let approved = load(&backup.path.with_file_name("approved.plist"), device).ok()?;
            let observed = load(&backup.path.with_file_name("observed.plist"), device).ok()?;
            extra_page(&approved, &observed)
        });
    Panel::Copies {
        paths,
        index,
        layout,
        extra,
    }
}

// Back Up Now: saves what was read and selects its row.
fn back_up(read: Check<Reading>, root: &Path) -> Panel {
    read.and_then(|read| {
        let dir = new_directory(root)?;
        let path = dir.join("before.plist");
        read.save(&path)?;
        let files = copies(root)?;
        let index = files
            .iter()
            .position(|backup| backup.path == path)
            .ok_or("Cannot find the new backup.")?;
        Ok(selected_copy(files, index, &read.device))
    })
    .unwrap_or_else(|why| Panel::Stopped("Backup not saved", why))
}

fn new_directory(root: &Path) -> Check<PathBuf> {
    storage::copies_dir(root).map_err(|_| "Cannot create the backups folder.")
}

fn device_lock(root: &Path) -> Check<fs::File> {
    let lock = fs::File::open(root).map_err(|_| "Cannot lock the backups folder.")?;
    lock.try_lock()
        .map_err(|_| "Another change is in progress.")?;
    Ok(lock)
}

pub(super) fn extra_message(delta: ExtraPage) -> String {
    let mut message = format!(
        "Extra page {} contains {} apps that were off the Home Screen.",
        delta.number, delta.icons
    );
    if delta.widget_changes > 0 {
        message.push_str(" A widget selection field is also missing. Check your widgets.");
    }
    message
}

// The phone is no longer what was read, so reading it again is the next step.
fn stale(message: &str) -> bool {
    matches!(
        message,
        "Device" | "iconState" | "widget selection" | "metrics" | "inventory" | "Metadata"
    )
}

pub(super) fn reason(message: &'static str) -> &'static str {
    match message {
        "Nonempty shelf" => "Move everything off the shelf first.",
        "Device" => "The connected iPhone or its iOS version changed.",
        UNCHANGED => "iOS can't keep a gap before a folder or a widget.",
        // What the model crate says about a backup file.
        "Unreadable recovery copy" | "Invalid recovery layout" => "This backup can't be read.",
        "Wrong recovery device" => "This backup is from another iPhone or iOS version.",
        _ if stale(message) => "The iPhone changed since it was read.",
        _ => message,
    }
}

#[derive(Debug, PartialEq)]
enum Outcome {
    Finished,
    Unsaved,
    Different(String),
    Unknown(String),
}

// What a report means for the owner. Only a verified result that is also saved on this Mac
// needs no screen.
fn outcome(report: &Report) -> Outcome {
    match report.status {
        Status::Verified if report.recording_error.is_none() => Outcome::Finished,
        Status::Verified => Outcome::Unsaved,
        Status::Different("widget selection") => Outcome::Different(
            "A widget lost its settings. Check your widgets on the iPhone.".into(),
        ),
        Status::Different(_) => Outcome::Different(
            report
                .observed
                .as_ref()
                .and_then(|actual| extra_page(&report.approved.source, &actual.source))
                .map_or_else(
                    || "iOS arranged some icons differently.".into(),
                    extra_message,
                ),
        ),
        Status::Unknown(reason) => Outcome::Unknown(reason.into()),
    }
}

// What a fresh read means after a result that could not be confirmed. A match is the verified
// result that the first read-back could not give, unless the write changed no icon: the phone
// then reads the same whether or not it landed.
fn recheck(mut report: Box<Report>, read: Check<Reading>) -> Panel {
    let check = match read {
        Err(reason) => Some(reason),
        Ok(read)
            if read.device == report.approved.device && read.source == report.approved.source =>
        {
            if report.unseen {
                Some(UNSEEN)
            } else {
                report.status = Status::Verified;
                None
            }
        }
        Ok(_) => Some(DIFFERS),
    };
    Panel::Result(report, check)
}

impl Editor {
    // The Backups window. Listing reads this Mac's folder only.
    pub(super) fn open_device(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        let Some((key, label)) = self.connection.selected() else {
            return;
        };
        if self.connection.busy() {
            return;
        }
        let id = key.recovery_id(label);
        let panel =
            copies(&self.data_dir().join("Recovery")).map(|files| selected_copy(files, 0, &id));
        self.full_layout = false;
        self.device_panel =
            Some(panel.unwrap_or_else(|why| Panel::Stopped("Can't open Backups", why)));
        w.focus(&self.review_focus, cx);
        cx.notify();
    }

    // What Apply would send: the change built from the draft, then checked against the editor.
    // Nothing here talks to the phone.
    pub(super) fn approve(&self) -> Check<(Review, Draft)> {
        let (key, label) = self.connection.selected().ok_or("Read an iPhone first.")?;
        let id = key.recovery_id(label);
        let pending = Pending::new(id.clone(), self.draft.clone())?;
        Ok((pending.check(&id, &self.draft)?, pending.draft))
    }

    // Apply, in one step. The sheet's Apply button and ⌘Return are the explicit confirmation.
    // A change that fails its checks stops here, before any USB call.
    pub(super) fn apply_now(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        if !self.can_apply() || self.device_panel.is_some() {
            return;
        }
        match self.approve() {
            Ok((review, draft)) => {
                self.review = false;
                self.run_device(
                    "Applying to iPhone…",
                    "iPhone updated",
                    w,
                    cx,
                    move |key, _, root| {
                        let dir = new_directory(&root)?;
                        let _lock = device_lock(&root)?;
                        let result = usb::apply(&key, review, &draft, &dir)?;
                        Ok(Panel::Result(Box::new(result), None))
                    },
                );
            }
            Err(error) => {
                self.device_panel = Some(Panel::Stopped(NOT_SENT, error));
                w.focus(&self.review_focus, cx);
                cx.notify();
            }
        }
    }

    // `label` heads the sheet while the job runs. `done` is the status once a write is
    // verified and saved.
    fn run_device(
        &mut self,
        label: &'static str,
        done: &'static str,
        w: &mut Window,
        cx: &mut Context<Self>,
        job: impl FnOnce(usb::DeviceKey, String, PathBuf) -> Check<Panel> + Send + 'static,
    ) {
        let Some((key, phone)) = self.connection.selected().cloned() else {
            return;
        };
        if self.connection.busy() || matches!(self.device_panel, Some(Panel::Working(_))) {
            return;
        }
        let root = self.data_dir().join("Recovery");
        // A comparison made before this job no longer holds.
        self.status.clear();
        self.full_layout = false;
        self.device_panel = Some(Panel::Working(label));
        w.focus(&self.review_focus, cx);
        cx.notify();
        crate::connection::usb_guard("run_device");
        cx.spawn_in(w, async move |this, cx| {
            let result = cx
                .background_executor()
                .spawn(async move { job(key, phone, root) })
                .await;
            let _ = this.update_in(cx, |e, w, cx| e.finish_device(result, done, w, cx));
        })
        .detach();
    }

    // A verified and saved result needs no screen: the phone, which now holds the draft's
    // layout, is read again and the status says `done`. Anything else is shown.
    pub(super) fn finish_device(
        &mut self,
        result: Check<Panel>,
        done: &'static str,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let panel = result.unwrap_or_else(|why| Panel::Stopped(NOT_SENT, why));
        if let Panel::Result(report, _) = &panel {
            crate::gaps::remember(&self.data_dir(), report);
        }
        // The phone holds this draft, whatever becomes of the read after it. A restore of
        // another layout, or a result that is different or unknown, leaves the kept draft.
        if let Panel::Result(report, None) = &panel
            && matches!(outcome(report), Outcome::Finished | Outcome::Unsaved)
            && self.draft.shelf().is_empty()
            && report.approved.source == self.draft.materialize()
        {
            self.forget();
        }
        if matches!(&panel, Panel::Result(report, None) if outcome(report) == Outcome::Finished) {
            if self.connection.busy() {
                // No read can start, so nothing would take a dialog down or say `done` later.
                self.device_panel = None;
                self.jump(self.active, w, cx);
                self.status = done.into();
            } else {
                // The dialog stays up until the read lands, so no edit is made against the
                // layout the phone no longer holds.
                self.connection.after = Some(done);
                self.device_panel = Some(Panel::Working(READING));
                self.read_usb(false, w, cx);
            }
        } else {
            // Apply could only stop again once the phone has changed or a result is shown, so
            // the session ends and the toolbar offers Read iPhone.
            self.connection.ended |= match &panel {
                Panel::Stopped(_, why) => stale(why),
                Panel::Result(..) => true,
                _ => false,
            };
            self.device_panel = Some(panel);
            cx.notify();
        }
    }

    // The dialog a verified write keeps up comes down once the phone is read again, and the
    // keyboard goes back to the page. A job's own dialog stays.
    pub(super) fn done_reading(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        if matches!(self.device_panel, Some(Panel::Working(READING))) {
            self.device_panel = None;
            if !self.modal() && !self.review {
                self.jump(self.active, w, cx);
            }
            cx.notify();
        }
    }

    // Check Again: a fresh read after a result that could not be confirmed.
    pub(super) fn check_again(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        // The result stays on screen when the read cannot start.
        if self.connection.selected().is_none() || self.connection.busy() {
            return;
        }
        let Some(Panel::Result(report, _)) = self.device_panel.take() else {
            return;
        };
        // ponytail: a match after a restore also ends on "iPhone updated". Keep the job's text in the result if that matters.
        self.run_device(
            "Checking iPhone…",
            "iPhone updated",
            w,
            cx,
            move |key, label, _| Ok(recheck(report, usb::recovery_read(&key, &label))),
        );
    }

    // Load iPhone Layout and Read iPhone: close the sheets and read the phone.
    fn load_iphone(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        self.device_panel = None;
        // The keyboard goes back to the page.
        self.jump(self.active, w, cx);
        self.read_usb(false, w, cx);
    }

    fn select_copy(&mut self, index: usize, w: &mut Window, cx: &mut Context<Self>) {
        let Some((key, label)) = self.connection.selected() else {
            return;
        };
        if let Some(Panel::Copies { paths, .. }) = &mut self.device_panel
            && index < paths.len()
        {
            self.device_panel = Some(selected_copy(
                std::mem::take(paths),
                index,
                &key.recovery_id(label),
            ));
            w.focus(&self.review_focus, cx);
            cx.notify();
        }
    }

    fn review_restore(&mut self, cleanup: bool, w: &mut Window, cx: &mut Context<Self>) {
        let Some(Panel::Copies {
            paths,
            index,
            layout: Ok(saved),
            extra,
        }) = &self.device_panel
        else {
            return;
        };
        if cleanup && extra.is_none() {
            return;
        }
        let path = paths[*index].path.clone();
        let backup = paths[*index].label(SystemTime::now());
        let target = saved.snapshot().source().clone();
        let parked = !self.draft.shelf().is_empty();
        self.run_device("Checking iPhone…", "", w, cx, move |key, label, _| {
            let read = usb::recovery_read(&key, &label)?;
            if load(&path, &read.device)? != target {
                return Err("The selected backup changed. Open Backups again.");
            }
            if !cleanup && read.source == target {
                return Err("The iPhone already has this layout. No restore is needed.");
            }
            if parked {
                return Err("Nonempty shelf");
            }
            if cleanup {
                return Pending::cleanup(read, &path).map(|p| Panel::Pending(Box::new(p), backup));
            }
            let draft = read.restore(&path)?;
            if draft.materialize() != target {
                return Err("The backup changed.");
            }
            let pending = Pending {
                before: read,
                draft,
                restore: Some(path),
            };
            Ok(Panel::Pending(Box::new(pending), backup))
        });
    }

    fn confirm_device(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        let Some((key, label)) = self.connection.selected() else {
            return;
        };
        if self.connection.busy() {
            return;
        }
        let panel = self.device_panel.take();
        let Some(Panel::Pending(pending, _)) = panel else {
            self.device_panel = panel;
            return;
        };
        let review = match pending.check(&key.recovery_id(label), &self.draft) {
            Ok(review) => review,
            Err(error) => {
                self.device_panel = Some(Panel::Stopped(NOT_SENT, error));
                // The pressed button is gone, so give the dialog the focus for Esc.
                w.focus(&self.review_focus, cx);
                cx.notify();
                return;
            }
        };
        self.run_device(
            "Restoring…",
            "iPhone restored",
            w,
            cx,
            move |key, _, root| {
                let dir = new_directory(&root)?;
                let _lock = device_lock(&root)?;
                let result = usb::apply(&key, review, &pending.draft, &dir)?;
                Ok(Panel::Result(Box::new(result), None))
            },
        );
    }
}

pub(super) fn contents(draft: &Draft, removals: Vec<String>) -> gpui::Stateful<Div> {
    div()
        .id("layout-reference")
        .debug_selector(|| "layout-reference".into())
        .flex_1()
        .min_h_0()
        .overflow_y_scroll()
        .when(!removals.is_empty(), |list| {
            list.child(
                div()
                    .pb_2()
                    .font_weight(FontWeight::SEMIBOLD)
                    .child(format!("Remove from Home Screen · {}", removals.join(", "))),
            )
        })
        .children(
            draft
                .layout()
                .iter()
                .filter(|(list, _)| **list != List::Shelf)
                .map(|(&list, ids)| {
                    let title = match list {
                        List::Dock => "Dock".into(),
                        List::Page(n) => format!("Page {}", n + 1),
                        List::Folder(id, n) => {
                            format!("{} · page {}", layout::name(draft, id), n + 1)
                        }
                        List::Library => "Off the Home Screen · inferred".into(),
                        List::Shelf => unreachable!(),
                    };
                    let names = ids
                        .iter()
                        .filter(|id| !id.is_gap())
                        .map(|&id| layout::name(draft, id))
                        .collect::<Vec<_>>()
                        .join("  ·  ");
                    div()
                        .pb_2()
                        .child(div().font_weight(FontWeight::SEMIBOLD).child(title))
                        .child(if names.is_empty() {
                            "Empty".to_string()
                        } else {
                            names
                        })
                }),
        )
}

impl Panel {
    // A job's sheet is headed by what it is doing or what happened.
    pub(super) fn title(&self) -> &'static str {
        match self {
            Self::Working(label) => label,
            Self::Stopped(heading, _) => heading,
            Self::Copies { .. } => "Backups",
            Self::Pending(pending, _) if pending.extra_page() => {
                "Return the extra icons to App Library?"
            }
            Self::Pending(..) => "Restore this backup?",
            Self::Result(report, _) => match outcome(report) {
                Outcome::Finished | Outcome::Unsaved => "iPhone updated",
                Outcome::Different(_) => "iPhone updated, with differences",
                Outcome::Unknown(_) => "Couldn't confirm the result",
            },
        }
    }

    // Backups fills its sheet. A job's states are as tall as what they say, and end with one
    // row of buttons, the main one last. `full_layout` is the Show layout disclosure.
    pub(super) fn render(&self, full_layout: bool, cx: &mut Context<Editor>) -> Div {
        let body = div().flex().flex_col().p_5().gap_3().w_full().min_h_0();
        let buttons = || row().flex_none().justify_end().gap_2();
        let note = |text: &'static str| div().flex_none().opacity(0.7).child(text);
        let backups = || {
            button("view-backups", "Backups…")
                .on_click(cx.listener(|e, _, w, cx| e.open_device(w, cx)))
        };
        let load = |label| {
            accent(button("load-iphone", label))
                .on_click(cx.listener(|e, _, w, cx| e.load_iphone(w, cx)))
        };
        match self {
            Self::Working(_) => body.child("Keep the iPhone unlocked and connected."),
            Self::Stopped(_, why) => body
                .debug_selector(|| "nothing-sent".into())
                .child(
                    div()
                        .id("apply-blocked")
                        .role(Role::Status)
                        .child(reason(why)),
                )
                .child(
                    buttons()
                        .child(
                            button("close-stopped", "Close")
                                .on_click(cx.listener(|e, _, w, cx| e.close_panel(w, cx))),
                        )
                        .when(stale(why), |r| r.child(load("Read iPhone"))),
                ),
            Self::Copies {
                paths,
                index,
                layout,
                extra,
            } => {
                let now = SystemTime::now();
                let body = body.flex_1().child(row().flex_none().child(
                    button("backup-iphone", "Back Up Now").on_click(cx.listener(|e, _, w, cx| {
                        e.run_device("Saving backup…", "", w, cx, |key, label, root| {
                            Ok(back_up(usb::recovery_read(&key, &label), &root))
                        });
                    })),
                ));
                if paths.is_empty() {
                    return body
                        .child(
                            div()
                                .debug_selector(|| "no-backups".into())
                                .child(NO_BACKUPS),
                        )
                        .child(note(BACKUPS_NOTE));
                }
                let body = body
                    .child(
                        div()
                            .id("backups")
                            .flex()
                            .flex_col()
                            .gap(px(6.))
                            .min_h_0()
                            // Beside the layout, four rows stay in view.
                            .when(full_layout, |list| list.max_h(px(146.)))
                            .overflow_y_scroll()
                            .children(paths.iter().enumerate().map(|(i, backup)| {
                                let label = backup.label(now);
                                row()
                                    .id(("backup", i))
                                    .debug_selector(move || format!("backup-{i}"))
                                    .role(Role::Button)
                                    .aria_label(label.clone())
                                    .focusable()
                                    .tab_stop(true)
                                    .cursor_pointer()
                                    .flex_none()
                                    .h(px(32.))
                                    .px(px(10.))
                                    .rounded(px(8.))
                                    .border_1()
                                    .border_color(if i == *index {
                                        rgb(ACCENT)
                                    } else {
                                        rgba(LINE)
                                    })
                                    .hover(|s| s.bg(rgba(FILL)))
                                    .focus(|s| s.bg(rgba(FILL)))
                                    .child(label)
                                    .on_click(
                                        cx.listener(move |e, _, w, cx| e.select_copy(i, w, cx)),
                                    )
                            })),
                    )
                    .when_some(*extra, |body, delta| {
                        body.child(
                            row()
                                .flex_none()
                                .gap_2()
                                .child(div().flex_1().min_w_0().child(extra_message(delta)))
                                .child(
                                    accent(button("review-extra-page", "Review extra page…"))
                                        .on_click(
                                            cx.listener(|e, _, w, cx| {
                                                e.review_restore(true, w, cx)
                                            }),
                                        ),
                                ),
                        )
                    });
                let body = match layout {
                    Ok(draft) => body
                        .child(
                            row()
                                .flex_none()
                                .gap_2()
                                .child(div().flex_1().min_w_0().child(counts(draft)))
                                .child(button("review-iphone-restore", "Restore…").on_click(
                                    cx.listener(|e, _, w, cx| e.review_restore(false, w, cx)),
                                )),
                        )
                        .child(disclosure("layout", full_layout, cx))
                        .when(full_layout, |body| body.child(contents(draft, Vec::new()))),
                    Err(error) => body.child(reason(error)),
                };
                body.child(note(BACKUPS_NOTE))
            }
            Self::Pending(pending, backup) => {
                let cleanup = pending.extra_page();
                let draft = &pending.draft;
                let removals = pending.removals();
                let body = body
                    .when(cleanup, |body| {
                        body.child(
                            "This uses the layout you applied, keeping your changes. The apps stay installed.",
                        )
                    })
                    .child(backup.clone())
                    .child(counts(draft))
                    .when(!removals.is_empty(), |body| {
                        body.child(
                            div()
                                .id("restore-removals")
                                .debug_selector(|| "restore-removals".into())
                                .flex_none()
                                .max_h(px(72.))
                                .overflow_y_scroll()
                                .font_weight(FontWeight::SEMIBOLD)
                                .child(format!(
                                    "Remove from Home Screen · {}",
                                    removals.join(", ")
                                )),
                        )
                    })
                    .child(disclosure("layout", full_layout, cx))
                    .when(full_layout, |body| {
                        body.child(contents(draft, Vec::new()).flex_initial())
                    })
                    .child(note(
                        "The current layout is backed up first. iOS may close gaps or reset widgets.",
                    ));
                body.child(
                    buttons()
                        .child(
                            button("cancel-send", "Cancel")
                                .on_click(cx.listener(|e, _, w, cx| e.close_panel(w, cx))),
                        )
                        .child(
                            accent(button(
                                "send-test",
                                if cleanup {
                                    "Confirm removal from Home Screen"
                                } else {
                                    "Restore"
                                },
                            ))
                            .on_click(cx.listener(
                                |e, event: &gpui::ClickEvent, w, cx| {
                                    if board::deliberate(event) {
                                        e.confirm_device(w, cx);
                                    }
                                },
                            )),
                        ),
                )
            }
            // One screen per outcome, each with its next step.
            Self::Result(report, check) => {
                let (mut lines, next) = match outcome(report) {
                    // A verified result is shown only when it could not be saved.
                    Outcome::Finished | Outcome::Unsaved => {
                        (Vec::new(), buttons().child(load("Load iPhone Layout")))
                    }
                    Outcome::Different(line) => (
                        vec![line, "Your previous layout is in Backups.".into()],
                        buttons().child(backups()).child(load("Load iPhone Layout")),
                    ),
                    Outcome::Unknown(reason) => (
                        vec![
                            reason,
                            "Check the iPhone. Nothing is retried automatically.".into(),
                        ],
                        buttons().child(backups()).child(
                            if matches!(*check, Some(DIFFERS | UNSEEN)) {
                                load("Load iPhone Layout")
                            } else {
                                accent(button("check-iphone-again", "Check Again"))
                                    .on_click(cx.listener(|e, _, w, cx| e.check_again(w, cx)))
                            },
                        ),
                    ),
                };
                lines.extend(check.map(String::from));
                if report.recording_error.is_some() {
                    lines.push("The result couldn't be saved on this Mac.".into());
                }
                body.children(lines).child(next)
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use homefolio::recovery::{fixture, swap};
    use std::time::Duration;

    fn phone() -> Draft {
        let mut source = fixture();
        source.as_dictionary_mut().unwrap()["iconState"]
            .as_array_mut()
            .unwrap()[1]
            .as_array_mut()
            .unwrap()[0]
            .as_dictionary_mut()
            .unwrap()
            .remove("opaque");
        Draft::new(Snapshot::parse(source).unwrap())
    }

    // A backup of the fixture layout saved `hours` ago, beside the layout that was sent when
    // `sent`.
    fn backup(root: &Path, device: &str, hours: u64, sent: bool) -> PathBuf {
        let dir = new_directory(root).unwrap();
        let read = Reading {
            device: device.into(),
            source: fixture(),
            inspected: false,
        };
        let path = dir.join("before.plist");
        read.save(&path).unwrap();
        if sent {
            read.save(&dir.join("approved.plist")).unwrap();
        }
        let then = SystemTime::now() - Duration::from_secs(hours * 3600);
        let file = fs::File::options().write(true).open(&path).unwrap();
        file.set_modified(then).unwrap();
        path
    }

    #[test]
    fn ages_read_like_a_person_says_them() {
        const HOUR: u64 = 3600;
        const DAY: u64 = 24 * HOUR;
        let now = SystemTime::UNIX_EPOCH + Duration::from_secs(400 * DAY);
        for (seconds, text) in [
            (0, "Just now"),
            (59, "Just now"),
            (60, "1 minute ago"),
            (5 * 60, "5 minutes ago"),
            (HOUR - 1, "59 minutes ago"),
            (HOUR, "1 hour ago"),
            (3 * HOUR, "3 hours ago"),
            (DAY - 1, "23 hours ago"),
            (DAY, "Yesterday"),
            (2 * DAY - 1, "Yesterday"),
            (2 * DAY, "2 days ago"),
            (12 * DAY, "12 days ago"),
            (60 * DAY - 1, "59 days ago"),
            (60 * DAY, "2 months ago"),
            (200 * DAY, "6 months ago"),
        ] {
            assert_eq!(age(now, now - Duration::from_secs(seconds)), text);
        }
        // A file dated after now, as when the clock was set back.
        assert_eq!(age(now, now + Duration::from_secs(HOUR)), "Just now");
    }

    #[test]
    fn backups_list_newest_first_with_their_kind() {
        let home = tempfile::tempdir().unwrap();
        let root = home.path().join("Recovery");
        let by_hand = backup(&root, "test", 72, false);
        let before_change = backup(&root, "test", 2, true);
        let rows = copies(&root).unwrap();
        assert_eq!(rows.len(), 2);
        assert_eq!(rows[0].path, before_change);
        assert!(rows[0].before_change);
        assert_eq!(rows[1].path, by_hand);
        assert!(!rows[1].before_change);
        let now = SystemTime::now();
        assert_eq!(rows[0].label(now), "2 hours ago · Before a change");
        assert_eq!(rows[1].label(now), "3 days ago · Saved by hand");
        // A file with no date still says what it is.
        let undated = Backup {
            modified: None,
            ..rows[1].clone()
        };
        assert_eq!(undated.label(now), "Saved by hand");
    }

    #[cfg(debug_assertions)]
    #[test]
    fn the_backups_window_selects_a_row_and_discloses_its_layout() {
        let mut app = gpui::TestAppContext::single();
        let (editor, cx) = app.add_window_view(Editor::new);
        let draw = |cx: &mut gpui::VisualTestContext| {
            cx.run_until_parked();
            cx.update(|w, app| w.draw(app).clear(app));
        };
        // Never `backup-iphone` or `review-iphone-restore`: those start a USB job.
        let click = |cx: &mut gpui::VisualTestContext, id: &'static str| {
            let target = cx
                .debug_bounds(id)
                .unwrap_or_else(|| panic!("missing {id}"));
            cx.simulate_click(target.center(), Default::default());
            draw(cx);
        };
        let selected = |cx: &mut gpui::VisualTestContext| {
            editor.read_with(cx, |e, _| match &e.device_panel {
                Some(Panel::Copies {
                    index,
                    layout: Ok(_),
                    ..
                }) => *index,
                _ => panic!("expected a valid backup"),
            })
        };
        // Listing reads this Mac's folder only. The fixture phone is never contacted.
        editor.update_in(cx, |e, w, cx| {
            e.connection.connect_fixture();
            e.open_backups(w, cx);
        });
        draw(cx);
        assert!(cx.debug_bounds("no-backups").is_some());
        assert!(cx.debug_bounds("backup-iphone").is_some());
        assert!(cx.debug_bounds("backup-0").is_none());
        assert!(cx.debug_bounds("review-iphone-restore").is_none());
        assert!(cx.debug_bounds("show-layout").is_none());
        cx.simulate_keystrokes("escape");
        editor.update_in(cx, |e, w, cx| {
            assert!(e.device_panel.is_none());
            let root = e.data_dir().join("Recovery");
            let id = usb::DeviceKey::fixture().recovery_id("Test iPhone");
            backup(&root, &id, 72, false);
            backup(&root, &id, 2, true);
            e.open_backups(w, cx);
        });
        draw(cx);
        assert!(cx.debug_bounds("no-backups").is_none());
        assert!(cx.debug_bounds("backup-0").is_some());
        assert!(cx.debug_bounds("backup-1").is_some());
        assert!(cx.debug_bounds("backup-2").is_none());
        assert!(cx.debug_bounds("review-iphone-restore").is_some());
        assert!(cx.debug_bounds("review-extra-page").is_none());
        assert!(cx.debug_bounds("close-panel").is_some());
        // The newest is selected. Its layout is one click away.
        assert_eq!(selected(cx), 0);
        assert!(cx.debug_bounds("layout-reference").is_none());
        click(cx, "backup-1");
        assert_eq!(selected(cx), 1);
        click(cx, "show-layout");
        assert!(cx.debug_bounds("layout-reference").is_some());
        // It stays open from one backup to the next, and the buttons stay in the window.
        click(cx, "backup-0");
        assert_eq!(selected(cx), 0);
        assert!(cx.debug_bounds("layout-reference").is_some());
        let restore = cx.debug_bounds("review-iphone-restore").unwrap();
        let sheet = cx.debug_bounds("sheet").unwrap();
        assert!(restore.bottom() <= sheet.bottom() && restore.right() <= sheet.right());
        cx.simulate_keystrokes("escape");
        assert!(editor.read_with(cx, |e, _| e.device_panel.is_none()));
    }

    #[test]
    fn recovery_is_private_exclusive_and_reopens_only_originals_after_relaunch() {
        use std::os::unix::fs::PermissionsExt;
        let home = tempfile::tempdir().unwrap();
        let root = home.path().join("Recovery");
        let dir = new_directory(&root).unwrap();
        let lock = device_lock(&root).unwrap();
        assert!(device_lock(&root).is_err());
        drop(lock);
        assert!(device_lock(&root).is_ok());
        let read = Reading {
            device: "test".into(),
            source: fixture(),
            inspected: false,
        };
        let original = dir.join("before.plist");
        read.save(&original).unwrap();
        read.save(&dir.join("approved.plist")).unwrap();
        read.save(&dir.join("observed.plist")).unwrap();
        for path in [&root, &dir, &original] {
            assert_eq!(path.metadata().unwrap().permissions().mode() & 0o077, 0);
        }
        let files = copies(&root).unwrap();
        assert_eq!(files.len(), 1);
        assert_eq!(files[0].path, original);
        assert!(files[0].before_change);
        assert!(matches!(
            selected_copy(files.clone(), 0, "test"),
            Panel::Copies { layout: Ok(_), .. }
        ));
        assert!(matches!(
            selected_copy(files, 0, "other"),
            Panel::Copies { layout: Err(_), .. }
        ));
    }

    #[test]
    fn review_stops_when_the_device_or_draft_changes() {
        let mut draft = phone();
        assert!(Pending::new("test".into(), draft.clone()).is_err());
        swap(&mut draft).unwrap();
        let pending = Pending::new("test".into(), draft.clone()).unwrap();
        assert!(pending.check("test", &draft).is_ok());
        assert!(pending.check("other", &draft).is_err());
        assert!(draft.undo() && draft.redo());
        assert!(pending.check("test", &draft).is_err());
    }

    #[test]
    fn extra_page_review_keeps_the_approved_edit_and_rejects_later_phone_changes() {
        let home = tempfile::tempdir().unwrap();
        let mut source = fixture();
        // The inferred Library panel can omit an app that returned on the phone.
        source.as_dictionary_mut().unwrap()["inventory"]
            .as_array_mut()
            .unwrap()
            .last_mut()
            .unwrap()
            .as_dictionary_mut()
            .unwrap()
            .insert(
                "SBAppTags".into(),
                plist::Value::Array(vec!["hidden".into()]),
            );
        let original = Reading {
            device: "test".into(),
            source,
            inspected: false,
        };
        let path = home.path().join("before.plist");
        original.save(&path).unwrap();
        let mut edited = Draft::new(Snapshot::parse(original.source.clone()).unwrap());
        swap(&mut edited).unwrap();
        let approved = Reading {
            source: edited.materialize(),
            ..original.clone()
        };
        approved
            .save(&path.with_file_name("approved.plist"))
            .unwrap();
        let mut actual = approved.clone();
        actual.source.as_dictionary_mut().unwrap()["iconState"]
            .as_array_mut()
            .unwrap()
            .push(plist::Value::Array(vec![
                plist::Dictionary::from_iter([
                    ("displayIdentifier", "example.unplaced"),
                    ("displayName", "Extra"),
                ])
                .into(),
            ]));
        actual.save(&path.with_file_name("observed.plist")).unwrap();
        let row = Backup {
            path: path.clone(),
            modified: None,
            before_change: true,
        };
        let panel = selected_copy(vec![row], 0, "test");
        assert!(matches!(panel, Panel::Copies { extra: Some(_), .. }));
        let pending = Pending::cleanup(actual.clone(), &path).unwrap();
        assert_eq!(pending.removals(), ["Extra"]);
        let review = pending.check("test", &edited).unwrap();
        assert_eq!(review.approved().source, approved.source);
        assert_ne!(review.approved().source, original.source);
        actual.source.as_dictionary_mut().unwrap()["iconState"]
            .as_array_mut()
            .unwrap()[0]
            .as_array_mut()
            .unwrap()
            .swap(0, 1);
        assert!(Pending::cleanup(actual, &path).is_err());
    }

    #[test]
    fn review_lists_home_screen_removals_for_apply_and_restore() {
        let mut draft = phone();
        let app = draft.layout()[&List::Page(0)][0];
        draft
            .move_item(
                app,
                Position {
                    list: List::Library,
                    index: 0,
                },
            )
            .unwrap();
        let pending = Pending::new("test".into(), draft.clone()).unwrap();
        assert_eq!(pending.removals(), ["Clock"]);
        let mut restored = phone();
        let library_app = restored.layout()[&List::Library][0];
        restored
            .move_item(
                library_app,
                Position {
                    list: List::Page(0),
                    index: 2,
                },
            )
            .unwrap();
        let pending = Pending {
            before: Reading {
                device: "test".into(),
                source: restored.materialize(),
                inspected: false,
            },
            draft: phone(),
            restore: Some("example.plist".into()),
        };
        assert_eq!(pending.removals(), ["example.unplaced"]);
    }

    #[test]
    fn a_report_finishes_only_when_verified_and_saved() {
        let approved = Reading {
            device: "test".into(),
            source: fixture(),
            inspected: true,
        };
        let report = |status, recording_error| Report {
            status,
            approved: approved.clone(),
            observed: Some(approved.clone()),
            recording_error,
            pins: Default::default(),
            unseen: false,
        };
        assert_eq!(outcome(&report(Status::Verified, None)), Outcome::Finished);
        assert_eq!(
            outcome(&report(Status::Verified, Some("Cannot write"))),
            Outcome::Unsaved
        );
        assert_eq!(
            outcome(&report(Status::Different("widget selection"), None)),
            Outcome::Different(
                "A widget lost its settings. Check your widgets on the iPhone.".into()
            )
        );
        assert_eq!(
            outcome(&report(Status::Different("iconState"), None)),
            Outcome::Different("iOS arranged some icons differently.".into())
        );
        assert_eq!(
            outcome(&report(Status::Unknown("Send timed out"), None)),
            Outcome::Unknown("Send timed out".into())
        );
        // iOS put the apps that were off the Home Screen on a page of their own.
        let mut extra = report(Status::Different("iconState"), None);
        let actual = extra.observed.as_mut().unwrap();
        actual.source.as_dictionary_mut().unwrap()["iconState"]
            .as_array_mut()
            .unwrap()
            .push(plist::Value::Array(vec![
                plist::Dictionary::from_iter([
                    ("displayIdentifier", "example.unplaced"),
                    ("displayName", "Extra"),
                ])
                .into(),
            ]));
        let Outcome::Different(line) = outcome(&extra) else {
            panic!("expected a difference");
        };
        assert!(line.starts_with("Extra page "), "{line}");

        // Check Again: a fresh read that matches what was sent is the verified result.
        let unknown = || Box::new(report(Status::Unknown("Send timed out"), None));
        let Panel::Result(checked, None) = recheck(unknown(), Ok(approved.clone())) else {
            panic!("expected a result without a note");
        };
        assert_eq!(outcome(&checked), Outcome::Finished);
        // A write that changed no icon reads the same whether or not it landed.
        let mut gaps = unknown();
        gaps.unseen = true;
        let Panel::Result(checked, Some(said)) = recheck(gaps, Ok(approved.clone())) else {
            panic!("expected a result with a note");
        };
        assert_eq!(said, UNSEEN);
        assert_eq!(outcome(&checked), Outcome::Unknown("Send timed out".into()));
        // Another layout or a failed read leaves it unconfirmed, with one more line.
        let other = extra.observed.take().unwrap();
        for (read, note) in [(Ok(other), DIFFERS), (Err("Disconnected"), "Disconnected")] {
            let Panel::Result(checked, Some(said)) = recheck(unknown(), read) else {
                panic!("expected a result with a note");
            };
            assert_eq!(said, note);
            assert_eq!(outcome(&checked), Outcome::Unknown("Send timed out".into()));
        }
    }

    #[test]
    fn a_stop_says_why_and_offers_a_read_only_when_the_phone_changed() {
        // The draft equals the phone: the only "change" could be a gap iOS cannot keep.
        let unchanged = Pending::new("test".into(), phone()).err().unwrap();
        assert_eq!(
            reason(unchanged),
            "iOS can't keep a gap before a folder or a widget."
        );
        // A gap before an app is a change to send.
        let mut gapped = phone();
        let list = List::Page(0);
        let notes = gapped.layout()[&list][1];
        gapped
            .move_item(notes, homefolio::Position { list, index: 3 })
            .unwrap();
        assert_eq!(gapped.materialize(), *gapped.snapshot().source());
        assert!(Pending::new("test".into(), gapped).is_ok());
        assert!(!stale(unchanged));
        assert_eq!(
            reason("Nonempty shelf"),
            "Move everything off the shelf first."
        );
        assert!(!stale("Nonempty shelf"));
        assert_eq!(
            reason("Device"),
            "The connected iPhone or its iOS version changed."
        );
        for field in ["iconState", "widget selection", "metrics", "inventory"] {
            assert_eq!(reason(field), "The iPhone changed since it was read.");
            assert!(stale(field));
        }
        assert!(stale("Device"));
        assert_eq!(reason("Send failed"), "Send failed");
        // A backup that cannot be used says so in this screen's words.
        let home = tempfile::tempdir().unwrap();
        let path = backup(&home.path().join("Recovery"), "test", 1, false);
        assert_eq!(
            reason(load(&path, "other").unwrap_err()),
            "This backup is from another iPhone or iOS version."
        );
        fs::write(&path, "damaged").unwrap();
        assert_eq!(
            reason(load(&path, "test").unwrap_err()),
            "This backup can't be read."
        );
    }

    #[cfg(debug_assertions)]
    #[test]
    fn the_restore_confirmation_is_a_dialog_that_escape_closes() {
        let mut app = gpui::TestAppContext::single();
        let (editor, cx) = app.add_window_view(Editor::new);
        cx.simulate_resize(gpui::size(px(610.), px(650.)));
        let draw = |cx: &mut gpui::VisualTestContext| {
            cx.run_until_parked();
            cx.update(|w, app| w.draw(app).clear(app));
        };
        // Never `send-test`: that starts a USB job.
        let click = |cx: &mut gpui::VisualTestContext, id: &'static str| {
            let target = cx
                .debug_bounds(id)
                .unwrap_or_else(|| panic!("missing {id}"));
            cx.simulate_click(target.center(), Default::default());
            draw(cx);
        };
        // The state a checked Restore… leaves. No phone has been read, so nothing here can
        // start a job.
        let show = |cx: &mut gpui::VisualTestContext, pending: Pending| {
            editor.update_in(cx, |e, w, cx| {
                assert!(e.connection.selected().is_none());
                e.full_layout = false;
                e.device_panel = Some(Panel::Pending(
                    Box::new(pending),
                    "2 hours ago · Before a change".into(),
                ));
                w.focus(&e.review_focus, cx);
                cx.notify();
            });
            draw(cx);
        };
        // A multi-page backup, and a phone that has changed its dock since.
        let source =
            plist::Value::from_reader_xml(&include_bytes!("../../tests/fixtures/phone.plist")[..])
                .unwrap();
        let saved = Draft::new(Snapshot::parse(source).unwrap());
        let mut draft = saved.clone();
        draft
            .move_item(
                draft.layout()[&List::Dock][0],
                Position {
                    list: List::Dock,
                    index: 1,
                },
            )
            .unwrap();
        editor.update_in(cx, |e, w, cx| e.install(draft.clone(), w, cx));
        let pending = |restore: &str| Pending {
            before: Reading {
                device: "test".into(),
                source: draft.materialize(),
                inspected: false,
            },
            draft: saved.clone(),
            restore: Some(restore.into()),
        };
        show(cx, pending("example/before.plist"));
        let title = |cx: &mut gpui::VisualTestContext| {
            editor.read_with(cx, |e, _| e.device_panel.as_ref().unwrap().title())
        };
        assert_eq!(title(cx), "Restore this backup?");
        // A dialog with its own buttons, the main one last.
        let sheet = cx.debug_bounds("sheet").unwrap();
        assert!(sheet.size.width <= px(520.) && sheet.size.height < px(300.));
        assert!(cx.debug_bounds("close-panel").is_none());
        let cancel = cx.debug_bounds("cancel-send").unwrap();
        let confirm = cx.debug_bounds("send-test").unwrap();
        assert!(cancel.right() <= confirm.left() && cancel.top() == confirm.top());
        assert!(sheet.right() - confirm.right() <= px(24.));
        // Nothing leaves the Home Screen here, and the layout is one click away.
        assert!(cx.debug_bounds("restore-removals").is_none());
        assert!(cx.debug_bounds("layout-reference").is_none());
        click(cx, "show-layout");
        assert!(cx.debug_bounds("layout-reference").is_some());
        let confirm = cx.debug_bounds("send-test").unwrap();
        assert!(confirm.bottom() <= px(650.) && confirm.right() <= px(610.));
        // No phone has been read, so there is no list to go back to: Esc and Cancel close it,
        // with the draft as it was and nothing saved.
        cx.simulate_keystrokes("escape");
        editor.read_with(cx, |e, _| {
            assert!(e.device_panel.is_none());
            assert_eq!(e.draft.preview().len(), 2);
            assert!(!e.data_dir().join("Recovery").exists());
        });
        show(cx, pending("example/approved.plist"));
        assert_eq!(title(cx), "Return the extra icons to App Library?");
        let confirm = cx.debug_bounds("send-test").unwrap();
        assert!(confirm.right() <= px(610.));
        click(cx, "cancel-send");
        assert!(editor.read_with(cx, |e, _| e.device_panel.is_none()));

        // A backup made before an app came out of the App Library removes it again.
        let mut current = phone();
        let app = current.layout()[&List::Library][0];
        current
            .move_item(
                app,
                Position {
                    list: List::Page(0),
                    index: 2,
                },
            )
            .unwrap();
        show(
            cx,
            Pending {
                before: Reading {
                    device: "test".into(),
                    source: current.materialize(),
                    inspected: false,
                },
                draft: phone(),
                restore: Some("example/before.plist".into()),
            },
        );
        assert!(cx.debug_bounds("restore-removals").is_some());
        assert!(cx.debug_bounds("send-test").is_some());
    }

    #[cfg(debug_assertions)]
    #[test]
    fn a_restore_takes_a_deliberate_press_and_cancelling_returns_to_backups() {
        let mut app = gpui::TestAppContext::single();
        let (editor, cx) = app.add_window_view(Editor::new);
        let draw = |cx: &mut gpui::VisualTestContext| {
            cx.run_until_parked();
            cx.update(|w, app| w.draw(app).clear(app));
        };
        // The state a checked Restore… leaves. The backup is of a phone other than the one
        // read, so a press on Restore stops at the device check, before any job.
        let confirm = |cx: &mut gpui::VisualTestContext| {
            editor.update_in(cx, |e, w, cx| {
                e.connection.connect_fixture();
                e.device_panel = Some(Panel::Pending(
                    Box::new(Pending {
                        before: Reading {
                            device: "test".into(),
                            source: fixture(),
                            inspected: false,
                        },
                        draft: phone(),
                        restore: Some("example/before.plist".into()),
                    }),
                    "2 hours ago · Before a change".into(),
                ));
                w.focus(&e.review_focus, cx);
                cx.notify();
            });
            draw(cx);
        };
        // GPUI presses a focused button when the key is released.
        let press = |cx: &mut gpui::VisualTestContext, key: &'static str| {
            cx.simulate_keystrokes(key);
            cx.simulate_event(gpui::KeyUpEvent {
                keystroke: gpui::Keystroke::parse(key).unwrap(),
            });
            draw(cx);
        };
        let backups = |cx: &mut gpui::VisualTestContext| {
            assert!(cx.debug_bounds("no-backups").is_some());
            editor.read_with(cx, |e, _| {
                assert!(matches!(e.device_panel, Some(Panel::Copies { .. })));
            });
        };
        // Tab goes to Show layout, Cancel, then Restore. Return there is not a press. Space is.
        confirm(cx);
        cx.simulate_keystrokes("tab tab tab");
        press(cx, "enter");
        editor.read_with(cx, |e, _| {
            assert!(matches!(e.device_panel, Some(Panel::Pending(..))));
        });
        press(cx, "space");
        editor.read_with(cx, |e, _| {
            assert!(matches!(
                e.device_panel,
                Some(Panel::Stopped("Nothing was sent", "Device"))
            ));
        });
        // Closing a stop closes it.
        let close = cx.debug_bounds("close-stopped").expect("Close");
        cx.simulate_click(close.center(), Default::default());
        assert!(editor.read_with(cx, |e, _| e.device_panel.is_none()));
        // Esc and Cancel go from the confirmation back to the list it came from. Esc there
        // closes Backups.
        confirm(cx);
        cx.simulate_keystrokes("escape");
        draw(cx);
        backups(cx);
        confirm(cx);
        let cancel = cx.debug_bounds("cancel-send").expect("Cancel");
        cx.simulate_click(cancel.center(), Default::default());
        draw(cx);
        backups(cx);
        cx.simulate_keystrokes("escape");
        assert!(editor.read_with(cx, |e, _| e.device_panel.is_none()));
    }

    #[test]
    fn a_stop_is_headed_by_what_did_not_happen() {
        let mut app = gpui::TestAppContext::single();
        let (editor, cx) = app.add_window_view(Editor::new);
        let title = |cx: &mut gpui::VisualTestContext| {
            editor.read_with(cx, |e, _| e.device_panel.as_ref().unwrap().title())
        };
        // Apply, Restore and the restore check stop before anything is sent.
        editor.update_in(cx, |e, w, cx| {
            e.connection.connect_fixture();
            e.finish_device(Err("Send failed"), "iPhone updated", w, cx);
        });
        assert_eq!(title(cx), "Nothing was sent");
        // Back Up Now saves what a read returns and selects it, or says it saved nothing.
        let home = tempfile::tempdir().unwrap();
        let root = home.path().join("Recovery");
        let failed = back_up(Err("USB connection lost"), &root);
        assert!(matches!(failed, Panel::Stopped(_, "USB connection lost")));
        assert_eq!(failed.title(), "Backup not saved");
        assert!(!root.exists());
        let read = Reading {
            device: "test".into(),
            source: fixture(),
            inspected: false,
        };
        let Panel::Copies {
            paths,
            index: 0,
            layout: Ok(_),
            ..
        } = back_up(Ok(read), &root)
        else {
            panic!("expected the new backup, selected");
        };
        assert_eq!(paths.len(), 1);
        // A backups folder that cannot be listed.
        editor.update_in(cx, |e, w, cx| {
            e.device_panel = None;
            fs::create_dir_all(e.data_dir()).unwrap();
            fs::write(e.data_dir().join("Recovery"), "").unwrap();
            e.open_backups(w, cx);
        });
        assert_eq!(title(cx), "Can't open Backups");
        // Every stop is the same screen.
        cx.run_until_parked();
        cx.update(|w, app| w.draw(app).clear(app));
        assert!(cx.debug_bounds("nothing-sent").is_some());
        assert!(cx.debug_bounds("close-stopped").is_some());
    }
}
