use super::*;
use board::{accent, button, row};
use gpui::{ClickEvent, Div, FontWeight, Role, div};
use homefolio::recovery::{Device, Report, Review, Simulator, Status, load, swap};
use std::{
    fs,
    os::unix::fs::{DirBuilderExt, PermissionsExt},
    path::{Path, PathBuf},
};

const ORIGINAL: &str = "before-apply.plist";

enum Step {
    Confirm(Box<(Draft, Review)>),
    Result(Box<Report>),
    Stopped(&'static str),
}

// This sheet never installs a sample in the editor or borrows its USB connection.
pub(super) struct Rehearsal {
    phone: Simulator,
    copies: Option<PathBuf>,
    step: Step,
    restore: bool,
    recheck: Option<String>,
}

impl Rehearsal {
    fn new() -> Self {
        let mut trial = Self {
            phone: Simulator::default(),
            copies: None,
            step: Step::Stopped("Cannot start simulation"),
            restore: false,
            recheck: None,
        };
        trial.prepare();
        trial
    }

    fn prepare(&mut self) {
        let mut prepare = || {
            let read = self.phone.read().ok_or("Disconnected")?;
            let mut draft = read.draft()?;
            swap(&mut draft)?;
            if let Some(dir) = &self.copies
                && read.restore(&dir.join(ORIGINAL))?.materialize() != draft.materialize()
            {
                return Err("The original recovery copy changed.");
            }
            let review = Review::prepare(&read, &draft)?.ok_or("Nothing to change")?;
            Ok(Step::Confirm(Box::new((draft, review))))
        };
        self.restore = self.copies.is_some();
        self.step = prepare().unwrap_or_else(Step::Stopped);
    }

    fn confirm(&mut self, root: &Path) {
        let step = std::mem::replace(&mut self.step, Step::Stopped("Cancelled"));
        let Step::Confirm(pending) = step else {
            self.step = step;
            return;
        };
        let (draft, review) = *pending;
        let send = || {
            let path = if let Some(dir) = &self.copies {
                let approved = review.approved();
                if load(&dir.join(ORIGINAL), &approved.device)? != approved.source {
                    return Err("The original recovery copy changed. Review it again.");
                }
                dir.join("before-restore.plist")
            } else {
                let dir = copies_dir(root).map_err(|_| "Cannot create recovery directory")?;
                let path = dir.join(ORIGINAL);
                self.copies = Some(dir);
                path
            };
            review
                .apply(&mut self.phone, &draft, true, &path)
                .map(|report| Step::Result(Box::new(report)))
        };
        self.step = send().unwrap_or_else(Step::Stopped);
    }

