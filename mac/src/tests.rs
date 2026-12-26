use super::*;
use gpui::{TestAppContext, VisualTestContext};

fn draw(cx: &mut VisualTestContext) {
    cx.run_until_parked();
    cx.update(|window, app| window.draw(app).clear(app));
}

#[test]
fn keyboard_finds_moves_reviews_and_undoes_while_icons_load() {
    let mut app = TestAppContext::single();
    let (editor, cx) = app.add_window_view(Editor::new);
    draw(cx);
    cx.simulate_keystrokes("cmd-f");
    cx.simulate_input("lantern");
    cx.background_executor
        .advance_clock(std::time::Duration::from_millis(100));
    assert!(editor.read_with(cx, |e, _| !e.icons.is_empty()));
    cx.simulate_keystrokes("enter space 1 enter end enter d space right enter cmd-i");
    draw(cx);
    editor.read_with(cx, |e, _| {
        assert!(e.review);
        assert_eq!(e.draft.preview().len(), 3);
        let travel = e.draft.layout()[&List::Page(0)][0];
        assert_eq!(
            e.name(e.draft.layout()[&List::Folder(travel, 0)][2]),
            "Lantern"
        );
        assert_eq!(e.name(e.draft.layout()[&List::Dock][1]), "Calls");
    });
    cx.simulate_keystrokes("escape cmd-z cmd-z");
    assert!(editor.read_with(cx, |e, _| e.draft.preview().is_empty()));
}

// GPUI records element bounds only in debug builds.
#[cfg(debug_assertions)]
#[test]
fn click_to_move_between_distant_pages_and_undo_both_edits() {
    let mut app = TestAppContext::single();
    let (editor, cx) = app.add_window_view(Editor::new);
    cx.simulate_resize(size(px(940.), px(786.)));
    let mut click = |id| {
        draw(cx);
        let target = cx
            .debug_bounds(id)
            .unwrap_or_else(|| panic!("missing {id}"));
        cx.simulate_click(target.center(), Default::default());
    };
    for id in [
        "page-7",
        "Page(7)-7",
        "page-0",
        "Page(0)-0",
        "Folder(0)-2",
        "Dock-0",
        "Dock-1",
        "review",
    ] {
        click(id);
    }
    draw(cx);
    editor.read_with(cx, |e, _| {
        assert!(e.review);
        assert_eq!(e.draft.preview().len(), 3);
    });
    for _ in 0..2 {
        let undo = cx.debug_bounds("undo").unwrap().center();
        cx.simulate_click(undo, Default::default());
        draw(cx);
    }
    assert!(editor.read_with(cx, |e, _| e.draft.preview().is_empty()));
}

#[cfg(debug_assertions)]
#[test]
fn dragging_across_a_resize_can_cancel_or_drop_into_a_folder() {
    use gpui::{Modifiers, MouseButton, point};
    let mut app = TestAppContext::single();
    let (editor, cx) = app.add_window_view(Editor::new);
    cx.simulate_resize(size(px(940.), px(786.)));
    draw(cx);
    let left = MouseButton::Left;
    let mods = Modifiers::default();
    let drag = |cx: &mut VisualTestContext| {
        let camera = cx.debug_bounds("Page(0)-3").unwrap().center();
        cx.simulate_mouse_move(camera, None, mods);
        cx.simulate_mouse_down(camera, left, mods);
        cx.simulate_mouse_move(camera + point(px(15.), px(2.)), Some(left), mods);
        draw(cx);
        assert!(cx.update(|_, app| app.has_active_drag()));
    };
    drag(cx);
    cx.simulate_resize(size(px(610.), px(786.)));
    draw(cx);
    assert_eq!(editor.read_with(cx, |e, _| e.columns), 1);
    assert!(cx.update(|_, app| app.has_active_drag()));
    let travel = cx.debug_bounds("Page(0)-0").unwrap().center();
    cx.simulate_keystrokes("escape");
    cx.simulate_mouse_up(travel, left, mods);
    draw(cx);
    assert!(editor.read_with(cx, |e, _| e.selected.is_empty()
        && e.draft.preview().is_empty()));
    drag(cx);
    cx.simulate_mouse_move(travel, Some(left), mods);
    draw(cx);
    cx.simulate_mouse_up(travel, left, mods);
    editor.read_with(cx, |e, _| {
        let folder = e.draft.layout()[&List::Page(0)][0];
        assert_eq!(
            e.name(e.draft.layout()[&List::Folder(folder, 0)][2]),
            "Camera"
        );
    });
}

#[test]
fn vertical_arrows_follow_the_column_beside_a_widget() {
    let mut app = TestAppContext::single();
    let (editor, cx) = app.add_window_view(Editor::new);
    draw(cx);
    cx.simulate_keystrokes("down space");
    editor.read_with(cx, |e, _| assert_eq!(e.name(e.selected[0]), "Music"));
    cx.simulate_keystrokes("up space");
    editor.read_with(cx, |e, _| assert_eq!(e.name(e.selected[1]), "Maps"));
}

