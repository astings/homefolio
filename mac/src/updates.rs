use crate::Editor;
use gpui::App;

pub(super) fn can_restart(cx: &App) -> bool {
    let windows = cx.windows();
    !windows.is_empty()
        && !cx.has_active_drag()
        && windows.iter().all(|window| {
            window
                .downcast::<Editor>()
                .and_then(|window| window.read(cx).ok())
                .is_some_and(|e| {
                    !e.connection.busy()
                        && e.draft.layout() == e.draft.snapshot().original()
                        && e.selected.is_empty()
                        && e.profiles.is_none()
                        && e.organizer.is_none()
                        && e.pending.is_none()
                        && e.share.is_none()
                })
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
    use gpui::TestAppContext;

    #[test]
    fn restart_rechecks_every_window_after_downloading() {
        let app = TestAppContext::single();
        let mut a = app.clone();
        let mut b = app.clone();
        assert!(!app.read(can_restart));
        let (_, first) = a.add_window_view(Editor::new);
        let (_, second) = b.add_window_view(Editor::new);
        assert!(app.read(can_restart));

        first.simulate_keystrokes("d space");
        assert!(!app.read(can_restart));
        first.simulate_keystrokes("right enter");
        assert!(!app.read(can_restart));
        second.simulate_keystrokes("cmd-p cmd-s");
        first.simulate_keystrokes("cmd-z");
        assert!(!app.read(can_restart));
        second.simulate_keystrokes("escape escape");
        assert!(app.read(can_restart));
    }
}
