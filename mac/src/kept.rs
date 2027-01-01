// The draft of a phone layout is kept in the phone's folder while it differs from the phone, so
// Quit and Close lose nothing and ask nothing. The next launch brings it back as one edit.
use crate::{Editor, profiles::files, storage};
use gpui::Context;
use plist::Value;
use std::{fs, path::PathBuf};

// Beside `profiles/`, not in it, so the profile list never shows it.
const FILE: &str = "draft.plist";

#[derive(Default)]
pub(super) struct Kept {
    // The phone whose layout this window shows, by its folder.
    phone: Option<PathBuf>,
    // The draft revision the file was last written or removed for.
    revision: Option<u64>,
    // The file did not fit the layout last read, and no change has overwritten it since.
    unfit: bool,
}

// An edit sets its own status after `sync_slots`, and `start` clears it, so these go last.
fn say(cx: &mut Context<Editor>, text: &'static str) {
    let editor = cx.weak_entity();
    cx.defer(move |cx| {
        let _ = editor.update(cx, |editor, cx| {
            editor.status = text.into();
            cx.notify();
        });
    });
}

impl Editor {
    // Edits since the layout was read, as `holds_work` counts them: a rename leaves the layout
    // as it was.
    fn changed(&self) -> bool {
        self.draft.layout() != self.draft.snapshot().original()
            || !self.draft.folder_edits().is_empty()
    }

    // From `sync_slots`, which every committed edit and every installed layout goes through.
    // Never for the sample. A failure only says so: the edit stands.
    // ponytail: two windows on one phone share this file and the last writer wins. Name the file per window if that is ever used.
    // ponytail: each edit encodes and syncs the whole file on the main thread. Debounce it or write in the background if a held nudge key stutters on a large phone.
    pub(super) fn keep(&mut self, cx: &mut Context<Self>) {
        let revision = self.draft.revision();
        if !self.connection.live() || self.kept.revision == Some(revision) {
            return;
        }
        self.kept.revision = Some(revision);
        let dir = self.data_dir();
        let path = dir.join(FILE);
        let kept = if self.changed() {
            self.kept.unfit = false;
            let folders = self.draft.folders();
            let data = files::encode(&dir, &self.draft, self.draft.layout(), &folders);
            storage::save(&path, &data, true).is_ok()
        } else {
            // The draft is the phone's layout again.
            let _ = fs::remove_file(&path);
            !path.exists()
        };
        if !kept {
            say(cx, "Could not keep the draft");
        }
    }

    // From `finish_device`, once the phone is verified to hold this draft. The read that
    // follows may not land, and the next launch would bring the applied draft back as an edit.
    // An edit after this is kept as usual.
    pub(super) fn forget(&mut self) {
        if self.connection.live() {
            self.kept.revision = Some(self.draft.revision());
            let _ = fs::remove_file(self.data_dir().join(FILE));
        }
    }