#[test]
fn wallpaper_is_checked_by_content_saved_per_phone_and_zoom_stays_in_range() {
    let mut app = TestAppContext::single();
    let (editor, cx) = app.add_window_view(Editor::new);
    let dir = tempfile::tempdir().unwrap();
    let (text, picture) = (dir.path().join("photo.png"), dir.path().join("photo"));
    std::fs::write(&text, "not a picture").unwrap();
    std::fs::write(&picture, b"\x89PNG\r\n\x1a\nsample").unwrap();
    editor.update(cx, |e, cx| {
        let bundled = e.wallpaper.id();
        e.set_wallpaper(&text, cx);
        assert!(e.status.starts_with("Choose") && e.wallpaper.id() == bundled);
        e.set_wallpaper(&picture, cx);
        assert_eq!(e.status, "Wallpaper updated on this Mac");
        let chosen = e.wallpaper.id();
        assert_ne!(chosen, bundled);
        e.load_wallpaper();
        assert_eq!(e.wallpaper.id(), chosen);
        e.set_zoom(9., cx);
        assert_eq!(e.zoom, 1.);
        e.set_zoom(0., cx);
        assert_eq!(e.zoom, board::ZOOM_MIN);
    });
}

#[cfg(debug_assertions)]
#[test]
fn library_apps_park_on_the_shelf_and_widgets_and_pages_move_with_one_undo_each() {
    let mut app = TestAppContext::single();
    let (editor, cx) = app.add_window_view(Editor::new);
    cx.simulate_resize(size(px(1200.), px(786.)));
    cx.simulate_keystrokes("cmd-l cmd-shift-l");
    let unplaced = editor.read_with(cx, |e, _| {
        assert!(e.show_library && e.show_shelf);
        e.draft.layout()[&List::Library].len()
    });
    for id in ["Library-0", "Shelf-0"] {
        draw(cx);
        let target = cx
            .debug_bounds(id)
            .unwrap_or_else(|| panic!("missing {id}"));
        cx.simulate_click(target.center(), Default::default());
    }
    draw(cx);
    editor.update_in(cx, |e, window, cx| {
        assert_eq!(e.draft.layout()[&List::Library].len(), unplaced - 1);
        let parked = e.draft.shelf()[0];
        let widget = *e.draft.layout()[&List::Page(0)]
            .iter()
            .find(|id| e.draft.snapshot().widget(**id))
            .unwrap();
        e.select(widget, cx);
        e.place(
            Position {
                list: List::Shelf,
                index: 1,
            },
            window,
            cx,
        );
        assert_eq!(e.draft.shelf(), [parked, widget]);
        // The App Library takes apps only.
        e.select(widget, cx);
        e.place(
            Position {
                list: List::Library,
                index: 0,
            },
            window,
            cx,
        );
        assert_eq!(e.draft.shelf(), [parked, widget]);
        e.clear(window, cx);
        let first = e.draft.layout()[&List::Page(0)].clone();
        e.move_page(0, 2, window, cx);
        assert_eq!(e.draft.layout()[&List::Page(2)], first);
        assert_eq!(e.status, "Page 1 is now page 3");
        e.history(false, window, cx);
        assert_eq!(e.draft.layout()[&List::Page(0)], first);
    });
    cx.simulate_keystrokes("cmd-z cmd-z");
    assert!(editor.read_with(cx, |e, _| e.draft.preview().is_empty()));
}

