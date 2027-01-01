use crate::Editor;
use gpui::App;

// Every window is an editor and none holds work. No window at all is no reason to restart.
pub(super) fn can_restart(cx: &App) -> bool {
    let windows = cx.windows();
    !windows.is_empty()
        && windows.iter().all(|window| {
            window
                .downcast::<Editor>()
                .and_then(|window| window.read(cx).ok())
                .is_some_and(|editor| !editor.holds_work(cx))
        })
}

#[cfg(all(feature = "updates", not(test)))]
pub(super) fn start(cx: &App) {
    thread_local! {
        static APP: std::cell::OnceCell<gpui::AsyncApp> = const { std::cell::OnceCell::new() };
    }
    #[link(name = "Sparkle", kind = "framework")]
    unsafe extern "C" {
        fn homefolio_start_updates(can_restart: extern "C" fn() -> bool);
    }

    extern "C" fn check() -> bool {
        // A reentrant AppKit callback cannot borrow GPUI during an edit.
        std::panic::catch_unwind(|| {
            APP.with(|app| app.get().is_some_and(|cx| cx.update(|cx| can_restart(cx))))
        })
        .unwrap_or(false)
    }

    APP.with(|app| assert!(app.set(cx.to_async()).is_ok()));
    // GPUI has installed the menu on the main thread. The callback has static lifetime.
    unsafe { homefolio_start_updates(check) }
}

#[cfg(test)]
mod tests {
    use super::*;
    use gpui::{Entity, TestAppContext, VisualTestContext};
    use homefolio::List;

    // One window on the sample, which holds no work.
    fn clean(app: &mut TestAppContext) -> (Entity<Editor>, &mut VisualTestContext) {
        let (editor, cx) = app.add_window_view(Editor::new);
        assert!(cx.read(can_restart));
        (editor, cx)
    }

    #[test]
    fn looking_around_holds_no_work_and_no_window_allows_nothing() {
        let mut app = TestAppContext::single();
        assert!(!app.read(can_restart));
        let (editor, cx) = clean(&mut app);
        // An open folder, the App Library, the find field and the review change nothing.
        editor.update_in(cx, |e, window, cx| {
            let travel = e.draft.layout()[&List::Page(0)][0];
            e.toggle_folder(travel, window, cx);
        });
        cx.simulate_keystrokes("cmd-l cmd-f");
        cx.simulate_input("lantern");
        cx.simulate_keystrokes("enter cmd-i");
        editor.read_with(cx, |e, _| {
            assert!(e.open.is_some() && e.show_library && e.review)
        });
        assert!(cx.read(can_restart));
    }

    #[test]
    fn a_picked_up_app_and_a_changed_draft_postpone_restart() {
        let mut app = TestAppContext::single();
        let (editor, cx) = clean(&mut app);
        // Space picks the focused dock app up. Esc puts it down.
        cx.simulate_keystrokes("d space");
        assert!(!cx.read(can_restart));
        cx.simulate_keystrokes("escape");
        assert!(cx.read(can_restart));
        // A move, then its undo. The history that is left is not work.
        cx.simulate_keystrokes("d space right enter");
        editor.read_with(cx, |e, _| {
            assert!(e.selected.is_empty() && !e.draft.preview().is_empty())
        });
        assert!(!cx.read(can_restart));
        cx.simulate_keystrokes("cmd-z");
        editor.read_with(cx, |e, _| assert!(e.draft.has_history()));
        assert!(cx.read(can_restart));
        // An empty page added at the end moves no app, so the review lists nothing.
        editor.update(cx, |e, _| {
            e.draft.add_page(e.draft.page_count()).unwrap();
            assert!(e.draft.preview().is_empty() && e.draft.folder_edits().is_empty());
        });
        assert!(!cx.read(can_restart));
        editor.update(cx, |e, _| assert!(e.draft.undo()));
        assert!(cx.read(can_restart));
    }

    // A release build before its first read.
    #[test]
    fn a_window_with_no_layout_holds_no_work() {
        crate::RELEASE.set(true);
        let mut app = TestAppContext::single();
        let (editor, cx) = clean(&mut app);
        editor.read_with(cx, |e, cx| assert!(e.blank && !e.holds_work(cx)));
    }

