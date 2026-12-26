use super::*;
use gpui::{KeyUpEvent, Keystroke, TestAppContext, VisualTestContext};
use homefolio::List;

#[test]
fn only_one_editor_can_share_in_a_private_directory() {
    let mut app = TestAppContext::single();
    let (editor, cx) = app.add_window_view(Editor::new);
    editor.update(cx, |e, cx| {
        let dir = e.data_root.path().join(DIR);
        let path = dir.join(SOCKET);
        fs::create_dir_all(&dir).unwrap();
        fs::set_permissions(&dir, fs::Permissions::from_mode(0o755)).unwrap();
        assert!(listen(&dir, cx).is_err());
        fs::set_permissions(&dir, fs::Permissions::from_mode(0o700)).unwrap();
        drop(UnixListener::bind(&path).unwrap());
        e.start_sharing(cx);
        assert!(e.share.is_some());
        assert!(listen(&dir, cx).is_err());
        assert!(UnixStream::connect(&path).is_ok());
        e.revoke();
        assert!(!path.exists());
        fs::write(&path, "keep").unwrap();
        assert!(listen(&dir, cx).is_err());
        assert_eq!(fs::read_to_string(&path).unwrap(), "keep");
    });
}

fn moves(share: &str, revision: u64) -> Value {
    let moves = [
        (25, 4, 7),
        (26, 4, 8),
        (27, 4, 9),
        (15, 5, 9),
        (16, 5, 10),
        (24, 5, 11),
    ]
    .map(|(id, page, index)| json!({"id":id,"to":{"list":{"page":page},"index":index}}));
    json!({"share":share,"revision":revision,"moves":moves})
}

impl Editor {
    pub(crate) fn demo_proposal(&mut self, cx: &mut Context<Self>) {
        let id = self.share.as_ref().unwrap().id.clone();
        self.request(&id, "propose_moves", moves(&id, self.draft.revision()), cx)
            .unwrap();
    }
}

fn exchange(cx: &mut VisualTestContext, path: &Path, tool: &str, args: Value) -> Reply {
    let stream = UnixStream::connect(path).unwrap();
    // The sample exceeds the socket buffer. Drain it while GPUI runs the editor task.
    std::thread::scope(|scope| {
        let client = scope.spawn(|| send(stream, tool, args));
        cx.background_executor
            .advance_clock(Duration::from_millis(60));
        cx.run_until_parked();
        client.join().unwrap().unwrap()
    })
}

#[test]
fn shared_sample_round_trips_through_the_editor_and_work_profile() {
    let mut app = TestAppContext::single();
    let (editor, cx) = app.add_window_view(Editor::new);
    cx.simulate_keystrokes("cmd-k");
    let path = editor.update(cx, |e, cx| {
        e.start_sharing(cx);
        e.share.as_ref().unwrap().path.clone()
    });
    cx.run_until_parked();
    assert_eq!(editor.read_with(cx, |e, _| e.sharing_label()), "MCP ready");
    let shared = exchange(cx, &path, "read_draft", json!({})).unwrap();
    assert_eq!(editor.read_with(cx, |e, _| e.sharing_label()), "MCP shared");
    let args = moves(shared["share"].as_str().unwrap(), 0);
    assert!(exchange(cx, &path, "apply", json!({})).is_err());
    let preview = exchange(cx, &path, "propose_moves", args.clone()).unwrap();
    assert!(exchange(cx, &path, "propose_moves", args).is_err());
    let original = editor.read_with(cx, |e, _| {
        assert_eq!(preview, e.pending.as_ref().unwrap().preview());
        assert!(e.draft.preview().is_empty());
        e.draft.layout().clone()
    });
    cx.update(|window, app| window.draw(app).clear(app));
    cx.simulate_keystrokes("cmd-enter");
    let work = editor.read_with(cx, |e, _| {
        let layout = e.draft.layout();
        let travel = original[&List::Page(0)][0];
        assert_eq!(layout[&List::Page(0)][0], travel);
        for list in [List::Dock, List::Folder(travel, 0), List::Folder(travel, 1)] {
            assert_eq!(layout[&list], original[&list]);
        }
        assert_eq!(e.draft.preview().len(), 6);
        for (page, start, labels) in [
            (4, 7, ["Files", "Messages", "Focus"]),
            (5, 9, ["Photos", "Podcasts", "Books"]),
        ] {
            // Gaps follow the grouped apps.
            let names: Vec<_> = layout[&List::Page(page)][start..start + 3]
                .iter()
                .map(|&id| e.name(id))
                .collect();
            assert_eq!(names, labels);
        }
        layout.clone()
    });
    cx.simulate_keystrokes("cmd-p cmd-s");
    cx.simulate_input("Work");
    cx.simulate_keystrokes("enter escape cmd-z");
    editor.update(cx, |e, cx| {
        assert_eq!(*e.draft.layout(), original);
        assert!(e.data_dir().join("profiles/Work.plist").is_file());
        e.demo_proposal(cx);
    });
    cx.simulate_keystrokes("cmd-p tab tab enter");
    cx.simulate_event(KeyUpEvent {
        keystroke: Keystroke::parse("enter").unwrap(),
    });
    cx.simulate_keystrokes("enter");
    editor.read_with(cx, |e, _| {
        assert_eq!(*e.draft.layout(), work);
        assert!(e.share.is_none() && e.pending.is_none());
    });
    assert!(UnixStream::connect(path).is_err());
}

#[test]
fn manual_edit_then_undo_and_resharing_cannot_revive_a_proposal() {
    let mut app = TestAppContext::single();
    let (editor, cx) = app.add_window_view(Editor::new);
    let old = editor.update(cx, |e, cx| {
        e.start_sharing(cx);
        e.demo_proposal(cx);
        e.share.as_ref().unwrap().id.clone()
    });
    cx.simulate_keystrokes("d space right enter cmd-z");
    editor.update(cx, |e, cx| {
        assert!(e.pending.is_none());
        assert_eq!(e.draft.revision(), 2);
        assert!(
            e.request(&old, "propose_moves", moves(&old, 0), cx)
                .is_err()
        );
        e.demo_proposal(cx);
        e.revoke();
        e.start_sharing(cx);
        let new_id = e.share.as_ref().unwrap().id.clone();
        assert_ne!(old, new_id);
        assert!(e.request(&old, "read_draft", json!({}), cx).is_err());
        assert!(
            e.request(&new_id, "propose_moves", moves(&old, 2), cx)
                .is_err()
        );
        assert!(e.pending.is_none() && e.draft.preview().is_empty());
    });
}
