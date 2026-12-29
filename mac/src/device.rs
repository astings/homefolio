use super::*;
use board::{button, row};
use gpui::{Div, FontWeight, Role, div};
#[cfg(any(debug_assertions, test))]
use homefolio::recovery::Review;
use homefolio::{
    Snapshot,
    recovery::{ExtraPage, Reading, Report, Status, extra_page, load},
    usb,
};
use std::{
    fs,
    path::{Path, PathBuf},
};

type Check<T> = Result<T, &'static str>;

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
        if source == draft.materialize() {
            return Err("No change to send. USB records icon order but omits empty cells.");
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

    #[cfg(any(debug_assertions, test))]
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
    Working,
    Stopped(&'static str),
    Copies {
        paths: Vec<PathBuf>,
        index: usize,
        layout: Check<Box<Draft>>,
        extra: Option<ExtraPage>,
    },
    Pending(Box<Pending>),
    Result(Box<Report>, Option<&'static str>),
}

fn copies(root: &Path) -> Check<Vec<PathBuf>> {
    let entries = match fs::read_dir(root) {
        Ok(entries) => entries,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(_) => return Err("Cannot open recovery folder."),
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
            files.push((meta.modified().ok(), path));
        }
    }
    files.sort();
    Ok(files.into_iter().rev().map(|(_, path)| path).collect())
}

fn selected_copy(paths: Vec<PathBuf>, index: usize, device: &str) -> Panel {
    let layout = paths
        .get(index)
        .ok_or("No recovery copies on this Mac yet.")
        .and_then(|path| load(path, device))
        .and_then(|source| Snapshot::parse(source).map_err(|_| "Cannot open the layout."))
        .map(|snapshot| Box::new(Draft::new(snapshot)));
    let extra = paths
        .get(index)
        .filter(|_| layout.is_ok() && cfg!(debug_assertions))
        .and_then(|path| {
            let approved = load(&path.with_file_name("approved.plist"), device).ok()?;
            let observed = load(&path.with_file_name("observed.plist"), device).ok()?;
            extra_page(&approved, &observed)
        });
    Panel::Copies {
        paths,
        index,
        layout,
        extra,
    }
}

fn new_directory(root: &Path) -> Check<PathBuf> {
    recovery::copies_dir(root).map_err(|_| "Cannot create the recovery folder.")
}

#[cfg(any(debug_assertions, test))]
fn device_lock(root: &Path) -> Check<fs::File> {
    let lock = fs::File::open(root).map_err(|_| "Cannot lock recovery folder.")?;
    lock.try_lock()
        .map_err(|_| "Another test is in progress.")?;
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

fn reason(message: &'static str) -> &'static str {
    match message {
        "Nonempty shelf" => "Move every item off the shelf before applying or restoring.",
        "Device" => "The connected phone or iOS build changed.",
        "iconState" | "widget selection" | "metrics" | "inventory" | "Metadata" => {
            "The phone changed since review. Read it again."
        }
        _ => message,
    }
}

impl Editor {
    pub(super) fn open_device(&mut self, apply: bool, w: &mut Window, cx: &mut Context<Self>) {
        let Some((key, label)) = self.connection.selected() else {
            return;
        };
        if self.connection.busy() {
            return;
        }
        let id = key.recovery_id(label);
        let panel = if apply {
            Pending::new(id, self.draft.clone()).map(|p| Panel::Pending(Box::new(p)))
        } else {
            copies(&self.data_dir().join("Recovery")).map(|files| selected_copy(files, 0, &id))
        };
        self.confirm_reset = false;
        self.device_panel = Some(panel.unwrap_or_else(Panel::Stopped));
        w.focus(&self.review_focus, cx);
        cx.notify();
    }

    fn run_device(
        &mut self,
        w: &mut Window,
        cx: &mut Context<Self>,
        job: impl FnOnce(usb::DeviceKey, String, PathBuf) -> Check<Panel> + Send + 'static,
    ) {
        let Some((key, label)) = self.connection.selected().cloned() else {
            return;
        };
        if self.connection.busy() || matches!(self.device_panel, Some(Panel::Working)) {
            return;
        }
        let root = self.data_dir().join("Recovery");
        // A comparison made before this job no longer holds.
        self.status.clear();
        self.device_panel = Some(Panel::Working);
        w.focus(&self.review_focus, cx);
        cx.notify();
        cx.spawn(async move |this, cx| {
            let result = cx
                .background_executor()
                .spawn(async move { job(key, label, root) })
                .await;
            let _ = this.update(cx, |e, cx| {
                e.device_panel = Some(result.unwrap_or_else(Panel::Stopped));
                cx.notify();
            });
        })
        .detach();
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
        let path = paths[*index].clone();
        let target = saved.snapshot().source().clone();
        let parked = !self.draft.shelf().is_empty();
        self.run_device(w, cx, move |key, label, _| {
            let read = usb::recovery_read(&key, &label)?;
            if load(&path, &read.device)? != target {
                return Err("The selected copy changed. Open Recovery again.");
            }
            if !cleanup && read.source == target {
                return Err("USB records already match this copy. No restore is needed.");
            }
            if !cfg!(debug_assertions) {
                return Err("USB records differ. This build is read-only.");
            }
            if parked {
                return Err("Nonempty shelf");
            }
            if cleanup {
                return Pending::cleanup(read, &path).map(|p| Panel::Pending(Box::new(p)));
            }
            let draft = read.restore(&path)?;
            if draft.materialize() != target {
                return Err("The recovery copy changed.");
            }
            Ok(Panel::Pending(Box::new(Pending {
                before: read,
                draft,
                restore: Some(path),
            })))
        });
    }

    #[cfg(debug_assertions)]
    fn confirm_device(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        let Some((key, label)) = self.connection.selected() else {
            return;
        };
        if self.connection.busy() {
            return;
        }
        let panel = self.device_panel.take();
        let Some(Panel::Pending(pending)) = panel else {
            self.device_panel = panel;
            return;
        };
        let review = match pending.check(&key.recovery_id(label), &self.draft) {
            Ok(review) => review,
            Err(error) => {
                self.device_panel = Some(Panel::Stopped(error));
                cx.notify();
                return;
            }
        };
        self.run_device(w, cx, move |key, _, root| {
            let dir = new_directory(&root)?;
            let _lock = device_lock(&root)?;
            let result = usb::apply_test(&key, review, &pending.draft, &dir)?;
            Ok(Panel::Result(Box::new(result), None))
        });
    }
}

fn contents(draft: &Draft, removals: Vec<String>) -> impl IntoElement {
    div()
        .id("layout-reference")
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
    pub(super) fn render(&self, cx: &mut Context<Editor>) -> Div {
        let body = div()
            .flex()
            .flex_col()
            .p_5()
            .gap_3()
            .w_full()
            .flex_1()
            .min_h_0();
        let heading = div().text_size(px(17.)).font_weight(FontWeight::SEMIBOLD);
        let recovery = || button("view-backups", "Recovery…");
        match self {
            Self::Working => body.child(heading.child("Checking iPhone…"))
                .child("Keep the phone unlocked and connected. Wait for the result before closing Homefolio."),
            Self::Stopped(why) => body
                .child(heading.child("Nothing sent to iPhone"))
                .child(div().id("apply-blocked").role(Role::Status).child(reason(why)))
                .child(row().child(recovery().on_click(cx.listener(|e, _, w, cx| e.open_device(false, w, cx))))),
            Self::Copies { paths, index, layout, extra } => {
                let body = body.child(heading.child("Layout recovery"))
                    .child("Save the phone’s current USB records on this Mac. Copies include your app inventory and layout, stored locally without encryption. Spacing, hidden pages and widget settings may be missing.")
                    .child(row().gap_2()
                        .child(button("backup-iphone", "Save phone layout").on_click(cx.listener(|e, _, w, cx| {
                            e.run_device(w, cx, |key, label, root| {
                                let read = usb::recovery_read(&key, &label)?;
                                let dir = new_directory(&root)?;
                                let path = dir.join("before.plist");
                                read.save(&path)?;
                                let files = copies(&root)?;
                                let index = files.iter().position(|p| *p == path).ok_or("Cannot find the new copy.")?;
                                Ok(selected_copy(files, index, &read.device))
                            });
                        })))
                        .when(layout.is_ok(), |r| r.child(button("review-iphone-restore", "Review Restore…")
                            .on_click(cx.listener(|e, _, w, cx| e.review_restore(false, w, cx))))))
                    .when_some(*extra, |body, delta| body
                        .child(extra_message(delta))
                        .child(row().child(board::accent(button("review-extra-page", "Review extra page…"))
                            .on_click(cx.listener(|e, _, w, cx| e.review_restore(true, w, cx))))));
                let i = *index;
                let body = body.when(!paths.is_empty(), |body| body.child(row().gap_2()
                    .child(format!("Copy {} of {} · newest first", i + 1, paths.len()))
                    .when(i > 0, |r| r.child(button("newer-copy", "Newer").on_click(cx.listener(move |e, _, w, cx| e.select_copy(i - 1, w, cx)))))
                    .when(i + 1 < paths.len(), |r| r.child(button("older-copy", "Older").on_click(cx.listener(move |e, _, w, cx| e.select_copy(i + 1, w, cx)))))));
                match layout {
                    Ok(draft) => body.child(if extra.is_some() {
                        "Review extra page keeps your approved edits. Review Restore returns to the earlier layout below."
                    } else {
                        "Verified local copy · Choose Review Restore to compare this copy with the phone."
                    }).child(contents(draft, Vec::new())),
                    Err(error) => body.child(*error),
                }
            }
            Self::Pending(pending) => {
                let restore = pending.restore.is_some();
                let cleanup = pending.restore.as_ref().is_some_and(|p| p.ends_with("approved.plist"));
                let title = if cleanup { "Return the extra icons to App Library?" } else if restore { "Restore this Home Screen?" } else { "Apply this Home Screen?" };
                let draft = &pending.draft;
                let pages = draft.layout().keys().filter(|l| matches!(l, List::Page(_))).count();
                let folders = draft.layout().keys().filter(|l| matches!(l, List::Folder(_, 0))).count();
                let widgets = draft.layout().values().flatten().filter(|&&id| draft.snapshot().widget(id)).count();
                let body = body.child(heading.child(title))
                    .when(cleanup, |b| b.child("This uses the layout you approved, keeping your edits. The apps stay installed."))
                    .child(format!("{pages} pages   ·   {folders} folders   ·   {widgets} widgets"))
                    .child("Homefolio will back up the current layout and send the full Home Screen once. iOS may close gaps, rearrange apps or reset widgets. Restore is experimental.")
                    .child(contents(draft, pending.removals()));
                #[cfg(debug_assertions)]
                let body = body.child(row().w_full().justify_end().gap_2()
                    .child(button("cancel-send", "Cancel").on_click(cx.listener(|e, _, w, cx| e.close_panel(w, cx))))
                    .child(board::accent(button("send-test", if cleanup { "Confirm removal from Home Screen" } else if restore { "Confirm Restore to iPhone" } else { "Confirm Apply to iPhone" }))
                        .on_click(cx.listener(|e, event: &gpui::ClickEvent, w, cx| {
                            if event.click_count() <= 1 { e.confirm_device(w, cx); }
                        }))));
                body
            }
            Self::Result(report, check) => {
                let status = match report.status {
                    Status::Verified => "USB records match the approved layout".to_string(),
                    Status::Different("widget selection") => "A widget selection is missing from the USB records. Check your widgets.".to_string(),
                    Status::Different(field) => report.observed.as_ref()
                        .and_then(|actual| extra_page(&report.approved.source, &actual.source))
                        .map(extra_message)
                        .unwrap_or_else(|| format!("Read-back differs in {field}")),
                    Status::Unknown(reason) => format!("Outcome unknown · {reason}"),
                };
                body.child(heading.child(status))
                    .child("Check the pages, dock and App Library on the phone. The original layout is in Recovery. No automatic retry or rollback.")
                    .when(report.status == Status::Verified, |b| b.child("Before editing again, close Review and press ⌘R to load the new layout."))
                    .when(report.recording_error.is_some(), |b| b.child("The read-back could not be saved to disk. Keep this window open."))
                    .children(*check)
                    .child(row().gap_2()
                        .child(button("check-iphone-again", "Read iPhone again").on_click(cx.listener(|e, _, w, cx| {
                            let Some(Self::Result(report, _)) = e.device_panel.take() else { return };
                            e.run_device(w, cx, move |key, label, _| {
                                let message = match usb::recovery_read(&key, &label) {
                                    Err(reason) => reason,
                                    Ok(read) if read.device == report.approved.device && read.source == report.approved.source => "Fresh USB read matches the approved result.",
                                    Ok(_) => "Fresh USB read differs. Check the phone before any further changes.",
                                };
                                Ok(Self::Result(report, Some(message)))
                            });
                        })))
                        .child(recovery().on_click(cx.listener(|e, _, w, cx| e.open_device(false, w, cx)))))
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use homefolio::recovery::{fixture, swap};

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
        assert_eq!(files, [original]);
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
        let panel = selected_copy(vec![path.clone()], 0, "test");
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

    #[cfg(debug_assertions)]
    #[test]
    fn multi_page_review_exposes_confirmation_and_escape_preserves_edits() {
        let mut app = gpui::TestAppContext::single();
        let (editor, cx) = app.add_window_view(Editor::new);
        cx.simulate_resize(gpui::size(px(610.), px(650.)));
        let source =
            plist::Value::from_reader_xml(&include_bytes!("../../tests/fixtures/phone.plist")[..])
                .unwrap();
        let mut draft = Draft::new(Snapshot::parse(source).unwrap());
        draft
            .move_item(
                draft.layout()[&List::Dock][0],
                Position {
                    list: List::Dock,
                    index: 1,
                },
            )
            .unwrap();
        editor.update_in(cx, |e, w, cx| {
            e.install(draft.clone(), w, cx);
            e.review = true;
            w.focus(&e.review_focus, cx);
            e.device_panel = Some(Panel::Pending(Box::new(
                Pending::new("test".into(), draft).unwrap(),
            )));
        });
        cx.run_until_parked();
        cx.update(|w, app| w.draw(app).clear(app));
        let confirm = cx.debug_bounds("send-test").unwrap();
        assert!(confirm.bottom() <= px(650.));
        cx.simulate_keystrokes("escape");
        editor.read_with(cx, |e, _| {
            assert!(e.device_panel.is_none());
            assert!(e.review);
            assert_eq!(e.draft.preview().len(), 2);
            assert!(!e.data_root.path().join("demo/Recovery").exists());
        });
    }
}