    // From `install`, before the new layout shows. The first layout of a phone in this window
    // takes the draft kept for that phone, as one edit. A later read of the same phone
    // replaces the draft, and `keep` then removes the file. A kept draft that did not fit is
    // tried again instead: the phone may be as it was.
    pub(super) fn bring_back(&mut self, cx: &mut Context<Self>) {
        self.kept.revision = None;
        if !self.connection.live() {
            return;
        }
        let dir = self.data_dir();
        let path = dir.join(FILE);
        let shown = self.kept.phone.as_ref() == Some(&dir) && !self.kept.unfit;
        self.kept.phone = Some(dir.clone());
        self.kept.unfit = false;
        if shown || !path.exists() {
            return;
        }
        let fits = Value::from_file(&path)
            .ok()
            .and_then(|value| files::decode(&dir, &self.draft, &value).ok())
            .is_some_and(|(layout, folders)| self.draft.restore_folders(layout, &folders).is_ok());
        if !fits {
            // Left on disk for the next read of this phone. Only a change overwrites it.
            self.kept.unfit = true;
            self.kept.revision = Some(self.draft.revision());
            say(cx, "Last draft no longer fits");
        } else if self.changed() {
            say(cx, "Draft restored · ⌘Z to undo");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sample::{self, folder, record};
    use gpui::{Entity, TestAppContext, VisualTestContext};
    use homefolio::{Draft, List, PlacementId, Position, Snapshot};
    use tempfile::TempDir;

    const RESTORED: &str = "Draft restored · ⌘Z to undo";
    const UNFIT: &str = "Last draft no longer fits";

    // An invented phone: `first` on page 1, then a page with Delta and a folder.
    fn phone(first: &[&str]) -> Draft {
        phone_on(4, first)
    }

    fn phone_on(columns: u8, first: &[&str]) -> Draft {
        let app = |name: &str| record("bundleIdentifier", name);
        let tools = folder("Tools", vec![app("Echo"), app("Foxtrot")]);
        let pages = vec![
            first.iter().map(|name| app(name)).collect(),
            vec![app("Delta"), tools],
        ];
        sample::phone(columns, 6, pages)
    }

    fn fixture() -> Draft {
        phone(&["Alpha", "Bravo", "Charlie"])
    }

    // A window that reads the fixture phone. `root` is the data folder an earlier launch left.
    fn launch(
        app: &mut TestAppContext,
        root: Option<TempDir>,
        draft: Draft,
    ) -> (Entity<Editor>, &mut VisualTestContext) {
        let (editor, cx) = app.add_window_view(Editor::new);
        editor.update_in(cx, |e, w, cx| {
            if let Some(root) = root {
                e.data_root = root;
            }
            e.connection.connect_fixture();
            e.install(draft, w, cx);
        });
        (editor, cx)
    }

    // Quit: the window's data folder, for the next launch.
    fn quit(editor: &Entity<Editor>, cx: &mut VisualTestContext) -> TempDir {
        editor.update(cx, |e, _| {
            std::mem::replace(&mut e.data_root, tempfile::tempdir().unwrap())
        })
    }

    fn first(e: &Editor) -> PlacementId {
        e.draft.layout()[&List::Page(0)][0]
    }

    // Move the first app of page 1 to the dock.
    fn edit(editor: &Entity<Editor>, cx: &mut VisualTestContext) {
        editor.update_in(cx, |e, w, cx| {
            e.select(first(e), cx);
            let dock = Position {
                list: List::Dock,
                index: 0,
            };
            e.place(dock, w, cx);
            assert!(e.changed());
        });
    }

    fn undo(editor: &Entity<Editor>, cx: &mut VisualTestContext) {
        editor.update_in(cx, |e, w, cx| e.history(false, w, cx));
    }

    fn file(editor: &Entity<Editor>, cx: &mut VisualTestContext) -> Option<Vec<u8>> {
        editor.read_with(cx, |e, _| fs::read(e.data_dir().join(FILE)).ok())
    }

    fn status(editor: &Entity<Editor>, cx: &mut VisualTestContext) -> String {
        editor.read_with(cx, |e, _| e.status.clone())
    }

    fn original(editor: &Entity<Editor>, cx: &mut VisualTestContext) -> bool {
        editor.read_with(cx, |e, _| !e.changed())
    }

    #[test]
    fn an_edit_on_a_phone_is_kept_until_the_draft_is_the_phone_again() {
        let mut app = TestAppContext::single();
        let (editor, cx) = launch(&mut app, None, fixture());
        assert!(file(&editor, cx).is_none());
        edit(&editor, cx);
        assert!(file(&editor, cx).is_some());
        assert!(status(&editor, cx).starts_with("Alpha moved to"));
        undo(&editor, cx);
        assert!(file(&editor, cx).is_none());
        editor.update_in(cx, |e, w, cx| e.history(true, w, cx));
        assert!(file(&editor, cx).is_some());
        // Discard Changes.
        editor.update_in(cx, |e, w, cx| e.reset(w, cx));
        assert!(original(&editor, cx) && file(&editor, cx).is_none());
        // A page, and a new folder.
        editor.update_in(cx, |e, w, cx| e.add_page(1, w, cx));
        assert!(file(&editor, cx).is_some());
        undo(&editor, cx);
        assert!(file(&editor, cx).is_none());
        editor.update_in(cx, |e, w, cx| {
            let apps = e.draft.layout()[&List::Page(0)][..2].to_vec();
            e.new_folder(apps, w, cx);
        });
        assert!(file(&editor, cx).is_some());
    }

    #[test]
    fn the_next_launch_brings_the_kept_draft_back_as_one_edit() {
        let mut app = TestAppContext::single();
        let (editor, cx) = launch(&mut app, None, fixture());
        edit(&editor, cx);
        let kept = editor.read_with(cx, |e, _| e.draft.layout().clone());
        let root = quit(&editor, cx);

        let (editor, cx) = launch(&mut app, Some(root), fixture());
        assert_eq!(status(&editor, cx), RESTORED);
        editor.read_with(cx, |e, _| assert_eq!(e.draft.layout(), &kept));
        // Still kept, for a second Quit.
        assert!(file(&editor, cx).is_some());
        // One undo shows the phone's layout, which needs no file.
        undo(&editor, cx);
        assert!(original(&editor, cx) && file(&editor, cx).is_none());
        editor.update(cx, |e, _| assert!(!e.draft.undo()));
    }

    #[test]
    fn a_second_read_in_the_same_window_replaces_the_draft() {
        let mut app = TestAppContext::single();
        let (editor, cx) = launch(&mut app, None, fixture());
        edit(&editor, cx);
        assert!(file(&editor, cx).is_some());
        // Read iPhone again, with the answer that loads its layout.
        editor.update_in(cx, |e, w, cx| e.install(fixture(), w, cx));
        assert!(original(&editor, cx) && file(&editor, cx).is_none());
        assert_eq!(status(&editor, cx), "");
    }

    #[test]
    fn the_sample_keeps_and_reads_nothing() {
        let mut app = TestAppContext::single();
        let (editor, cx) = app.add_window_view(Editor::new);
        let page = |cx: &mut VisualTestContext| {
            editor.update_in(cx, |e, w, cx| {
                e.add_page(1, w, cx);
                assert!(e.changed());
            });
        };
        page(cx);
        assert!(file(&editor, cx).is_none());
        editor.update_in(cx, |e, w, cx| {
            fs::create_dir_all(e.data_dir()).unwrap();
            fs::write(e.data_dir().join(FILE), "not a plist").unwrap();
            e.install(sample::load(), w, cx);
        });
        assert_eq!(status(&editor, cx), "");
        page(cx);
        assert_eq!(file(&editor, cx).unwrap(), b"not a plist");
    }

    #[test]
    fn a_folder_rename_alone_is_kept_and_restored() {
        let mut app = TestAppContext::single();
        let (editor, cx) = launch(&mut app, None, fixture());
        let tools = editor.update(cx, |e, cx| {
            let tools = e.draft.layout()[&List::Page(1)][1];
            assert_eq!(e.name(tools), "Tools");
            // What ending a rename does.
            e.draft.rename_folder(tools, "Kit").unwrap();
            e.sync_slots(cx);
            assert_eq!(e.draft.layout(), e.draft.snapshot().original());
            tools
        });
        assert!(file(&editor, cx).is_some());
        let root = quit(&editor, cx);

        let (editor, cx) = launch(&mut app, Some(root), fixture());
        assert_eq!(status(&editor, cx), RESTORED);
        editor.read_with(cx, |e, _| assert_eq!(e.name(tools), "Kit"));
        undo(&editor, cx);
        editor.read_with(cx, |e, _| assert_eq!(e.name(tools), "Tools"));
        assert!(file(&editor, cx).is_none());
    }

    #[test]
    fn a_kept_draft_comes_back_after_the_phone_gained_and_lost_an_app() {
        let mut app = TestAppContext::single();
        let (editor, cx) = launch(&mut app, None, fixture());
        edit(&editor, cx);
        let root = quit(&editor, cx);

        let (editor, cx) = launch(&mut app, Some(root), phone(&["Alpha", "Bravo", "Golf"]));
        assert_eq!(status(&editor, cx), RESTORED);
        assert!(!original(&editor, cx));
        undo(&editor, cx);
        assert!(original(&editor, cx));
        assert!(file(&editor, cx).is_none());
    }

    #[test]
    fn a_kept_draft_for_another_grid_stays_on_disk_and_the_read_succeeds() {
        let mut app = TestAppContext::single();
        let (editor, cx) = launch(&mut app, None, fixture());
        edit(&editor, cx);
        let kept = file(&editor, cx).unwrap();
        let root = quit(&editor, cx);

        // The phone reports another grid since, so the kept draft has no place in it.
        let wider = phone_on(5, &["Alpha", "Bravo", "Charlie"]);
        let (editor, cx) = launch(&mut app, Some(root), wider);
        assert_eq!(status(&editor, cx), UNFIT);
        assert!(original(&editor, cx));
        editor.read_with(cx, |e, _| assert_eq!(e.name(first(e)), "Alpha"));
        // Untouched, also by a key that changes nothing.
        undo(&editor, cx);
        assert_eq!(file(&editor, cx).unwrap(), kept);
        // The next change overwrites it.
        edit(&editor, cx);
        assert_ne!(file(&editor, cx).unwrap(), kept);
    }

    #[test]
    fn a_damaged_kept_draft_stays_on_disk_and_the_read_succeeds() {
        let mut app = TestAppContext::single();
        let (editor, cx) = launch(&mut app, None, fixture());
        edit(&editor, cx);
        let path = editor.read_with(cx, |e, _| e.data_dir().join(FILE));
        // A later version's file, then one that is no plist.
        let mut later = Value::from_file(&path).unwrap();
        later.as_dictionary_mut().unwrap()["version"] = 99u64.into();
        later.to_file_binary(&path).unwrap();
        let mut root = quit(&editor, cx);
        for damaged in [fs::read(&path).unwrap(), b"not a plist".to_vec()] {
            fs::write(&path, &damaged).unwrap();
            let (editor, cx) = launch(&mut app, Some(root), fixture());
            assert_eq!(status(&editor, cx), UNFIT);
            assert!(original(&editor, cx));
            assert_eq!(file(&editor, cx).unwrap(), damaged);
            root = quit(&editor, cx);
        }
    }

    #[test]
    fn a_kept_draft_that_did_not_fit_is_tried_again_at_the_next_read() {
        let mut app = TestAppContext::single();
        let (editor, cx) = launch(&mut app, None, fixture());
        edit(&editor, cx);
        let kept = editor.read_with(cx, |e, _| e.draft.layout().clone());
        let root = quit(&editor, cx);

        let wider = || phone_on(5, &["Alpha", "Bravo", "Charlie"]);
        let (editor, cx) = launch(&mut app, Some(root), wider());
        assert_eq!(status(&editor, cx), UNFIT);
        // The phone is as it was. Read iPhone, in the same window.
        editor.update_in(cx, |e, w, cx| e.install(fixture(), w, cx));
        assert_eq!(status(&editor, cx), RESTORED);
        editor.read_with(cx, |e, _| assert_eq!(e.draft.layout(), &kept));
        assert!(file(&editor, cx).is_some());
        let root = quit(&editor, cx);

        // A change made after it did not fit is this window's draft, which a read replaces.
        let (editor, cx) = launch(&mut app, Some(root), wider());
        assert_eq!(status(&editor, cx), UNFIT);
        edit(&editor, cx);
        editor.update_in(cx, |e, w, cx| e.install(wider(), w, cx));
        assert!(original(&editor, cx) && file(&editor, cx).is_none());
        assert_eq!(status(&editor, cx), "");
    }

    // No test reaches the read after a verified Apply without USB. That read installs the
    // layout the phone now holds, which is the draft's, in the same window.
    #[test]
    fn the_layout_read_after_a_verified_apply_removes_the_file() {
        let mut app = TestAppContext::single();
        let (editor, cx) = launch(&mut app, None, fixture());
        edit(&editor, cx);
        assert!(file(&editor, cx).is_some());
        editor.update_in(cx, |e, w, cx| {
            let phone = Snapshot::parse(e.draft.materialize()).unwrap();
            e.install(Draft::new(phone), w, cx);
        });
        assert!(original(&editor, cx) && file(&editor, cx).is_none());
        assert_eq!(status(&editor, cx), "");
        editor.read_with(cx, |e, _| {
            assert_eq!(e.name(e.draft.layout()[&List::Dock][0]), "Alpha");
        });
    }

    #[test]
    fn the_profile_list_leaves_out_the_kept_draft() {
        let mut app = TestAppContext::single();
        let (editor, cx) = launch(&mut app, None, fixture());
        edit(&editor, cx);
        assert!(file(&editor, cx).is_some());
        let draw = |cx: &mut VisualTestContext| {
            cx.run_until_parked();
            cx.update(|w, app| w.draw(app).clear(app));
        };
        draw(cx);
        cx.simulate_keystrokes("cmd-p");
        draw(cx);
        assert!(editor.read_with(cx, |e, _| e.profiles.is_some()));
        assert!(cx.debug_bounds("profile-save").is_some());
        assert!(cx.debug_bounds("profile-open-0").is_none());
    }

    #[test]
    fn a_failed_write_says_so_and_the_edit_and_the_read_stand() {
        let mut app = TestAppContext::single();
        let (editor, cx) = app.add_window_view(Editor::new);
        editor.update_in(cx, |e, w, cx| {
            e.connection.connect_fixture();
            // A file where the phone's folder would go.
            fs::write(e.data_dir(), "").unwrap();
            e.install(fixture(), w, cx);
        });
        assert_eq!(status(&editor, cx), "");
        edit(&editor, cx);
        assert_eq!(status(&editor, cx), "Could not keep the draft");
        editor.read_with(cx, |e, _| {
            assert_eq!(e.name(e.draft.layout()[&List::Dock][0]), "Alpha");
        });
    }
}