    pub(super) fn panel(&self, cx: &mut Context<Editor>) -> Div {
        let body = div().flex().flex_col().p_5().gap_3().w_full().child(
            "This exercise uses an invented phone. Your iPhone and current draft stay untouched.",
        );
        let heading = div().text_size(px(17.)).font_weight(FontWeight::SEMIBOLD);
        match &self.step {
            Step::Confirm(pending) => {
                let (draft, review) = &**pending;
                let (id, label) = if self.restore {
                    ("confirm-restore", "Confirm simulated restore")
                } else {
                    ("confirm-apply", "Confirm simulated apply")
                };
                body.child(heading.child(if self.restore { "Restore the original page?" } else { "Swap two apps on page 1?" }))
                    .children(review.changes().iter().map(|change| {
                        div().child(format!("{}    Column {} → {}", layout::name(draft, change.id),
                            change.from.index + 1, change.to.index + 1))
                    }))
                    .child("The dock stays in order. One app stays off the Home Screen.")
                    .child("Homefolio will save and verify a new recovery copy on this Mac before sending the change once.")
                    .child(row().child(accent(button(id, label)).on_click(cx.listener(|e, event: &ClickEvent, w, cx| {
                        if event.click_count() <= 1 {
                            let root = e.data_dir().with_file_name("Rehearsals");
                            if let Some(trial) = &mut e.rehearsal {
                                trial.confirm(&root);
                                w.focus(&e.review_focus, cx);
                                cx.notify();
                            }
                        }
                    }))))
            }
            Step::Stopped(reason) => body
                .child(heading.child("Stopped before sending"))
                .child(*reason),
            Step::Result(report) if report.status == Status::Verified => {
                if self.restore {
                    body.child(heading.debug_selector(|| "restore-verified".into()).child("Restore verified"))
                        .child("The sample matches its original layout, grid and inventory. Both recovery copies are on this Mac.")
                } else {
                    body.child(heading.child("Apply verified"))
                        .child("The sample matches your approved swap. Review the saved original before restoring it.")
                        .child(row().child(accent(button("review-restore", "Review restore…")).on_click(cx.listener(|e, _, w, cx| {
                            if let Some(trial) = &mut e.rehearsal {
                                trial.prepare();
                                w.focus(&e.review_focus, cx);
                                cx.notify();
                            }
                        }))))
                }
            }
            Step::Result(report) => {
                let message = match report.status {
                    Status::Different(field) => format!("The result differs in {field}."),
                    Status::Unknown(reason) => format!("Outcome unknown · {reason}"),
                    Status::Verified => unreachable!(),
                };
                body.child(heading.child(message))
                    .child("No automatic retry or rollback. The review and any response are kept here until you close this sheet.")
                    .children(self.recheck.clone())
                    .child(row().child(button("check-result", "Read sample again").on_click(cx.listener(|e, _, _, cx| {
                        if let Some(trial) = &mut e.rehearsal && let Step::Result(report) = &trial.step {
                            trial.recheck = Some(match trial.phone.read() {
                                None => "Still disconnected".into(),
                                Some(read) => match report.approved.difference(&read) {
                                    None => "Fresh read matches the approved layout".into(),
                                    Some(field) => format!("Fresh read differs in {field}"),
                                }
                            });
                            cx.notify();
                        }
                    }))))
            }
        }
    }
}

pub(super) fn copies_dir(root: &Path) -> std::io::Result<PathBuf> {
    if !root.is_absolute() {
        return Err(std::io::ErrorKind::InvalidInput.into());
    }
    fs::DirBuilder::new()
        .recursive(true)
        .mode(0o700)
        .create(root)?;
    let meta = root.symlink_metadata()?;
    if !meta.is_dir() || meta.permissions().mode() & 0o077 != 0 {
        return Err(std::io::ErrorKind::PermissionDenied.into());
    }
    let dir = tempfile::Builder::new()
        .prefix("swap-")
        .permissions(fs::Permissions::from_mode(0o700))
        .tempdir_in(root)?;
    fs::File::open(root)?.sync_all()?;
    Ok(dir.keep())
}

#[test]
fn restore_stops_if_the_original_changes_after_review() {
    let home = tempfile::tempdir().unwrap();
    let root = home.path().join("Rehearsals");
    let mut trial = Rehearsal::new();
    trial.confirm(&root);
    assert!(matches!(trial.step, Step::Result(ref report) if report.status == Status::Verified));
    trial.prepare();
    assert!(matches!(trial.step, Step::Confirm(_)));
    let after_apply = trial.phone.read().unwrap();
    let dir = trial.copies.clone().unwrap();
    fs::write(dir.join(ORIGINAL), b"damaged").unwrap();
    trial.confirm(&root);
    assert!(matches!(
        trial.step,
        Step::Stopped("Unreadable recovery copy")
    ));
    assert_eq!(trial.phone.read(), Some(after_apply));
    assert!(!dir.join("before-restore.plist").exists());
}

impl Editor {
    pub(super) fn device_actions(&self, cx: &mut Context<Self>) -> Div {
        let message = if self.connection.live() && cfg!(debug_assertions) {
            if self.draft.shelf().is_empty() {
                "Apply sends the full Home Screen. Homefolio saves a recovery copy first."
            } else {
                "Move every item off the shelf before applying or comparing."
            }
        } else if self.connection.live() {
            "USB is read-only. You can save a layout copy in Recovery."
        } else {
            "Offline draft · Apply and Restore are available in a simulation only."
        };
        div()
            .flex()
            .flex_col()
            .flex_none()
            .pt_3()
            .gap_2()
            .child(div().id("write-status").role(Role::Status).child(message))
            .children(
                self.connection
                    .comparison(self.draft.revision())
                    .map(|text| {
                        div()
                            .id("comparison")
                            .role(Role::Status)
                            .child(text.to_owned())
                    }),
            )
            .child(
                row()
                    .gap_2()
                    .when(
                        self.connection.live()
                            && !self.connection.busy()
                            && self.draft.shelf().is_empty(),
                        |row| {
                            row.child(button("compare-iphone", "Compare with iPhone").on_click(
                                cx.listener(|e, _, w, cx| {
                                    w.focus(&e.review_focus, cx);
                                    e.compare_usb(cx);
                                }),
                            ))
                        },
                    )
                    .when(self.connection.live() && !self.connection.busy(), |row| {
                        row.when(
                            cfg!(debug_assertions) && self.draft.shelf().is_empty(),
                            |r| {
                                r.child(
                                    accent(button("apply-iphone", "Apply to iPhone…")).on_click(
                                        cx.listener(|e, _, w, cx| e.open_device(true, w, cx)),
                                    ),
                                )
                            },
                        )
                        .child(
                            button("recovery-iphone", "Recovery…")
                                .on_click(cx.listener(|e, _, w, cx| e.open_device(false, w, cx))),
                        )
                    }),
            )
            .child(row().child(
                button("try-recovery", "Simulate Apply and Restore…").on_click(cx.listener(
                    |e, _, w, cx| {
                        e.rehearsal = Some(Rehearsal::new());
                        w.focus(&e.review_focus, cx);
                        cx.notify();
                    },
                )),
            ))
    }
}