#[cfg(debug_assertions)]
#[test]
fn right_click_parks_an_icon_neighbours_slide_and_panels_open_as_sheets() {
    let mut app = TestAppContext::single();
    let (editor, cx) = app.add_window_view(Editor::new);
    cx.simulate_resize(size(px(1200.), px(786.)));
    draw(cx);
    let (index, id) = editor.read_with(cx, |e, _| {
        let ids = &e.draft.layout()[&List::Page(0)];
        let snapshot = e.draft.snapshot();
        let index = ids
            .iter()
            .position(|&id| snapshot.movable(id) && !snapshot.widget(id) && !e.is_folder(id))
            .unwrap();
        (index, ids[index])
    });
    let tile: &'static str = Box::leak(format!("Page(0)-{index}").into_boxed_str());
    let at = cx.debug_bounds(tile).unwrap().center();
    cx.simulate_mouse_down(at, gpui::MouseButton::Right, Default::default());
    cx.simulate_mouse_up(at, gpui::MouseButton::Right, Default::default());
    draw(cx);
    assert!(cx.debug_bounds("popup-remove").is_some());
    let park = cx.debug_bounds("popup-shelf").unwrap().center();
    cx.simulate_click(park, Default::default());
    draw(cx);
    editor.update_in(cx, |e, window, cx| {
        assert!(e.popup.is_none());
        assert_eq!(e.draft.shelf(), [id]);
        // The icon leaves a gap. Nothing else moves.
        assert!(e.draft.layout()[&List::Page(0)][index].is_gap());
        assert!(e.slides.is_empty());
        let menu = e.popup_entries(board::Popup::Page(0));
        let ids: Vec<_> = menu.iter().map(|entry| entry.0).collect();
        assert_eq!(ids, ["popup-right", "popup-close-gaps"]);
        // Closing the gap moves the icons after it up one cell, animated from where they were.
        (menu[1].2)(e, window, cx);
        assert!(!e.draft.layout()[&List::Page(0)][index].is_gap());
        assert!(!e.slides.is_empty());
        assert_eq!(e.status, "Closed the gaps on page 1");
    });
    cx.simulate_keystrokes("cmd-f");
    cx.simulate_input("ma");
    draw(cx);
    assert!(cx.debug_bounds("clear-find").is_some());
    cx.simulate_keystrokes("escape cmd-i");
    draw(cx);
    // The toolbar stays usable above the review sheet.
    let sheet = cx.debug_bounds("changes").unwrap();
    assert!(sheet.top() > cx.debug_bounds("undo").unwrap().bottom());
    cx.simulate_keystrokes("escape cmd-p");
    draw(cx);
    assert!(cx.debug_bounds("close-panel").is_some());
    cx.simulate_keystrokes("escape cmd-z cmd-z");
    assert!(editor.read_with(cx, |e, _| e.draft.preview().is_empty()));
}

fn found(e: &Editor, label: &str) -> Position {
    matches(&e.draft, label)[0]
}

fn cell_of(e: &Editor, id: PlacementId) -> homefolio::Cell {
    let pos = locate(&e.draft, id);
    e.draft.slots(pos.list)[pos.index]
}

#[test]
fn activating_an_app_swaps_it_with_the_selection_and_one_undo_restores_both() {
    let mut app = TestAppContext::single();
    let (editor, cx) = app.add_window_view(Editor::new);
    draw(cx);
    editor.update_in(cx, |e, window, cx| {
        let original = e.draft.layout().clone();
        let cells = e.draft.slots(List::Page(0));
        let (camera, weather) = (found(e, "Camera"), found(e, "Weather"));
        let (a, b) = (e.item(camera).unwrap(), e.item(weather).unwrap());
        e.select(a, cx);
        e.activate(weather, false, false, window, cx);
        assert_eq!(cell_of(e, a), cells[weather.index]);
        assert_eq!(cell_of(e, b), cells[camera.index]);
        assert_eq!(e.draft.preview().len(), 2);
        assert_eq!(e.status, "Camera moved to Page 1, row 3, column 2");
        e.history(false, window, cx);
        assert_eq!(e.draft.layout(), &original);
    });
}

#[test]
fn activating_a_gap_places_the_selection_there_and_moves_nothing_else() {
    let mut app = TestAppContext::single();
    let (editor, cx) = app.add_window_view(Editor::new);
    draw(cx);
    editor.update_in(cx, |e, window, cx| {
        let page = List::Page(0);
        let cells = e.draft.slots(page);
        let index = e.draft.layout()[&page]
            .iter()
            .rposition(|id| id.is_gap())
            .unwrap();
        let gap = Position { list: page, index };
        assert_eq!(e.item(gap), None);
        let camera = e.item(found(e, "Camera")).unwrap();
        e.select(camera, cx);
        e.activate(gap, false, false, window, cx);
        let changes = e.draft.preview();
        assert_eq!(changes.len(), 1);
        assert_eq!(changes[0].id, camera);
        assert_eq!(cell_of(e, camera), cells[index]);
    });
}

#[test]
fn command_down_nudges_the_selected_widget_one_row_and_keeps_focus_on_it() {
    let mut app = TestAppContext::single();
    let (editor, cx) = app.add_window_view(Editor::new);
    draw(cx);
    let (widget, row) = editor.update(cx, |e, cx| {
        let widget = *e.draft.layout()[&List::Page(0)]
            .iter()
            .find(|id| e.draft.snapshot().widget(**id))
            .unwrap();
        e.select(widget, cx);
        (widget, cell_of(e, widget).row)
    });
    cx.simulate_keystrokes("cmd-down");
    editor.update_in(cx, |e, window, cx| {
        assert_eq!(cell_of(e, widget).row, row + 1);
        assert_eq!(e.focused(window), Some(locate(&e.draft, widget)));
        assert_eq!(e.selected, [widget]);
        let camera = e.item(found(e, "Camera")).unwrap();
        e.select(camera, cx);
    });
    cx.simulate_keystrokes("cmd-up");
    editor.read_with(cx, |e, _| {
        assert_eq!(cell_of(e, widget).row, row + 1);
        assert_eq!(e.status, "Select one item on a page to nudge it");
    });
}