    // The test build names elements only with debug assertions.
    #[cfg(debug_assertions)]
    #[test]
    fn a_drag_postpones_restart_until_it_ends() {
        use gpui::{Modifiers, MouseButton, point, px, size};
        let mut app = TestAppContext::single();
        let (editor, cx) = clean(&mut app);
        let draw = |cx: &mut VisualTestContext| {
            cx.run_until_parked();
            cx.update(|window, app| window.draw(app).clear(app));
        };
        cx.simulate_resize(size(px(1200.), px(786.)));
        editor.update(cx, |e, cx| e.set_zoom(0., cx));
        draw(cx);
        // A page caption: the drag selects nothing and changes nothing until it drops.
        let (left, mods) = (MouseButton::Left, Modifiers::default());
        let from = cx.debug_bounds("caption-0").unwrap().center();
        cx.simulate_mouse_move(from, None, mods);
        cx.simulate_mouse_down(from, left, mods);
        cx.simulate_mouse_move(from + point(px(15.), px(0.)), Some(left), mods);
        draw(cx);
        assert!(cx.update(|_, app| app.has_active_drag()));
        editor.read_with(cx, |e, _| {
            assert!(e.selected.is_empty());
            assert_eq!(e.draft.layout(), e.draft.snapshot().original());
        });
        assert!(!cx.read(can_restart));
        cx.simulate_keystrokes("escape");
        cx.simulate_mouse_up(from, left, mods);
        draw(cx);
        assert!(!cx.update(|_, app| app.has_active_drag()));
        assert!(cx.read(can_restart));
    }

    #[test]
    fn a_folder_name_typed_or_changed_postpones_restart() {
        let mut app = TestAppContext::single();
        let (editor, cx) = clean(&mut app);
        let travel = editor.update_in(cx, |e, window, cx| {
            let travel = e.draft.layout()[&List::Page(0)][0];
            e.toggle_folder(travel, window, cx);
            e.start_naming(cx);
            travel
        });
        // Typed and not committed. Esc drops it.
        cx.simulate_keystrokes("x");
        editor.read_with(cx, |e, _| {
            assert_eq!(e.naming, Some(("x".into(), false)));
            assert!(e.draft.folder_edits().is_empty());
        });
        assert!(!cx.read(can_restart));
        cx.simulate_keystrokes("escape");
        assert!(cx.read(can_restart));
        // Committed with no move: the layout is the original and only the name differs.
        editor.update(cx, |e, cx| e.start_naming(cx));
        cx.simulate_keystrokes("x enter");
        editor.read_with(cx, |e, _| {
            assert_eq!(e.name(travel), "x");
            assert_eq!(e.naming, None);
            assert_eq!(e.draft.layout(), e.draft.snapshot().original());
        });
        assert!(!cx.read(can_restart));
        cx.simulate_keystrokes("cmd-z");
        assert!(cx.read(can_restart));
    }

    #[test]
    fn sharing_postpones_restart_until_access_is_revoked() {
        let mut app = TestAppContext::single();
        let (editor, cx) = clean(&mut app);
        // The MCP sheet alone, then sharing with the sheet closed.
        cx.simulate_keystrokes("cmd-k");
        assert!(!cx.read(can_restart));
        editor.update(cx, |e, cx| e.start_sharing(cx));
        cx.simulate_keystrokes("escape");
        editor.read_with(cx, |e, _| assert!(!e.sharing && e.share.is_some()));
        assert!(!cx.read(can_restart));
        // A proposal to review goes with the access.
        editor.update(cx, |e, cx| {
            e.demo_proposal(cx);
            assert!(e.pending.is_some());
            e.revoke();
        });
        assert!(cx.read(can_restart));
    }

    #[test]
    fn one_window_with_work_postpones_restart_for_every_window() {
        let app = TestAppContext::single();
        let mut a = app.clone();
        let mut b = app.clone();
        let (_, first) = a.add_window_view(Editor::new);
        let (second_editor, second) = b.add_window_view(Editor::new);
        assert!(app.read(can_restart));

        // The first window edits while the second stays clean.
        first.simulate_keystrokes("d space right enter");
        second_editor.read_with(second, |e, cx| assert!(!e.holds_work(cx)));
        assert!(!app.read(can_restart));
        // The second opens Profiles before the first undoes its move.
        second.simulate_keystrokes("cmd-p");
        first.simulate_keystrokes("cmd-z");
        assert!(!app.read(can_restart));
        second.simulate_keystrokes("escape");
        assert!(app.read(can_restart));
    }
}
