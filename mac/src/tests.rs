use super::*;
use gpui::{TestAppContext, VisualTestContext};
use homefolio::usb::Backdrop::{Home, Lock};

fn draw(cx: &mut VisualTestContext) {
    cx.run_until_parked();
    cx.update(|window, app| window.draw(app).clear(app));
}

// Draw once the folder drawer has finished sliding open or shut.
fn settle(cx: &mut VisualTestContext) {
    draw(cx);
    cx.background_executor
        .advance_clock(std::time::Duration::from_millis(250));
    draw(cx);
}

// A key pressed and released. GPUI presses a focused button on the release.
fn press(cx: &mut VisualTestContext, key: &'static str) {
    cx.simulate_keystrokes(key);
    cx.simulate_event(gpui::KeyUpEvent {
        keystroke: gpui::Keystroke::parse(key).unwrap(),
    });
}

// A key that repeats because it is held down.
fn held(key: &'static str) -> KeyDownEvent {
    KeyDownEvent {
        keystroke: gpui::Keystroke::parse(key).unwrap(),
        is_held: true,
        prefer_character_input: false,
    }
}

// From the toolbar's Review button, which holds the focus when the sheet opens, back to the
// sheet's Apply button. `return_alone_never_applies` shows that this gets there.
const TO_APPLY: &str = "shift-tab shift-tab shift-tab shift-tab shift-tab shift-tab shift-tab";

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

#[cfg(debug_assertions)]
#[test]
fn recovery_requires_separate_confirmations_and_keeps_the_editors_draft() {
    let mut app = TestAppContext::single();
    let (editor, cx) = app.add_window_view(Editor::new);
    cx.simulate_resize(size(px(610.), px(650.)));
    draw(cx);
    cx.simulate_keystrokes("d space right enter cmd-i");
    let before = editor.read_with(cx, |e, _| e.draft.layout().clone());
    let click = |cx: &mut VisualTestContext, id: &'static str| {
        draw(cx);
        let target = cx
            .debug_bounds(id)
            .unwrap_or_else(|| panic!("missing {id}"));
        assert!(target.bottom() <= px(650.));
        cx.simulate_click(target.center(), Default::default());
    };
    draw(cx);
    cx.dispatch_action(Simulate);
    draw(cx);
    assert!(cx.debug_bounds("confirm-apply").is_some());
    assert!(cx.debug_bounds("confirm-restore").is_none());
    cx.simulate_keystrokes("escape");
    assert!(!editor.read_with(cx, |e, _| e.data_root.path().join("Rehearsals").exists()));
    cx.dispatch_action(Simulate);
    click(cx, "confirm-apply");
    click(cx, "review-restore");
    click(cx, "confirm-restore");
    draw(cx);
    assert!(cx.debug_bounds("restore-verified").is_some());
    assert!(cx.debug_bounds("confirm-restore").is_none());
    cx.simulate_keystrokes("escape");
    editor.read_with(cx, |e, _| {
        assert!(e.rehearsal.is_none());
        assert!(e.review);
        assert_eq!(e.draft.layout(), &before);
        assert_eq!(e.draft.preview().len(), 2);
        let mut copies = e.data_root.path().join("Rehearsals").read_dir().unwrap();
        let dir = copies.next().unwrap().unwrap().path();
        assert!(copies.next().is_none());
        assert!(dir.join("before-apply.plist").is_file());
        assert!(dir.join("before-restore.plist").is_file());
    });
}

// GPUI records element bounds only in debug builds.
#[cfg(debug_assertions)]
#[test]
fn click_to_move_between_distant_pages_and_undo_both_edits() {
    let mut app = TestAppContext::single();
    let (editor, cx) = app.add_window_view(Editor::new);
    cx.simulate_resize(size(px(940.), px(786.)));
    let mut click = |id| {
        settle(cx);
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
fn dragging_an_app_and_folder_in_either_direction_previews_swap_above_and_add_below() {
    use gpui::{Modifiers, MouseButton, point};
    let mut app = TestAppContext::single();
    let (editor, cx) = app.add_window_view(Editor::new);
    cx.simulate_resize(size(px(940.), px(786.)));
    let (left, mods) = (MouseButton::Left, Modifiers::default());
    let original = editor.read_with(cx, |e, _| e.draft.layout().clone());
    let page = List::Page(0);
    let (folder, camera) = (original[&page][0], original[&page][3]);
    let last = List::Folder(folder, 1);
    for (from, to) in [("Page(0)-3", "Page(0)-0"), ("Page(0)-0", "Page(0)-3")] {
        for add in [false, true] {
            editor.update(cx, |e, _| e.slides.clear());
            settle(cx);
            let start = cx.debug_bounds(from).unwrap().center();
            let tile = cx.debug_bounds(to).unwrap();
            let upper = tile.center() - point(px(0.), tile.size.height * 0.25);
            let lower = tile.center() + point(px(0.), tile.size.height * 0.25);
            cx.simulate_mouse_move(start, None, mods);
            cx.simulate_mouse_down(start, left, mods);
            cx.simulate_mouse_move(start + point(px(10.), px(2.)), Some(left), mods);
            draw(cx);
            cx.simulate_mouse_move(lower, Some(left), mods);
            draw(cx);
            assert!(cx.debug_bounds("drop-add").unwrap().center().y > tile.center().y);
            cx.simulate_mouse_move(upper, Some(left), mods);
            cx.background_executor
                .advance_clock(std::time::Duration::from_millis(650));
            draw(cx);
            assert!(cx.debug_bounds("drop-swap").unwrap().center().y < tile.center().y);
            assert!(cx.debug_bounds("drop-add").is_none());
            assert!(cx.debug_bounds("status-text").is_none());
            assert!(
                editor.read_with(cx, |e, _| e.open.is_none()),
                "{from} to {to}, add {add}"
            );
            let end = if add { lower } else { upper };
            cx.simulate_mouse_move(end, Some(left), mods);
            draw(cx);
            let status = editor.update(cx, |e, cx| {
                let mut board = board::Board::default();
                board.target = e.hover;
                e.feedback(&mut board, cx.has_active_drag())
            });
            assert!(
                status.starts_with(if add { "Add Camera to Travel" } else { "Swap " }),
                "{status}"
            );
            cx.simulate_mouse_up(end, left, mods);
            let mut expected = original.clone();
            if add {
                expected.get_mut(&page).unwrap()[3] = PlacementId::GAP;
                expected.get_mut(&last).unwrap().push(camera);
            } else {
                expected.get_mut(&page).unwrap().swap(0, 3);
            }
            editor.read_with(cx, |e, _| assert_eq!(e.draft.layout(), &expected));
            if add {
                cx.simulate_keystrokes("escape");
            }
            cx.simulate_keystrokes("cmd-z");
            editor.read_with(cx, |e, _| assert_eq!(e.draft.layout(), &original));
        }
    }
}

#[cfg(debug_assertions)]
#[test]
fn folder_over_a_dock_app_switches_between_insertion_add_and_swap() {
    use gpui::{Modifiers, MouseButton, point};
    let mut app = TestAppContext::single();
    let (editor, cx) = app.add_window_view(Editor::new);
    cx.simulate_resize(size(px(610.), px(650.)));
    draw(cx);
    let (left, mods) = (MouseButton::Left, Modifiers::default());
    let start = cx.debug_bounds("Page(0)-0").unwrap().center();
    let dock = cx.debug_bounds("Dock-0").unwrap();
    cx.simulate_mouse_move(start, None, mods);
    cx.simulate_mouse_down(start, left, mods);
    cx.simulate_mouse_move(start + point(px(10.), px(2.)), Some(left), mods);
    draw(cx);
    let lower = dock.center() + point(px(0.), dock.size.height * 0.25);
    cx.simulate_mouse_move(lower, Some(left), mods);
    draw(cx);
    assert!(cx.debug_bounds("drop-add").is_some());
    cx.simulate_mouse_move(
        lower + point(dock.size.width * 0.4, px(0.)),
        Some(left),
        mods,
    );
    draw(cx);
    assert!(cx.debug_bounds("insert-bar").is_some());
    assert!(cx.debug_bounds("drop-add").is_none());
    let upper = dock.center() - point(px(0.), dock.size.height * 0.25);
    cx.simulate_mouse_move(upper, Some(left), mods);
    draw(cx);
    assert!(cx.debug_bounds("insert-bar").is_none());
    assert!(cx.debug_bounds("drop-swap").is_some());
    cx.simulate_mouse_up(upper, left, mods);
    editor.read_with(cx, |e, _| {
        assert_eq!(e.name(e.draft.layout()[&List::Dock][0]), "Travel");
        assert_eq!(e.name(e.draft.layout()[&List::Page(0)][0]), "Calls");
        assert_eq!(e.draft.preview().len(), 2);
    });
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
        // A drop on a closed folder appends to its last page.
        let folder = e.draft.layout()[&List::Page(0)][0];
        let last = List::Folder(folder, e.draft.folder_pages(folder) - 1);
        assert_eq!(e.name(*e.draft.layout()[&last].last().unwrap()), "Camera");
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

// An invented picture: black on the left half, white on the right, as a BMP.
fn sharp_edge() -> Vec<u8> {
    let (width, height) = (120, 240);
    let pixels: Vec<u8> = (0..width * height)
        .flat_map(|i| {
            let v = if i % width < width / 2 { 0 } else { 255 };
            [v, v, v, 255]
        })
        .collect();
    art::bmp(&pixels, width, height)
}

#[test]
fn the_phone_wallpaper_shows_blurred_so_no_edge_survives() {
    let mut app = TestAppContext::single();
    let (editor, cx) = app.add_window_view(Editor::new);
    editor.update(cx, |e, cx| {
        e.save_phone_wallpaper(Home, sharp_edge(), cx);
        let shown = e.wallpaper.to_image_data(cx.svg_renderer()).unwrap();
        let size = shown.size(0);
        let (width, height) = (size.width.0 as usize, size.height.0 as usize);
        assert!(width >= 200, "stretched back up: {width}");
        let pixels = shown.as_bytes(0).unwrap();
        let value = |x: usize, y: usize| i32::from(pixels[(y * width + x) * 4]);
        let mut steepest = 0;
        for y in 0..height {
            for x in 1..width {
                steepest = steepest.max((value(x, y) - value(x - 1, y)).abs());
            }
        }
        assert!(steepest <= 16, "neighbouring pixels differ by {steepest}");
        // Both sides still show: the colours survive.
        assert!(value(0, height / 2) < 40 && value(width - 1, height / 2) > 215);
    });
}

// An invented picture of sharp black and white vertical stripes, two pixels wide, as a BMP.
fn stripes() -> Vec<u8> {
    let (width, height) = (240, 520);
    let pixels: Vec<u8> = (0..width * height)
        .flat_map(|i| {
            let v = if i % width / 2 % 2 == 0 { 0 } else { 255 };
            [v, v, v, 255]
        })
        .collect();
    art::bmp(&pixels, width, height)
}

#[test]
fn the_lock_screen_wallpaper_stays_sharp_except_its_clock_and_home_bar() {
    let mut app = TestAppContext::single();
    let (editor, cx) = app.add_window_view(Editor::new);
    editor.update(cx, |e, cx| {
        e.save_phone_wallpaper(Lock, stripes(), cx);
        let shown = e.wallpaper.to_image_data(cx.svg_renderer()).unwrap();
        let size = shown.size(0);
        let (width, height) = (size.width.0 as usize, size.height.0 as usize);
        assert_eq!((width, height), (240, 520), "full size, not the soft copy");
        let pixels = shown.as_bytes(0).unwrap();
        let steepest = |row: usize| {
            let value = |x: usize| i32::from(pixels[(row * width + x) * 4]);
            (1..width)
                .map(|x| (value(x) - value(x - 1)).abs())
                .max()
                .unwrap()
        };
        // Status bar, date and clock: no edge survives.
        assert!(steepest(height / 10) <= 16, "{}", steepest(height / 10));
        assert!(steepest(height * 25 / 100) <= 16);
        // The home indicator too.
        assert!(steepest(height - 2) <= 16);
        // The picture itself stays sharp.
        assert_eq!(steepest(height * 6 / 10), 255);
        assert_eq!(steepest(height * 40 / 100), 255);
        // Between, the sharp picture fades in.
        let fade = steepest(height * 30 / 100);
        assert!(16 < fade && fade < 255, "{fade}");
    });
}

#[test]
fn the_phone_wallpaper_is_saved_per_phone_and_zoom_stays_in_range() {
    let mut app = TestAppContext::single();
    let (editor, cx) = app.add_window_view(Editor::new);
    editor.update(cx, |e, cx| {
        let bundled = e.wallpaper.id();
        e.save_phone_wallpaper(Home, sharp_edge(), cx);
        let saved = e.wallpaper.id();
        assert_ne!(saved, bundled);
        let dir = e.data_dir();
        assert!(dir.join("phone-wallpaper").is_file());
        e.load_wallpaper(cx);
        assert_eq!(e.wallpaper.id(), saved);
        // Another phone has its own folder, and none saved yet.
        e.connection.connect_fixture();
        assert_ne!(e.data_dir(), dir);
        e.load_wallpaper(cx);
        assert_eq!(e.wallpaper.id(), bundled);
        e.set_zoom(9., cx);
        assert_eq!(e.zoom, 1.);
        e.set_zoom(0., cx);
        assert_eq!(e.zoom, board::ZOOM_MIN);
    });
}

#[cfg(debug_assertions)]
#[test]
fn the_iphone_wallpaper_always_shows_and_nothing_chooses_another() {
    let mut app = TestAppContext::single();
    let (editor, cx) = app.add_window_view(Editor::new);
    editor.update(cx, |e, cx| {
        let bundled = e.wallpaper.id();
        let dir = e.data_dir();
        // A picture left by an earlier version is ignored and kept on disk.
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("wallpaper"), b"\x89PNG\r\n\x1a\nmac").unwrap();
        e.load_wallpaper(cx);
        assert_eq!(e.wallpaper.id(), bundled);
        // A phone read saves its Home Screen preview, which shows.
        e.save_phone_wallpaper(Home, sharp_edge(), cx);
        let home = e.wallpaper.id();
        assert_ne!(home, bundled);
        assert!(dir.join("phone-wallpaper").is_file());
        e.load_wallpaper(cx);
        assert_eq!(e.wallpaper.id(), home);
        // A Lock Screen preview replaces the blurred Home Screen one, and back.
        e.save_phone_wallpaper(Lock, sharp_edge(), cx);
        assert!(e.wallpaper.id() != home && e.wallpaper.id() != bundled);
        assert!(dir.join("phone-lockscreen").is_file() && !dir.join("phone-wallpaper").exists());
        e.save_phone_wallpaper(Home, sharp_edge(), cx);
        assert_eq!(e.wallpaper.id(), home);
        assert!(!dir.join("phone-lockscreen").exists() && dir.join("phone-wallpaper").is_file());
        assert!(dir.join("wallpaper").is_file());
    });
    // The footer keeps its zoom controls and has no wallpaper control.
    draw(cx);
    assert!(cx.debug_bounds("zoom-out").is_some());
    assert!(cx.debug_bounds("wallpaper").is_none());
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
        assert_eq!(
            ids,
            [
                "popup-add-before",
                "popup-add-after",
                "popup-close-gaps",
                "popup-delete",
                "popup-right"
            ]
        );
        // Closing the gap moves the icons after it up one cell, animated from where they were.
        (menu[2].2)(e, window, cx);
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

#[cfg(debug_assertions)]
#[test]
fn the_plus_tile_adds_a_page_and_the_caption_menu_adds_and_deletes_pages() {
    let mut app = TestAppContext::single();
    let (editor, cx) = app.add_window_view(Editor::new);
    cx.simulate_resize(size(px(1200.), px(786.)));
    draw(cx);
    // At the smallest zoom every page and the "+" tile fit in the strip.
    let count = editor.update(cx, |e, cx| {
        e.set_zoom(0., cx);
        e.draft.page_count()
    });
    draw(cx);
    let add = cx.debug_bounds("add-page").unwrap();
    cx.simulate_click(add.center(), Default::default());
    draw(cx);
    editor.update_in(cx, |e, window, cx| {
        let added = List::Page(count);
        assert_eq!(e.draft.page_count(), count + 1);
        assert!(e.draft.layout()[&added].iter().all(|id| id.is_gap()));
        assert_eq!(e.active, added);
        assert_eq!(
            e.focused(window),
            Some(Position {
                list: added,
                index: 0
            })
        );

        // The second page holds protected records. Its delete entry does nothing.
        let menu = e.popup_entries(board::Popup::Page(1));
        let (_, label, run) = menu
            .iter()
            .find(|entry| entry.0 == "popup-delete-protected")
            .unwrap();
        assert_eq!(
            label,
            "Delete page · This page holds an item Homefolio cannot move"
        );
        let revision = e.draft.revision();
        run(e, window, cx);
        assert_eq!(e.draft.revision(), revision);

        // Deleting the last page focuses the page before it.
        let menu = e.popup_entries(board::Popup::Page(count));
        let ids: Vec<_> = menu.iter().map(|entry| entry.0).collect();
        assert_eq!(
            ids,
            [
                "popup-add-before",
                "popup-add-after",
                "popup-close-gaps",
                "popup-delete",
                "popup-left"
            ]
        );
        (menu[3].2)(e, window, cx);
        assert_eq!(e.draft.page_count(), count);
        let at = Position {
            list: List::Page(count - 1),
            index: 0,
        };
        assert_eq!(e.focused(window), Some(at));

        // Add before the first page, then delete it: focus stays at that index.
        let menu = e.popup_entries(board::Popup::Page(0));
        (menu[0].2)(e, window, cx);
        assert!(
            e.draft.layout()[&List::Page(0)]
                .iter()
                .all(|id| id.is_gap())
        );
        let delete = |e: &Editor, n| {
            let menu = e.popup_entries(board::Popup::Page(n));
            menu.into_iter()
                .find(|entry| entry.0 == "popup-delete")
                .unwrap()
                .2
        };
        delete(e, 0)(e, window, cx);
        assert_eq!(e.draft.page_count(), count);
        let at = Position {
            list: List::Page(0),
            index: 0,
        };
        assert_eq!(e.focused(window), Some(at));
        // Deleting a page with items sends them to the shelf in one undoable step.
        let items = e.draft.layout()[&List::Page(0)]
            .iter()
            .filter(|id| !id.is_gap())
            .count();
        let before = e.draft.layout().clone();
        delete(e, 0)(e, window, cx);
        assert_eq!(e.draft.shelf().len(), items);
        e.history(false, window, cx);
        assert_eq!(e.draft.layout(), &before);
    });
    // With a phone ready, the Apply sheet says that iOS may not keep empty cells and pages.
    editor.update_in(cx, |e, window, cx| {
        move_into_empty_space(e, window, cx);
        e.connection.connect_fixture();
    });
    cx.simulate_keystrokes("cmd-i");
    draw(cx);
    assert!(cx.debug_bounds("apply-note").is_some());
    editor.read_with(cx, |e, _| {
        let note = e.apply_note().unwrap();
        assert!(note.ends_with("iOS may close gaps or remove empty pages."));
    });
}

#[cfg(debug_assertions)]
#[test]
fn a_dragged_caption_shows_a_bar_where_it_will_land_and_drops_there() {
    use gpui::{Modifiers, MouseButton, point};
    let mut app = TestAppContext::single();
    let (editor, cx) = app.add_window_view(Editor::new);
    cx.simulate_resize(size(px(1200.), px(786.)));
    editor.update(cx, |e, cx| e.set_zoom(0., cx));
    draw(cx);
    let (left, mods) = (MouseButton::Left, Modifiers::default());
    let first = editor.read_with(cx, |e, _| e.draft.layout()[&List::Page(0)].clone());
    // An open drawer closes when a caption is dragged, so the pages hold still.
    editor.update_in(cx, |e, window, cx| e.toggle_folder(travel(e), window, cx));
    settle(cx);
    let from = cx.debug_bounds("caption-0").unwrap().center();
    cx.simulate_mouse_move(from, None, mods);
    cx.simulate_mouse_down(from, left, mods);
    cx.simulate_mouse_move(from + point(px(15.), px(0.)), Some(left), mods);
    settle(cx);
    assert!(cx.update(|_, app| app.has_active_drag()));
    assert_eq!(editor.read_with(cx, |e, _| e.open), None);
    // Right of the middle of page 3: the bar sits after it, before page 4.
    let over = cx.debug_bounds("caption-2").unwrap().center() + point(px(10.), px(0.));
    cx.simulate_mouse_move(over, Some(left), mods);
    draw(cx);
    assert_eq!(editor.read_with(cx, |e, _| e.page_drop), Some(3));
    let bar = cx.debug_bounds("page-drop").unwrap();
    assert_eq!(bar.size.width, px(3.));
    assert!(bar.left() > cx.debug_bounds("caption-2").unwrap().right());
    assert!(bar.right() < cx.debug_bounds("caption-3").unwrap().left());
    cx.simulate_mouse_up(over, left, mods);
    draw(cx);
    editor.read_with(cx, |e, _| {
        assert_eq!(e.draft.layout()[&List::Page(2)], first);
        assert_eq!(e.page_drop, None);
        assert_eq!(e.status, "Page 1 is now page 3");
    });
    assert!(cx.debug_bounds("page-drop").is_none());
}

#[cfg(debug_assertions)]
#[test]
fn a_dragged_widget_outlines_its_landing_footprint_and_a_refused_cell_shows_a_lock() {
    use gpui::{Modifiers, MouseButton, point};
    let mut app = TestAppContext::single();
    let (editor, cx) = app.add_window_view(Editor::new);
    cx.simulate_resize(size(px(1280.), px(800.)));
    draw(cx);
    let (left, mods) = (MouseButton::Left, Modifiers::default());
    let page = List::Page(0);
    // The small widget and the cell just below its footprint.
    let (widget, from, at, to) = editor.read_with(cx, |e, _| {
        let at = e.draft.layout()[&page]
            .iter()
            .position(|id| e.draft.snapshot().widget(*id))
            .unwrap();
        let widget = e.draft.layout()[&page][at];
        let from = cell_of(e, widget);
        let index = e
            .draft
            .slots(page)
            .iter()
            .position(|c| c.row == from.row + from.height && c.column == from.column)
            .unwrap();
        (widget, from, at, Position { list: page, index })
    });
    let landing = editor.read_with(cx, |e, _| {
        let next = e.draft.proposed(&[widget], to).unwrap();
        let index = next[&page].iter().position(|&id| id == widget).unwrap();
        e.draft.cells(page, &next[&page])[index]
    });
    let tile = cx.debug_bounds(format!("Page(0)-{at}").leak()).unwrap();
    let (pitch, cell_h) = (
        tile.size.width / from.width as f32,
        tile.size.height / from.height as f32,
    );
    // Grabbed in its top-left cell, so the card's top-left cell follows the pointer's cell.
    let start = tile.origin + point(pitch * 0.5, cell_h * 0.5);
    cx.simulate_mouse_move(start, None, mods);
    cx.simulate_mouse_down(start, left, mods);
    cx.simulate_mouse_move(start + point(px(15.), px(2.)), Some(left), mods);
    draw(cx);
    let over = cx
        .debug_bounds(format!("Page(0)-{}", to.index).leak())
        .unwrap()
        .center();
    cx.simulate_mouse_move(over, Some(left), mods);
    draw(cx);
    let outline = cx
        .debug_bounds(format!("outline-{widget:?}").leak())
        .expect("outline while dragging");
    let expect_x = tile.origin.x + pitch * (landing.column as f32 - from.column as f32);
    let expect_y = tile.origin.y + cell_h * (landing.row as f32 - from.row as f32);
    let near = |a: gpui::Pixels, b: gpui::Pixels| (f32::from(a) - f32::from(b)).abs() < 0.5;
    assert!(near(outline.origin.x, expect_x), "{outline:?}");
    assert!(near(outline.origin.y, expect_y), "{outline:?}");
    assert!(near(outline.size.width, tile.size.width));
    assert!(near(outline.size.height, tile.size.height));
    // The outline does not swallow the drop: the widget lands where it showed.
    cx.simulate_mouse_up(over, left, mods);
    draw(cx);
    editor.read_with(cx, |e, _| assert_eq!(cell_of(e, widget), landing));
    assert!(
        cx.debug_bounds(format!("outline-{widget:?}").leak())
            .is_none()
    );

    // A protected record refuses the widget: a dashed outline with a lock.
    let fixed = editor.update(cx, |e, cx| {
        e.select(widget, cx);
        let index = e.draft.layout()[&List::Page(1)]
            .iter()
            .position(|&id| !id.is_gap() && !e.draft.snapshot().movable(id))
            .unwrap();
        format!("Page(1)-{index}")
    });
    draw(cx);
    let over = cx
        .debug_bounds(fixed.leak())
        .expect("page 2 on screen")
        .center();
    cx.simulate_mouse_move(over, None, mods);
    draw(cx);
    let refused = cx.debug_bounds("outline-refused").expect("refused outline");
    assert!(near(refused.size.width, tile.size.width));
    assert!(near(refused.size.height, tile.size.height));
    assert!(
        cx.debug_bounds(format!("outline-{widget:?}").leak())
            .is_none()
    );

    // A keyboard target shows the outline too.
    editor.update_in(cx, |e, window, cx| {
        e.hover = None;
        let index = e.draft.layout()[&page]
            .iter()
            .position(|id| id.is_gap())
            .unwrap();
        window.focus(&e.focus[&page][index], cx);
    });
    draw(cx);
    assert!(
        cx.debug_bounds(format!("outline-{widget:?}").leak())
            .is_some()
    );
}

#[cfg(debug_assertions)]
#[test]
fn a_widget_reads_as_its_app_and_keeps_its_shape_on_the_shelf() {
    let mut app = TestAppContext::single();
    let (editor, cx) = app.add_window_view(Editor::new);
    cx.simulate_resize(size(px(1280.), px(800.)));
    draw(cx);
    editor.update(cx, |e, cx| {
        let page = List::Page(1);
        let stack = e.draft.layout()[&page][0];
        assert_eq!(e.name(stack), "Tickets");
        let pos = Position {
            list: page,
            index: 0,
        };
        let label = e.label(pos, &e.draft.slots(page)[0]);
        assert!(label.contains("widget, Medium"), "{label}");
        assert_eq!(label, "Tickets widget, Medium, Page 2, row 1, column 1");
        // Camera takes the stack's cell, so the protected records after it keep their place
        // in the page's list.
        let mut next = e.draft.layout().clone();
        let ids = next.get_mut(&page).unwrap();
        let camera = ids[3];
        ids[3] = PlacementId::GAP;
        ids.splice(..1, [camera].into_iter().chain([PlacementId::GAP; 7]));
        next.get_mut(&List::Shelf).unwrap().push(stack);
        e.draft.replace_layout(next).unwrap();
        e.sync_slots(cx);
        e.show_shelf = true;
    });
    draw(cx);
    // A 4 × 2 widget draws two panel cells wide and one high.
    let tile = cx.debug_bounds("Shelf-0").unwrap();
    assert_eq!(tile.size.width, px(2. * board::PANEL));
    let height = f32::from(tile.size.height) - (board::PANEL * board::ROW + 2.);
    assert!(height.abs() < 0.1, "{tile:?}");
}

#[cfg(debug_assertions)]
#[test]
fn a_widget_dragged_one_row_or_one_column_within_its_own_tile_moves_there() {
    use gpui::{Modifiers, MouseButton, point};
    let mut app = TestAppContext::single();
    let (editor, cx) = app.add_window_view(Editor::new);
    cx.simulate_resize(size(px(1280.), px(800.)));
    draw(cx);
    let (left, mods) = (MouseButton::Left, Modifiers::default());
    let page = List::Page(0);
    let widget = editor.read_with(cx, |e, _| {
        *e.draft.layout()[&page]
            .iter()
            .find(|id| e.draft.snapshot().widget(**id))
            .unwrap()
    });
    let near = |a: gpui::Pixels, b: gpui::Pixels| (f32::from(a) - f32::from(b)).abs() < 0.5;
    for (rows, columns) in [(1, 0), (0, 1)] {
        // Measure the tile where it rests, not mid-slide from the last move.
        editor.update(cx, |e, _| e.slides.clear());
        draw(cx);
        let (from, at) = editor.read_with(cx, |e, _| {
            (cell_of(e, widget), locate(&e.draft, widget).index)
        });
        let tile = cx.debug_bounds(format!("Page(0)-{at}").leak()).unwrap();
        let pitch = tile.size.width / from.width as f32;
        let cell_h = tile.size.height / from.height as f32;
        // Grab the top-left cell, then point at the next cell down or right, still inside the
        // widget's own tile.
        let start = tile.origin + point(pitch * 0.3, cell_h * 0.3);
        let over = start + point(pitch * columns as f32, cell_h * rows as f32);
        cx.simulate_mouse_move(start, None, mods);
        cx.simulate_mouse_down(start, left, mods);
        cx.simulate_mouse_move(start + point(px(4.), px(2.)), Some(left), mods);
        draw(cx);
        cx.simulate_mouse_move(over, Some(left), mods);
        draw(cx);
        let outline = cx
            .debug_bounds(format!("outline-{widget:?}").leak())
            .expect("landing outline over its own tile");
        assert!(near(
            outline.origin.x,
            tile.origin.x + pitch * columns as f32
        ));
        assert!(near(outline.origin.y, tile.origin.y + cell_h * rows as f32));
        cx.simulate_mouse_up(over, left, mods);
        draw(cx);
        editor.read_with(cx, |e, _| {
            let to = cell_of(e, widget);
            assert_eq!(
                (to.row, to.column),
                (from.row + rows, from.column + columns)
            );
            assert_eq!(e.anchor, None);
        });
    }
}

#[test]
fn a_widget_on_a_widget_and_an_app_on_a_widget_explain_themselves() {
    let mut app = TestAppContext::single();
    let (editor, cx) = app.add_window_view(Editor::new);
    draw(cx);
    editor.update_in(cx, |e, window, cx| {
        let widget = |e: &Editor, page| {
            let list = List::Page(page);
            let index = e.draft.layout()[&list]
                .iter()
                .position(|id| e.draft.snapshot().widget(*id))
                .unwrap();
            (e.draft.layout()[&list][index], Position { list, index })
        };
        let (small, _) = widget(e, 0);
        let (_, medium) = widget(e, 1);
        e.select(small, cx);
        e.place(medium, window, cx);
        assert_eq!(
            e.status,
            "Widgets cannot overlap. Choose cells without a widget."
        );
        let camera = e.item(found(e, "Camera")).unwrap();
        e.selected = vec![camera];
        e.place(medium, window, cx);
        assert_eq!(
            e.status,
            "Widgets cannot be swapped under. Move the widget instead."
        );
    });
}

#[test]
fn command_arrows_do_nothing_while_find_or_the_review_is_open() {
    let mut app = TestAppContext::single();
    let (editor, cx) = app.add_window_view(Editor::new);
    draw(cx);
    let (widget, before) = editor.read_with(cx, |e, _| {
        let widget = *e.draft.layout()[&List::Page(0)]
            .iter()
            .find(|id| e.draft.snapshot().widget(**id))
            .unwrap();
        (widget, e.draft.layout().clone())
    });
    for open in ["find", "review"] {
        editor.update(cx, |e, _| {
            e.selected = vec![widget];
            match open {
                "find" => e.query = Some(String::new()),
                _ => e.review = true,
            }
        });
        cx.simulate_keystrokes("cmd-down cmd-right cmd-alt-right");
        editor.update(cx, |e, _| {
            assert_eq!(e.draft.layout(), &before, "{open}");
            e.query = None;
            e.review = false;
        });
    }
    cx.simulate_keystrokes("cmd-down");
    editor.read_with(cx, |e, _| assert_ne!(e.draft.layout(), &before));
}

#[cfg(debug_assertions)]
#[test]
fn a_caption_dropped_outside_the_strip_leaves_no_insertion_bar() {
    use gpui::{Modifiers, MouseButton, point};
    let mut app = TestAppContext::single();
    let (editor, cx) = app.add_window_view(Editor::new);
    cx.simulate_resize(size(px(1200.), px(786.)));
    editor.update(cx, |e, cx| e.set_zoom(0., cx));
    draw(cx);
    let (left, mods) = (MouseButton::Left, Modifiers::default());
    let from = cx.debug_bounds("caption-0").unwrap().center();
    cx.simulate_mouse_move(from, None, mods);
    cx.simulate_mouse_down(from, left, mods);
    cx.simulate_mouse_move(from + point(px(15.), px(0.)), Some(left), mods);
    draw(cx);
    let over = cx.debug_bounds("caption-2").unwrap().center();
    cx.simulate_mouse_move(over, Some(left), mods);
    draw(cx);
    assert!(cx.debug_bounds("page-drop").is_some());
    // Over the toolbar, outside the strip.
    let outside = point(px(600.), px(8.));
    cx.simulate_mouse_move(outside, Some(left), mods);
    cx.simulate_mouse_up(outside, left, mods);
    draw(cx);
    assert!(!cx.update(|_, app| app.has_active_drag()));
    assert!(cx.debug_bounds("page-drop").is_none());
}

#[cfg(debug_assertions)]
#[test]
fn an_app_dropped_on_the_left_edge_of_another_inserts_before_it() {
    use gpui::{Modifiers, MouseButton, point};
    let mut app = TestAppContext::single();
    let (editor, cx) = app.add_window_view(Editor::new);
    cx.simulate_resize(size(px(1280.), px(800.)));
    draw(cx);
    let (left, mods) = (MouseButton::Left, Modifiers::default());
    let (camera, weather, podcasts, at) = editor.read_with(cx, |e, _| {
        let id = |name| e.item(found(e, name)).unwrap();
        let at = found(e, "Weather").index;
        (id("Camera"), id("Weather"), id("Podcasts"), at)
    });
    let start = cx.debug_bounds("Page(0)-3").unwrap().center();
    let tile = cx.debug_bounds(format!("Page(0)-{at}").leak()).unwrap();
    let edge = tile.origin + point(tile.size.width * 0.1, tile.size.height * 0.5);
    cx.simulate_mouse_move(start, None, mods);
    cx.simulate_mouse_down(start, left, mods);
    cx.simulate_mouse_move(start + point(px(6.), px(2.)), Some(left), mods);
    draw(cx);
    cx.simulate_mouse_move(edge, Some(left), mods);
    draw(cx);
    assert!(cx.debug_bounds("insert-bar").is_some());
    assert!(
        cx.debug_bounds(format!("outline-{weather:?}").leak())
            .is_some()
    );
    let status = editor.update(cx, |e, cx| {
        let mut board = board::Board::default();
        board.target = e.hover;
        e.feedback(&mut board, cx.has_active_drag())
    });
    assert_eq!(status, "Insert Camera before Weather · shifts 5");
    assert!(cx.debug_bounds("status-text").is_some());
    cx.simulate_mouse_up(edge, left, mods);
    draw(cx);
    editor.read_with(cx, |e, _| {
        let cell = |id| {
            let c = cell_of(e, id);
            (c.row, c.column)
        };
        assert_eq!(cell(camera), (2, 1));
        assert_eq!(cell(weather), (2, 2));
        assert_eq!(cell(podcasts), (3, 2));
        assert_eq!(e.draft.preview().len(), 6);
        assert_eq!(e.zone, None);
    });
    // Moving up the center swaps instead of inserting.
    cx.simulate_keystrokes("cmd-z");
    editor.update(cx, |e, _| e.slides.clear());
    draw(cx);
    let tile = cx.debug_bounds(format!("Page(0)-{at}").leak()).unwrap();
    cx.simulate_mouse_move(start, None, mods);
    cx.simulate_mouse_down(start, left, mods);
    cx.simulate_mouse_move(start + point(px(6.), px(2.)), Some(left), mods);
    draw(cx);
    let top = tile.center() - point(px(0.), tile.size.height * 0.25);
    cx.simulate_mouse_move(top, Some(left), mods);
    draw(cx);
    assert!(cx.debug_bounds("insert-bar").is_none());
    assert!(cx.debug_bounds("drop-swap").is_some());
    cx.simulate_mouse_up(top, left, mods);
    editor.read_with(cx, |e, _| {
        assert_eq!(e.draft.preview().len(), 2);
        assert_eq!(cell_of(e, weather).row, 1);
    });
}

#[test]
fn option_return_inserts_the_selection_before_the_focused_item() {
    let mut app = TestAppContext::single();
    let (editor, cx) = app.add_window_view(Editor::new);
    draw(cx);
    editor.update_in(cx, |e, window, cx| {
        let camera = e.item(found(e, "Camera")).unwrap();
        e.select(camera, cx);
        let weather = found(e, "Weather");
        e.go(weather, window, cx);
    });
    cx.simulate_keystrokes("alt-enter");
    editor.read_with(cx, |e, _| {
        let camera = e.item(found(e, "Camera")).unwrap();
        let c = cell_of(e, camera);
        assert_eq!((c.row, c.column), (2, 1));
        assert_eq!(e.draft.preview().len(), 6);
    });
}

#[cfg(debug_assertions)]
#[test]
fn a_dragged_widget_shows_its_card_under_the_pointer_where_it_was_grabbed() {
    use gpui::{Modifiers, MouseButton, point};
    let mut app = TestAppContext::single();
    let (editor, cx) = app.add_window_view(Editor::new);
    cx.simulate_resize(size(px(1280.), px(800.)));
    draw(cx);
    let (left, mods) = (MouseButton::Left, Modifiers::default());
    // The medium widget on page 2, grabbed near its bottom-right corner.
    let at = editor.read_with(cx, |e, _| {
        e.draft.layout()[&List::Page(1)]
            .iter()
            .position(|id| e.draft.snapshot().size(*id) == (4, 2))
            .unwrap()
    });
    let tile = cx.debug_bounds(format!("Page(1)-{at}").leak()).unwrap();
    let start = tile.origin + point(tile.size.width * 0.9, tile.size.height * 0.8);
    cx.simulate_mouse_move(start, None, mods);
    cx.simulate_mouse_down(start, left, mods);
    let moved = start + point(px(5.), px(3.));
    cx.simulate_mouse_move(moved, Some(left), mods);
    draw(cx);
    let grab = editor.read_with(cx, |e, _| e.grab);
    let over = moved + point(px(-120.), px(40.));
    cx.simulate_mouse_move(over, Some(left), mods);
    draw(cx);
    let preview = cx.debug_bounds("drag-preview").expect("drag preview");
    let near = |a: gpui::Pixels, b: gpui::Pixels| (f32::from(a) - f32::from(b)).abs() < 0.5;
    assert!(near(preview.size.width, tile.size.width), "{preview:?}");
    assert!(near(preview.size.height, tile.size.height), "{preview:?}");
    assert!(near(preview.origin.x, over.x - grab.x), "{preview:?}");
    assert!(near(preview.origin.y, over.y - grab.y), "{preview:?}");
    // One row down from where it was grabbed aims the card's top-left cell one row down, not
    // the cell under the pointer.
    let down = moved + point(px(0.), tile.size.height / 2.);
    cx.simulate_mouse_move(down, Some(left), mods);
    draw(cx);
    let anchor = editor.read_with(cx, |e, _| e.anchor);
    assert_eq!(anchor, Some((List::Page(1), 1, 0)));
    cx.simulate_mouse_up(over, left, mods);
}

#[cfg(debug_assertions)]
#[test]
fn the_caption_button_opens_the_page_menu_and_command_delete_deletes_the_page() {
    let mut app = TestAppContext::single();
    let (editor, cx) = app.add_window_view(Editor::new);
    cx.simulate_resize(size(px(1280.), px(800.)));
    draw(cx);
    let button = cx
        .debug_bounds("page-menu-1")
        .expect("visible page menu button");
    cx.simulate_click(button.center(), Default::default());
    draw(cx);
    assert!(cx.debug_bounds("popup-delete-protected").is_some());
    assert!(cx.debug_bounds("popup-add-after").is_some());
    cx.simulate_keystrokes("escape");
    // Page 2 holds protected records: Command-Delete explains and keeps it.
    cx.simulate_keystrokes("2 cmd-backspace");
    let count = editor.read_with(cx, |e, _| {
        assert_eq!(e.status, board::PROTECTED_PAGE);
        e.draft.page_count()
    });
    // With an item selected, Command-Delete does nothing.
    cx.simulate_keystrokes("1 space cmd-backspace");
    editor.read_with(cx, |e, _| {
        assert_eq!(e.draft.page_count(), count);
        assert_eq!(e.selected.len(), 1);
    });
    cx.simulate_keystrokes("escape cmd-backspace");
    editor.read_with(cx, |e, _| {
        assert_eq!(e.draft.page_count(), count - 1);
        assert!(e.status.starts_with("Deleted page 1"));
    });
    cx.simulate_keystrokes("cmd-z");
    editor.read_with(cx, |e, _| assert_eq!(e.draft.page_count(), count));
}

#[cfg(debug_assertions)]
#[test]
fn the_layout_changed_dialog_keeps_the_draft_on_esc_and_on_keep_draft() {
    let mut app = TestAppContext::single();
    let (editor, cx) = app.add_window_view(Editor::new);
    draw(cx);
    editor.update_in(cx, move_camera);
    // The state a read leaves when the iPhone's layout differs from an edited draft's. No
    // read runs here: the answers under test never start one.
    let ask = |cx: &mut VisualTestContext| {
        editor.update(cx, |e, cx| {
            e.connection.connect_fixture();
            e.confirm_read = true;
            cx.notify();
        });
        draw(cx);
    };
    ask(cx);
    assert!(cx.debug_bounds("keep-draft").is_some());
    assert!(cx.debug_bounds("load-iphone-layout").is_some());
    // It needs an answer: no Done button, and other keys do nothing behind it.
    assert!(cx.debug_bounds("close-panel").is_none());
    cx.simulate_keystrokes("cmd-z cmd-i");
    editor.read_with(cx, |e, _| {
        assert!(e.confirm_read && !e.review);
        assert_eq!(e.read_loss(), "Loading it replaces 1 unsaved change.");
    });
    // It can appear while you type, so Return alone, a repeat of ⌘Return and ⇧⌘Return load
    // nothing. A click and ⌘Return do, by reading the iPhone, so neither is sent here.
    press(cx, "enter");
    // Its Load button holds the focus, and Space would press a focused button.
    press(cx, "space");
    cx.simulate_event(held("cmd-enter"));
    cx.simulate_keystrokes("cmd-shift-enter");
    editor.read_with(cx, |e, _| {
        assert!(e.confirm_read && !e.connection.busy());
        assert_eq!(e.draft.preview().len(), 1);
    });
    cx.simulate_keystrokes("escape");
    draw(cx);
    assert!(cx.debug_bounds("keep-draft").is_none());
    // Keeping the draft ends the session, so the toolbar offers Read iPhone again.
    assert!(cx.debug_bounds("read").is_some());
    editor.read_with(cx, |e, _| {
        assert!(!e.confirm_read && !e.connection.busy() && !e.connection.ready());
        assert_eq!(e.draft.preview().len(), 1);
    });
    ask(cx);
    let keep = cx.debug_bounds("keep-draft").unwrap();
    cx.simulate_click(keep.center(), Default::default());
    editor.read_with(cx, |e, _| {
        assert!(!e.confirm_read && !e.connection.busy() && !e.connection.ready());
        assert_eq!(e.draft.preview().len(), 1);
    });
    // An undone edit leaves no changes, but a history that loading would clear.
    cx.simulate_keystrokes("cmd-z");
    editor.read_with(cx, |e, _| {
        assert!(e.draft.preview().is_empty());
        assert_eq!(
            e.read_loss(),
            "Loading it clears this draft's undo history."
        );
    });
}

#[cfg(debug_assertions)]
#[test]
fn a_read_shows_one_loading_indicator_until_icons_arrive_or_eight_seconds_pass() {
    let mut app = TestAppContext::single();
    let (editor, cx) = app.add_window_view(Editor::new);
    cx.simulate_resize(size(px(1280.), px(800.)));
    draw(cx);
    assert!(cx.debug_bounds("Page(0)-0").is_some());
    assert!(cx.debug_bounds("loading").is_none());
    // A fake read: a new layout arrived and none of its 7 icon requests are answered yet.
    let start = |cx: &mut VisualTestContext| {
        editor.update(cx, |e, cx| {
            let now = cx.background_executor().now();
            e.connection.loading = Some((now, 0, 7));
            cx.notify();
        });
        draw(cx);
    };
    start(cx);
    assert!(cx.debug_bounds("loading").is_some());
    assert!(cx.debug_bounds("Page(0)-0").is_none());
    assert!(cx.debug_bounds("read").is_some(), "the toolbar stays");
    editor.update(cx, |e, cx| {
        e.connection.loading.as_mut().unwrap().1 = 7;
        cx.notify();
    });
    draw(cx);
    assert!(cx.debug_bounds("loading").is_none());
    assert!(cx.debug_bounds("Page(0)-0").is_some());
    // Late icons do not hold the pages back past the cap.
    start(cx);
    cx.background_executor
        .advance_clock(std::time::Duration::from_secs(8));
    editor.update(cx, |_, cx| cx.notify());
    draw(cx);
    assert!(cx.debug_bounds("Page(0)-0").is_some());
    // Esc shows the pages at once.
    start(cx);
    cx.simulate_keystrokes("escape");
    draw(cx);
    assert!(cx.debug_bounds("Page(0)-0").is_some());
}

fn travel(e: &Editor) -> PlacementId {
    e.draft.layout()[&List::Page(0)][0]
}

#[cfg(debug_assertions)]
#[test]
fn an_open_folder_slides_the_pages_apart_and_its_drawer_stays_usable() {
    use gpui::{Modifiers, MouseButton, point};
    let mut app = TestAppContext::single();
    let (editor, cx) = app.add_window_view(Editor::new);
    cx.simulate_resize(size(px(1280.), px(800.)));
    draw(cx);
    let (left, mods) = (MouseButton::Left, Modifiers::default());
    let tile = cx.debug_bounds("Page(0)-0").unwrap();
    let next = cx.debug_bounds("Page(1)-0").unwrap();
    cx.simulate_click(tile.center(), mods);
    draw(cx);
    // Halfway through the slide the next page is on its way right.
    cx.background_executor
        .advance_clock(std::time::Duration::from_millis(40));
    draw(cx);
    let moving = cx.debug_bounds("Page(1)-0").unwrap();
    settle(cx);
    let (folder, bus, gap) = editor.read_with(cx, |e, _| {
        let folder = travel(e);
        assert_eq!(e.open, Some((folder, 0)));
        let page = &e.draft.layout()[&List::Page(0)];
        let gap = page.iter().rposition(|id| id.is_gap()).unwrap();
        (folder, e.draft.layout()[&List::Folder(folder, 0)][1], gap)
    });
    let drawer = cx.debug_bounds("folder-panel").expect("drawer");
    let shifted = cx.debug_bounds("Page(1)-0").unwrap();
    assert!(moving.left() > next.left() && moving.left() < shifted.left());
    // Between page 1 and page 2, linked to the folder's row, with page 1 unmoved.
    assert_eq!(cx.debug_bounds("Page(0)-0"), Some(tile));
    let screen_right = cx.debug_bounds("Page(0)-3").unwrap().right();
    assert!(drawer.left() > screen_right, "{drawer:?}");
    assert!(shifted.left() > drawer.right(), "{shifted:?} {drawer:?}");
    let link = cx.debug_bounds("folder-link").expect("link");
    assert!(link.right() <= drawer.left() + px(1.) && link.left() < drawer.left());
    assert!(link.top() > tile.top() && link.bottom() < tile.bottom());
    assert!(drawer.contains(&cx.debug_bounds("Folder(0)-0").unwrap().center()));
    // Drag the second app out of the drawer to an empty page cell.
    let from = cx.debug_bounds("Folder(0)-1").unwrap().center();
    let to = cx
        .debug_bounds(format!("Page(0)-{gap}").leak())
        .unwrap()
        .center();
    cx.simulate_mouse_move(from, None, mods);
    cx.simulate_mouse_down(from, left, mods);
    cx.simulate_mouse_move(from + point(px(6.), px(2.)), Some(left), mods);
    draw(cx);
    cx.simulate_mouse_move(to, Some(left), mods);
    draw(cx);
    cx.simulate_mouse_up(to, left, mods);
    draw(cx);
    editor.read_with(cx, |e, _| {
        assert_eq!(e.draft.layout()[&List::Page(0)][gap], bus);
        // Clicking elsewhere on a page leaves the folder open.
        assert_eq!(e.open, Some((folder, 0)));
    });
    let close = cx.debug_bounds("folder-close").unwrap().center();
    cx.simulate_click(close, mods);
    settle(cx);
    assert!(cx.debug_bounds("folder-panel").is_none());
    // Closing puts the pages back where they were.
    assert_eq!(cx.debug_bounds("Page(1)-0"), Some(next));
    editor.update_in(cx, |e, window, _| {
        assert_eq!(e.open, None);
        assert_eq!(e.focused(window), Some(locate(&e.draft, folder)));
    });
    // A second click on the tile opens it, a third closes it.
    for open in [true, false] {
        cx.simulate_click(tile.center(), mods);
        settle(cx);
        assert_eq!(cx.debug_bounds("folder-panel").is_some(), open);
    }
}

// Every tile drawn on a page or a dock copy.
#[cfg(debug_assertions)]
fn page_tiles(
    editor: &gpui::Entity<Editor>,
    cx: &mut VisualTestContext,
) -> Vec<gpui::Bounds<gpui::Pixels>> {
    let names = editor.read_with(cx, |e, _| {
        let mut names = Vec::new();
        for list in layout::pages(&e.draft, List::Page(0)) {
            let n = layout::page_number(list);
            names.extend((0..=e.draft.layout()[&list].len()).map(|i| format!("Page({n})-{i}")));
            names.extend((0..e.draft.layout()[&List::Dock].len()).map(|i| format!("Dock@{n}-{i}")));
        }
        names.extend((0..e.draft.layout()[&List::Dock].len()).map(|i| format!("Dock-{i}")));
        names
    });
    names
        .into_iter()
        .filter_map(|name| cx.debug_bounds(name.leak()))
        .collect()
}

#[cfg(debug_assertions)]
#[test]
fn no_page_tile_overlaps_an_open_drawer_at_full_or_half_zoom() {
    use gpui::Modifiers;
    let mut app = TestAppContext::single();
    let (editor, cx) = app.add_window_view(Editor::new);
    cx.simulate_resize(size(px(1280.), px(800.)));
    for zoom in [1., 0.5] {
        editor.update(cx, |e, cx| e.set_zoom(zoom, cx));
        settle(cx);
        let before = page_tiles(&editor, cx);
        let tile = cx.debug_bounds("Page(0)-0").unwrap();
        cx.simulate_click(tile.center(), Modifiers::default());
        settle(cx);
        let drawer = cx.debug_bounds("folder-panel").expect("drawer");
        let tiles = page_tiles(&editor, cx);
        assert!(tiles.len() > 30, "{}", tiles.len());
        for bounds in &tiles {
            assert!(!bounds.intersects(&drawer), "{zoom}: {bounds:?} {drawer:?}");
        }
        cx.simulate_keystrokes("escape");
        settle(cx);
        assert_eq!(page_tiles(&editor, cx), before, "{zoom}");
    }
    // A dock folder opens beside the page whose dock was clicked.
    let dock = editor.update_in(cx, |e, window, cx| {
        let apps = vec![e.draft.layout()[&List::Dock][0]];
        e.go(
            Position {
                list: List::Page(1),
                index: 0,
            },
            window,
            cx,
        );
        e.new_folder(apps, window, cx);
        e.naming = None;
        e.draft.layout()[&List::Dock][0]
    });
    settle(cx);
    editor.read_with(cx, |e, _| assert_eq!(e.open.map(|o| o.0), Some(dock)));
    let drawer = cx.debug_bounds("folder-panel").expect("drawer");
    let page = cx.debug_bounds("Page(1)-0").unwrap();
    assert!(drawer.left() > page.right());
    assert!(cx.debug_bounds("Page(2)-0").unwrap().left() > drawer.right());
    for bounds in page_tiles(&editor, cx) {
        assert!(!bounds.intersects(&drawer), "{bounds:?} {drawer:?}");
    }
}

#[test]
fn return_opens_a_focused_folder_arrows_move_inside_and_esc_returns_to_its_tile() {
    let mut app = TestAppContext::single();
    let (editor, cx) = app.add_window_view(Editor::new);
    draw(cx);
    cx.simulate_keystrokes("1 enter");
    let folder = editor.update_in(cx, |e, window, _| {
        let folder = travel(e);
        let list = List::Folder(folder, 0);
        assert_eq!(e.open, Some((folder, 0)));
        assert_eq!(e.focused(window), Some(Position { list, index: 0 }));
        let label = e.label(Position { list, index: 0 }, &e.draft.slots(list)[0]);
        assert_eq!(label, "Tickets, in Travel, page 1, row 1, column 1");
        folder
    });
    cx.simulate_keystrokes("right");
    editor.update_in(cx, |e, window, _| {
        let list = List::Folder(folder, 0);
        assert_eq!(e.focused(window), Some(Position { list, index: 1 }));
    });
    cx.simulate_keystrokes("escape");
    editor.update_in(cx, |e, window, _| {
        assert_eq!(e.open, None);
        assert_eq!(e.focused(window), Some(locate(&e.draft, folder)));
    });
}

#[cfg(debug_assertions)]
#[test]
fn new_folder_toolbar_button_groups_only_the_selected_apps() {
    let mut app = TestAppContext::single();
    let (editor, cx) = app.add_window_view(Editor::new);
    cx.simulate_resize(size(px(610.), px(650.)));
    draw(cx);
    let button = cx.debug_bounds("new-folder").unwrap();
    assert!(cx.debug_bounds("shelf").unwrap().right() <= px(610.));
    cx.simulate_click(button.center(), Default::default());
    editor.read_with(cx, |e, _| {
        assert_eq!(e.status, "Select apps to put in a new folder");
        assert!(!e.draft.has_history());
    });

    cx.simulate_resize(size(px(1280.), px(800.)));
    draw(cx);
    let add = gpui::Modifiers {
        platform: true,
        ..Default::default()
    };
    for tile in ["Page(0)-2", "Page(0)-3"] {
        let target = cx.debug_bounds(tile).unwrap().center();
        cx.simulate_click(target, add);
        draw(cx);
    }
    let apps = editor.read_with(cx, |e, _| e.selected.clone());
    assert_eq!(apps.len(), 2);
    let button = cx.debug_bounds("new-folder").unwrap();
    cx.simulate_click(button.center(), Default::default());
    settle(cx);
    editor.read_with(cx, |e, _| {
        let (folder, _) = e.open.unwrap();
        assert_eq!(e.folder_apps(folder), apps);
        assert_eq!(e.naming, Some(("Folder".into(), true)));
    });
    cx.simulate_keystrokes("escape cmd-z");
    editor.read_with(cx, |e, _| {
        assert_eq!(e.draft.layout(), e.draft.snapshot().original())
    });
}

#[test]
fn two_selected_apps_make_a_folder_named_inline_and_listed_in_the_review() {
    let mut app = TestAppContext::single();
    let (editor, cx) = app.add_window_view(Editor::new);
    draw(cx);
    let (folder, at) = editor.update_in(cx, |e, window, cx| {
        let (camera, music) = (found(e, "Camera"), found(e, "Music"));
        let (a, b) = (e.item(camera).unwrap(), e.item(music).unwrap());
        e.select(a, cx);
        e.select(b, cx);
        let menu = e.popup_entries(board::Popup::Item(camera));
        let (_, label, run) = menu
            .iter()
            .find(|entry| entry.0 == "popup-new-folder")
            .unwrap();
        assert_eq!(label, "New folder with 2 apps");
        run(e, window, cx);
        let folder = e.item(camera).unwrap();
        let list = List::Folder(folder, 0);
        assert_eq!(e.draft.layout()[&list], [a, b]);
        assert!(e.item(music).is_none());
        assert_eq!(e.open, Some((folder, 0)));
        assert_eq!(e.naming, Some(("Folder".into(), true)));
        assert_eq!(e.focused(window), Some(Position { list, index: 0 }));
        (folder, camera)
    });
    // The first key replaces the selected default name.
    cx.simulate_input("Daily");
    cx.simulate_keystrokes("backspace y enter");
    editor.read_with(cx, |e, _| {
        assert_eq!(e.name(folder), "Daily");
        assert_eq!(e.naming, None);
        assert_eq!(e.status, "Renamed Folder to Daily");
        assert_eq!(e.folder_lines(), ["New folder Daily with 2 apps"]);
    });
    cx.simulate_keystrokes("cmd-i");
    draw(cx);
    #[cfg(debug_assertions)]
    assert!(cx.debug_bounds("folder-edit-0").is_some());
    // With a phone ready, a new folder is a change to apply, under the same note as a move. The
    // session ends again before any key is pressed, so nothing here can apply.
    editor.update(cx, |e, _| {
        assert!(!e.apply_offered());
        e.connection.connect_fixture();
        assert!(e.apply_offered());
        assert_eq!(
            e.apply_note().unwrap(),
            "A backup is saved on this Mac first. iOS may close gaps or remove empty pages."
        );
        e.connection.ended = true;
    });
    // Undoing a new folder while its tile has focus leaves the page in place.
    cx.simulate_keystrokes("escape escape cmd-z cmd-z");
    editor.read_with(cx, |e, _| assert!(!e.is_folder(e.item(at).unwrap())));
    cx.simulate_keystrokes("cmd-shift-z cmd-shift-z");
    editor.update_in(cx, |e, window, cx| {
        assert_eq!(e.item(at), Some(folder));
        e.toggle_folder(folder, window, cx);
        e.start_naming(cx);
        assert!(e.naming.is_some());
    });
    // Esc cancels a rename.
    cx.simulate_keystrokes("x escape");
    editor.read_with(cx, |e, _| {
        assert_eq!(e.name(folder), "Daily");
        assert_eq!(e.naming, None);
    });
    // The Edit menu shortcut does the same for the focused app.
    cx.simulate_keystrokes("escape");
    let journal = editor.update_in(cx, |e, window, cx| {
        let at = found(e, "Journal");
        e.go(at, window, cx);
        at
    });
    cx.simulate_keystrokes("alt-cmd-n enter");
    editor.read_with(cx, |e, _| {
        let made = e.item(journal);
        assert!(made.is_some_and(|id| e.is_folder(id) && id != travel(e)));
        assert_eq!(e.folder_lines().len(), 2);
    });
    cx.simulate_keystrokes("cmd-z cmd-z cmd-z");
    editor.read_with(cx, |e, _| {
        assert!(e.draft.preview().is_empty() && e.draft.folder_edits().is_empty());
        assert_eq!(e.open, None);
        assert_eq!(e.name(e.item(at).unwrap()), "Camera");
    });
}

#[test]
fn ungrouping_a_folder_and_emptying_one_both_remove_its_tile() {
    let mut app = TestAppContext::single();
    let (editor, cx) = app.add_window_view(Editor::new);
    draw(cx);
    editor.update_in(cx, |e, window, cx| {
        let at = found(e, "Design");
        let design = e.item(at).unwrap();
        let apps = e.folder_apps(design);
        let menu = e.popup_entries(board::Popup::Item(at));
        let ids: Vec<_> = menu.iter().map(|entry| entry.0).collect();
        assert_eq!(
            ids,
            [
                "popup-select",
                "popup-open",
                "popup-rename",
                "popup-ungroup",
                "popup-shelf"
            ]
        );
        assert_eq!(menu[3].1, "Ungroup Design");
        (menu[3].2)(e, window, cx);
        assert!(!e.is_folder(design));
        assert_eq!(e.item(at), Some(apps[0]));
        assert_eq!(e.status, "Ungrouped Design");
        assert_eq!(e.folder_lines(), ["Removed folder Design"]);

        // Moving a folder's last apps out removes it and closes its panel.
        let at = found(e, "Business");
        let business = e.item(at).unwrap();
        e.toggle_folder(business, window, cx);
        assert_eq!(e.open, Some((business, 0)));
        e.selected = e.folder_apps(business);
        let end = e.draft.shelf().len();
        e.place(
            Position {
                list: List::Shelf,
                index: end,
            },
            window,
            cx,
        );
        assert!(!e.is_folder(business));
        assert_eq!(e.open, None);
        assert_eq!(e.item(at), None);
        assert!(!e.draft.layout().contains_key(&List::Folder(business, 0)));
    });
    draw(cx);
}

#[test]
fn stepping_to_a_search_match_in_a_folder_opens_its_page_and_names_the_folder() {
    let mut app = TestAppContext::single();
    let (editor, cx) = app.add_window_view(Editor::new);
    draw(cx);
    cx.simulate_keystrokes("cmd-f");
    cx.simulate_input("stays");
    draw(cx);
    editor.update_in(cx, |e, window, cx| {
        let folder = travel(e);
        let list = List::Folder(folder, 1);
        assert_eq!(e.open, Some((folder, 1)));
        assert_eq!(e.focused(window), Some(Position { list, index: 0 }));
        let status = e.feedback(&mut board::Board::default(), cx.has_active_drag());
        assert!(status.contains("Stays · in Travel, page 2"), "{status}");
    });
}

#[cfg(debug_assertions)]
#[test]
fn lower_drop_or_option_on_an_app_creates_a_folder_at_the_target() {
    use gpui::{Modifiers, MouseButton, point};
    let mut app = TestAppContext::single();
    let (editor, cx) = app.add_window_view(Editor::new);
    cx.simulate_resize(size(px(1280.), px(800.)));
    draw(cx);
    let left = MouseButton::Left;
    let original = editor.read_with(cx, |e, _| e.draft.layout().clone());
    let (camera, music, at) = editor.read_with(cx, |e, _| {
        let at = found(e, "Music");
        (e.item(found(e, "Camera")).unwrap(), e.item(at).unwrap(), at)
    });
    for alt in [false, true] {
        let mods = Modifiers {
            alt,
            ..Default::default()
        };
        editor.update(cx, |e, _| e.slides.clear());
        settle(cx);
        let start = cx.debug_bounds("Page(0)-3").unwrap().center();
        let tile = cx
            .debug_bounds(format!("Page(0)-{}", at.index).leak())
            .unwrap();
        let upper = tile.center() - point(px(0.), tile.size.height * 0.25);
        let lower = tile.center() + point(px(0.), tile.size.height * 0.25);
        cx.simulate_mouse_move(start, None, mods);
        cx.simulate_mouse_down(start, left, mods);
        cx.simulate_mouse_move(start + point(px(6.), px(2.)), Some(left), mods);
        draw(cx);
        let over = if alt { upper } else { lower };
        cx.simulate_mouse_move(over, Some(left), mods);
        draw(cx);
        let status = editor.update(cx, |e, cx| {
            let mut board = board::Board::default();
            board.target = e.hover;
            board.option = alt;
            e.feedback(&mut board, cx.has_active_drag())
        });
        assert_eq!(status, "New folder with Music and Camera");
        assert!(cx.debug_bounds("drop-add").is_some());
        assert!(cx.debug_bounds("drop-swap").is_none());
        assert!(cx.debug_bounds("status-text").is_none());
        cx.simulate_mouse_up(over, left, mods);
        draw(cx);
        editor.read_with(cx, |e, _| {
            let folder = e.item(at).unwrap();
            assert!(e.is_folder(folder));
            assert_eq!(e.draft.layout()[&List::Folder(folder, 0)], [music, camera]);
            assert_eq!(e.open, Some((folder, 0)));
            assert_eq!(e.naming, Some(("Folder".into(), true)));
        });
        cx.simulate_keystrokes("escape escape cmd-z");
        editor.read_with(cx, |e, _| assert_eq!(e.draft.layout(), &original));
    }
}

#[cfg(debug_assertions)]
#[test]
fn resting_on_a_folder_previews_it_and_holding_a_dragged_app_over_it_keeps_it_closed() {
    use gpui::{Modifiers, MouseButton, point};
    use std::time::Duration;
    let mut app = TestAppContext::single();
    let (editor, cx) = app.add_window_view(Editor::new);
    cx.simulate_resize(size(px(1280.), px(800.)));
    draw(cx);
    let (left, mods) = (MouseButton::Left, Modifiers::default());
    let wait = |cx: &mut VisualTestContext, ms| {
        cx.background_executor
            .advance_clock(Duration::from_millis(ms));
        draw(cx);
    };
    let folder = editor.read_with(cx, |e, _| travel(e));
    let camera = editor.read_with(cx, |e, _| e.draft.layout()[&List::Page(0)][3]);
    let bounds = cx.debug_bounds("Page(0)-0").unwrap();
    let tile = bounds.center();
    let start = cx.debug_bounds("Page(0)-3").unwrap().center();
    cx.simulate_mouse_move(tile, None, mods);
    wait(cx, 300);
    assert!(cx.debug_bounds("folder-peek").is_none());
    wait(cx, 300);
    assert_eq!(editor.read_with(cx, |e, _| e.peek), Some((folder, None)));
    assert!(cx.debug_bounds("folder-peek").is_some());
    cx.simulate_mouse_move(start, None, mods);
    draw(cx);
    assert!(cx.debug_bounds("folder-peek").is_none());

    // Drag Camera over the folder's lower half and keep it there. The folder stays closed,
    // with no preview, however long the app is held.
    let lower = tile + point(px(0.), bounds.size.height * 0.25);
    cx.simulate_mouse_down(start, left, mods);
    cx.simulate_mouse_move(start + point(px(6.), px(2.)), Some(left), mods);
    draw(cx);
    cx.simulate_mouse_move(lower, Some(left), mods);
    for _ in 0..4 {
        wait(cx, 650);
        // Moving within the tile does not open it either.
        cx.simulate_mouse_move(lower + point(px(1.), px(0.)), Some(left), mods);
        cx.simulate_mouse_move(lower, Some(left), mods);
        draw(cx);
        assert_eq!(editor.read_with(cx, |e, _| e.open), None);
        assert!(cx.debug_bounds("folder-panel").is_none());
        assert!(cx.debug_bounds("folder-peek").is_none());
    }
    assert!(cx.debug_bounds("drop-add").is_some());
    // The drop adds Camera to the folder's last page. The folder stays closed and takes focus.
    cx.simulate_mouse_up(lower, left, mods);
    draw(cx);
    editor.read_with(cx, |e, _| {
        assert_eq!(e.draft.layout()[&List::Page(0)][3], PlacementId::GAP);
        assert_eq!(
            e.draft.layout()[&List::Folder(folder, 1)].last(),
            Some(&camera)
        );
        assert_eq!(e.open, None);
        assert!(e.status.starts_with("Camera moved to "), "{}", e.status);
    });
    assert!(cx.debug_bounds("folder-panel").is_none());
    cx.update(|window, cx| {
        let focused = editor.read(cx).focused(window);
        assert_eq!(
            focused,
            Some(Position {
                list: List::Page(0),
                index: 0
            })
        );
    });
}

#[test]
fn undo_and_redo_leave_a_closed_folder_closed_and_focus_its_tile() {
    let mut app = TestAppContext::single();
    let (editor, cx) = app.add_window_view(Editor::new);
    draw(cx);
    let tile = Position {
        list: List::Page(0),
        index: 0,
    };
    // Take Tickets out of the open folder to a free cell, close the folder, focus Tickets.
    cx.simulate_keystrokes("1 enter space");
    let (folder, tickets, cell) = editor.update_in(cx, |e, window, cx| {
        let folder = travel(e);
        let tickets = e.draft.layout()[&List::Folder(folder, 0)][0];
        assert_eq!(e.selected, [tickets]);
        let page = &e.draft.layout()[&tile.list];
        let cell = Position {
            index: page.iter().position(|id| id.is_gap()).unwrap(),
            ..tile
        };
        e.place(cell, window, cx);
        (folder, tickets, cell)
    });
    cx.simulate_keystrokes("escape");
    editor.update_in(cx, |e, window, cx| {
        assert_eq!(e.open, None);
        assert_eq!(e.item(cell), Some(tickets));
        e.go(cell, window, cx);
    });
    cx.simulate_keystrokes("cmd-z");
    editor.update_in(cx, |e, window, _| {
        assert_eq!(locate(&e.draft, tickets).list, List::Folder(folder, 0));
        assert_eq!(e.open, None);
        assert_eq!(e.focused(window), Some(tile));
        assert_eq!(e.status, "Undid the last change");
    });

    // Redo puts a focused app back into a closed folder the same way.
    let maps = editor.update_in(cx, |e, window, cx| {
        let maps = e.draft.layout()[&List::Page(0)][2];
        let last = List::Folder(folder, 1);
        e.selected = vec![maps];
        let end = Position {
            list: last,
            index: e.draft.layout()[&last].len(),
        };
        e.place(end, window, cx);
        assert_eq!(locate(&e.draft, maps).list, last);
        maps
    });
    cx.simulate_keystrokes("cmd-z");
    editor.update_in(cx, |e, window, cx| {
        let back = locate(&e.draft, maps);
        assert_eq!(back.list, List::Page(0));
        e.go(back, window, cx);
    });
    cx.simulate_keystrokes("cmd-shift-z");
    editor.update_in(cx, |e, window, _| {
        assert_eq!(locate(&e.draft, maps).list, List::Folder(folder, 1));
        assert_eq!(e.open, None);
        assert_eq!(e.focused(window), Some(tile));
    });

    // In an open folder, focus still follows the focused app inside the drawer.
    cx.simulate_keystrokes("enter cmd-z cmd-shift-z");
    editor.update_in(cx, |e, window, _| {
        assert_eq!(e.open, Some((folder, 0)));
        assert_eq!(e.focused(window), Some(locate(&e.draft, tickets)));
        assert_eq!(locate(&e.draft, tickets).list, List::Folder(folder, 0));
    });
}

#[cfg(debug_assertions)]
#[test]
fn the_toolbar_offers_one_primary_action_per_connection_state() {
    let mut app = TestAppContext::single();
    let (editor, cx) = app.add_window_view(Editor::new);
    cx.simulate_resize(size(px(940.), px(786.)));
    draw(cx);
    assert!(cx.debug_bounds("review").is_some());
    assert!(cx.debug_bounds("read").is_some());
    // MCP and Profiles live in the menus only.
    assert!(cx.debug_bounds("sharing").is_none());
    assert!(cx.debug_bounds("profiles").is_none());
    editor.read_with(cx, |e, _| assert_eq!(e.primary_label(0), "Review"));
    editor.update(cx, |e, cx| {
        e.connection.connect_fixture();
        cx.notify();
    });
    draw(cx);
    assert!(cx.debug_bounds("review").is_some());
    assert!(cx.debug_bounds("read").is_none());
    editor.read_with(cx, |e, _| {
        assert_eq!(e.primary_label(0), "Apply to iPhone");
        assert_eq!(e.primary_label(2), "Apply to iPhone · 2");
    });
    // A failed read or a disconnect ends the session: reading is the next step again.
    editor.update(cx, |e, cx| {
        e.connection.ended = true;
        cx.notify();
    });
    draw(cx);
    assert!(cx.debug_bounds("read").is_some());
    editor.read_with(cx, |e, _| assert_eq!(e.primary_label(2), "Review · 2"));
    cx.simulate_keystrokes("cmd-i");
    editor.read_with(cx, |e, _| assert_eq!(e.primary_label(2), "Back to layout"));
}

#[cfg(debug_assertions)]
#[test]
fn menu_commands_open_backups_and_the_simulation() {
    let mut app = TestAppContext::single();
    let (editor, cx) = app.add_window_view(Editor::new);
    draw(cx);
    cx.dispatch_action(Simulate);
    draw(cx);
    assert!(cx.debug_bounds("confirm-apply").is_some());
    cx.simulate_keystrokes("escape");
    // Backups are stored per phone, so there is nothing to list before a read.
    cx.dispatch_action(Backups);
    draw(cx);
    assert!(cx.debug_bounds("close-panel").is_none());
    editor.update(cx, |e, _| {
        assert!(e.device_panel.is_none() && e.rehearsal.is_none());
        assert_eq!(e.status, "Read an iPhone to see its backups");
        e.connection.connect_fixture();
    });
    // Listing reads this Mac's folder only. The fixture phone is never contacted.
    cx.dispatch_action(Backups);
    draw(cx);
    assert!(cx.debug_bounds("backup-iphone").is_some());
    // Backups is a window to leave with Done, unlike a job's screens.
    assert!(cx.debug_bounds("close-panel").is_some());
    assert!(cx.debug_bounds("sheet").unwrap().size.width > px(520.));
    editor.read_with(cx, |e, _| {
        assert!(matches!(e.device_panel, Some(device::Panel::Copies { .. })));
    });
}

#[test]
fn comparing_reports_in_the_status_pill() {
    let mut app = TestAppContext::single();
    let (editor, cx) = app.add_window_view(Editor::new);
    draw(cx);
    // The Review sheet would cover the result, so comparing closes it.
    cx.simulate_keystrokes("cmd-i");
    editor.update_in(cx, |e, window, cx| {
        assert!(e.review);
        e.compare_iphone(window, cx);
        assert!(!e.review);
        assert_eq!(e.status, "Read an iPhone to compare");
        let id = e.draft.layout()[&List::Dock][0];
        e.select(id, cx);
        e.place(
            Position {
                list: List::Shelf,
                index: 0,
            },
            window,
            cx,
        );
        // The shelf stops the comparison before any USB read.
        assert_eq!(e.draft.shelf(), [id]);
        e.connection.connect_fixture();
        e.compare_iphone(window, cx);
        assert_eq!(e.status, "Move everything off the shelf to compare");
        assert!(!e.connection.busy());
    });
}

#[cfg(debug_assertions)]
#[test]
fn discard_is_one_edit_that_undo_brings_back() {
    let mut app = TestAppContext::single();
    let (editor, cx) = app.add_window_view(Editor::new);
    draw(cx);
    // A move in the dock, then a new folder with a name of its own.
    cx.simulate_keystrokes("d space right enter");
    editor.update_in(cx, |e, window, cx| e.go(found(e, "Journal"), window, cx));
    cx.simulate_keystrokes("alt-cmd-n");
    cx.simulate_input("Daily");
    cx.simulate_keystrokes("enter cmd-i");
    let (moves, folders) = editor.read_with(cx, |e, _| {
        assert!(e.review);
        (e.draft.preview(), e.draft.folder_edits())
    });
    assert!(!moves.is_empty() && folders.len() == 1);
    draw(cx);
    // One click, no second question.
    let reset = cx.debug_bounds("reset").expect("Discard Changes");
    cx.simulate_click(reset.center(), Default::default());
    editor.read_with(cx, |e, _| {
        assert!(e.draft.preview().is_empty() && e.draft.folder_edits().is_empty());
        assert!(!e.review);
        assert_eq!(e.status, "Changes discarded · ⌘Z brings them back");
    });
    cx.simulate_keystrokes("cmd-z");
    editor.read_with(cx, |e, _| {
        assert_eq!(e.draft.preview(), moves);
        assert_eq!(e.draft.folder_edits(), folders);
        // Undo names no kind of edit: this one brought back several.
        assert_eq!(e.status, "Undid the last change");
    });
    cx.simulate_keystrokes("cmd-shift-z");
    editor.read_with(cx, |e, _| {
        assert!(e.draft.preview().is_empty() && e.draft.folder_edits().is_empty());
        assert_eq!(e.status, "Redid the last change");
    });
}

// One edit that Apply would send: Camera moves to an empty cell and nothing else shifts, so
// the icon order changes.
fn move_camera(e: &mut Editor, window: &mut Window, cx: &mut Context<Editor>) {
    let page = List::Page(0);
    let ids = &e.draft.layout()[&page];
    let index = ids.iter().rposition(|id| id.is_gap()).unwrap();
    let camera = e.item(found(e, "Camera")).unwrap();
    e.select(camera, cx);
    e.activate(Position { list: page, index }, false, false, window, cx);
    assert_eq!(e.draft.preview().len(), 1);
    assert_ne!(e.draft.materialize(), *e.draft.snapshot().source());
}

// A change iOS cannot keep: the folder that ends page 3 moves to that page's last empty cell.
// The icon order is the same and a folder has no cell to fix, so a test that presses Apply by
// mistake stops before any USB call.
fn move_into_empty_space(e: &mut Editor, window: &mut Window, cx: &mut Context<Editor>) {
    let page = List::Page(2);
    let ids = &e.draft.layout()[&page];
    let from = ids.iter().rposition(|id| !id.is_gap()).unwrap();
    let to = ids.iter().rposition(|id| id.is_gap()).unwrap();
    assert!(to > from);
    let id = ids[from];
    assert!(e.draft.is_folder(id));
    e.select(id, cx);
    e.activate(
        Position {
            list: page,
            index: to,
        },
        false,
        false,
        window,
        cx,
    );
    assert!(!e.draft.preview().is_empty() && e.draft.shelf().is_empty());
    assert_eq!(e.draft.materialize(), *e.draft.snapshot().source());
    assert!(!e.draft.repins());
}

#[test]
fn the_headline_counts_changes_and_names_up_to_three_lists() {
    let lists = |names: &[&str]| {
        names
            .iter()
            .map(|name| name.to_string())
            .collect::<Vec<_>>()
    };
    assert_eq!(board::headline(0, &[]), "No changes yet");
    assert_eq!(board::headline(1, &lists(&["Dock"])), "1 change on Dock");
    assert_eq!(
        board::headline(2, &lists(&["Dock", "Page 8"])),
        "2 changes on Dock and Page 8"
    );
    assert_eq!(
        board::headline(3, &lists(&["Dock", "Page 8", "Travel"])),
        "3 changes on Dock, Page 8 and Travel"
    );
    assert_eq!(
        board::headline(
            9,
            &lists(&["Dock", "Page 1", "Page 2", "Page 3", "Page 4", "Travel"])
        ),
        "9 changes on Dock, Page 1 and 4 more"
    );
    // A renamed folder is a change with no changed position.
    assert_eq!(board::headline(1, &[]), "1 change");
}

#[cfg(debug_assertions)]
#[test]
fn the_sheet_offers_apply_only_when_the_phone_is_ready() {
    let mut app = TestAppContext::single();
    let (editor, cx) = app.add_window_view(Editor::new);
    cx.simulate_resize(size(px(610.), px(650.)));
    draw(cx);
    editor.update_in(cx, move_into_empty_space);
    let open = |cx: &mut VisualTestContext| {
        cx.simulate_keystrokes("cmd-i");
        draw(cx);
        assert!(editor.read_with(cx, |e, _| e.review));
    };
    let click = |cx: &mut VisualTestContext, id: &'static str| {
        let target = cx
            .debug_bounds(id)
            .unwrap_or_else(|| panic!("missing {id}"));
        cx.simulate_click(target.center(), Default::default());
        draw(cx);
    };
    // The offline sample: the changes, one sentence and Done. The header has no Done.
    open(cx);
    assert!(cx.debug_bounds("close-review").is_some());
    assert!(cx.debug_bounds("apply-iphone").is_none());
    assert!(cx.debug_bounds("cancel-review").is_none());
    assert!(cx.debug_bounds("close-panel").is_none());
    assert!(cx.debug_bounds("apply-note").is_some());
    assert!(cx.debug_bounds("reset").is_some());
    editor.read_with(cx, |e, _| {
        assert!(!e.apply_offered());
        assert_eq!(
            e.apply_note().unwrap(),
            "This is a sample. Read an iPhone to apply changes to it."
        );
    });
    click(cx, "close-review");
    assert!(!editor.read_with(cx, |e, _| e.review));
    open(cx);
    cx.simulate_keystrokes("escape");
    assert!(!editor.read_with(cx, |e, _| e.review));

    // A ready phone: Cancel and Apply replace Done.
    editor.update(cx, |e, cx| {
        e.connection.connect_fixture();
        cx.notify();
    });
    open(cx);
    assert!(cx.debug_bounds("apply-iphone").is_some());
    assert!(cx.debug_bounds("cancel-review").is_some());
    assert!(cx.debug_bounds("close-review").is_none());
    assert!(cx.debug_bounds("close-panel").is_none());
    editor.read_with(cx, |e, _| {
        assert!(e.apply_offered());
        assert_eq!(
            e.apply_note().unwrap(),
            "A backup is saved on this Mac first. iOS may close gaps or remove empty pages."
        );
    });
    // The full layout is one click away, and Apply stays in the smallest window.
    assert!(cx.debug_bounds("layout-reference").is_none());
    click(cx, "show-layout");
    assert!(cx.debug_bounds("layout-reference").is_some());
    let apply = cx.debug_bounds("apply-iphone").unwrap();
    assert!(apply.bottom() <= px(650.) && apply.right() <= px(610.));
    click(cx, "show-layout");
    assert!(cx.debug_bounds("layout-reference").is_none());
    // It is closed again each time the sheet opens.
    click(cx, "show-layout");
    click(cx, "cancel-review");
    assert!(!editor.read_with(cx, |e, _| e.review));
    open(cx);
    assert!(cx.debug_bounds("layout-reference").is_none());
    cx.simulate_keystrokes("escape");
    assert!(!editor.read_with(cx, |e, _| e.review));

    // A session that ended offers no Apply until the next read.
    editor.update(cx, |e, cx| {
        e.connection.ended = true;
        cx.notify();
    });
    open(cx);
    assert!(cx.debug_bounds("apply-iphone").is_none());
    assert!(cx.debug_bounds("close-review").is_some());
    editor.read_with(cx, |e, _| {
        assert_eq!(e.apply_note().unwrap(), "Read the iPhone again to apply.");
    });

    // Neither does a shelf that holds something.
    editor.update_in(cx, |e, window, cx| {
        e.connection.ended = false;
        let id = e.draft.layout()[&List::Dock][0];
        e.select(id, cx);
        e.place(
            Position {
                list: List::Shelf,
                index: 0,
            },
            window,
            cx,
        );
        assert_eq!(e.draft.shelf(), [id]);
    });
    open(cx);
    assert!(cx.debug_bounds("apply-iphone").is_none());
    assert!(cx.debug_bounds("close-review").is_some());
    editor.read_with(cx, |e, _| {
        assert!(!e.apply_offered());
        assert_eq!(
            e.apply_note().unwrap(),
            "Move everything off the shelf to apply."
        );
    });

    // With nothing changed there is nothing to say.
    cx.simulate_keystrokes("escape cmd-z cmd-z");
    open(cx);
    assert!(cx.debug_bounds("apply-note").is_none());
    assert!(cx.debug_bounds("show-layout").is_none());
    assert!(cx.debug_bounds("reset").is_none());
    assert!(editor.read_with(cx, |e, _| e.apply_note().is_none()));
}

#[test]
fn return_alone_never_applies() {
    use gpui::{ClickEvent, KeyboardButton, KeyboardClickEvent};
    let mut app = TestAppContext::single();
    let (editor, cx) = app.add_window_view(Editor::new);
    draw(cx);
    editor.update_in(cx, |e, window, cx| {
        move_into_empty_space(e, window, cx);
        e.connection.connect_fixture();
    });
    cx.simulate_keystrokes("cmd-i");
    draw(cx);
    assert!(editor.read_with(cx, |e, _| e.review && e.apply_offered()));
    // Return on the focused Apply button is not a press. Space is. This change stops before
    // USB, which shows where the focus was.
    cx.simulate_keystrokes(TO_APPLY);
    press(cx, "enter");
    assert!(editor.read_with(cx, |e, _| e.review && e.device_panel.is_none()));
    press(cx, "space");
    editor.read_with(cx, |e, _| {
        assert!(matches!(e.device_panel, Some(device::Panel::Stopped(..))));
    });
    // Nor does Return apply from the toolbar's button, where the focus starts.
    cx.simulate_keystrokes("escape");
    press(cx, "enter");
    assert!(editor.read_with(cx, |e, _| e.device_panel.is_none()));
    let key = |button| {
        ClickEvent::Keyboard(KeyboardClickEvent {
            button,
            bounds: Default::default(),
        })
    };
    assert!(!board::deliberate(&key(KeyboardButton::Enter)));
    assert!(board::deliberate(&key(KeyboardButton::Space)));
}

// The change here would be sent, so a key or click that applies by mistake starts the job,
// which panics in a test before any USB call.
#[cfg(debug_assertions)]
#[test]
fn a_repeated_or_shifted_shortcut_and_a_second_click_never_apply() {
    let mut app = TestAppContext::single();
    let (editor, cx) = app.add_window_view(Editor::new);
    draw(cx);
    editor.update_in(cx, |e, window, cx| {
        move_camera(e, window, cx);
        e.connection.connect_fixture();
        assert!(e.approve().is_ok());
    });
    cx.simulate_keystrokes("cmd-i");
    draw(cx);
    let offered = |cx: &mut VisualTestContext| {
        editor.read_with(cx, |e, _| {
            assert!(e.review && e.apply_offered() && e.device_panel.is_none());
            assert_eq!(e.draft.preview().len(), 1);
        });
    };
    offered(cx);
    // Only ⌘Return itself is the shortcut, once.
    cx.simulate_event(held("cmd-enter"));
    cx.simulate_keystrokes("cmd-shift-enter");
    offered(cx);
    cx.simulate_keystrokes(TO_APPLY);
    press(cx, "enter");
    offered(cx);
    // A double click counts once. Its first click would apply, so only the second is sent.
    let position = cx.debug_bounds("apply-iphone").expect("Apply").center();
    cx.simulate_event(gpui::MouseDownEvent {
        button: gpui::MouseButton::Left,
        position,
        modifiers: Default::default(),
        click_count: 2,
        first_mouse: false,
    });
    cx.simulate_event(gpui::MouseUpEvent {
        button: gpui::MouseButton::Left,
        position,
        modifiers: Default::default(),
        click_count: 2,
    });
    offered(cx);
}

#[cfg(debug_assertions)]
#[test]
fn a_change_that_only_moves_empty_space_stops_before_usb() {
    let mut app = TestAppContext::single();
    let (editor, cx) = app.add_window_view(Editor::new);
    cx.simulate_resize(size(px(610.), px(650.)));
    draw(cx);
    editor.update_in(cx, |e, window, cx| {
        move_into_empty_space(e, window, cx);
        e.connection.connect_fixture();
    });
    cx.simulate_keystrokes("cmd-i");
    draw(cx);
    let stopped = |cx: &mut VisualTestContext| {
        draw(cx);
        // Nothing left the Mac: the job never started and no backup folder was made.
        editor.read_with(cx, |e, _| {
            let Some(device::Panel::Stopped(_, why)) = &e.device_panel else {
                panic!("expected a stop before USB");
            };
            assert_eq!(
                device::reason(why),
                "iOS can't keep a gap before a folder or a widget."
            );
            assert!(!e.connection.busy());
            assert!(!e.data_dir().join("Recovery").exists());
        });
        assert!(cx.debug_bounds("nothing-sent").is_some());
        assert!(cx.debug_bounds("close-stopped").is_some());
        // The phone did not change, so reading it again is not the next step.
        assert!(cx.debug_bounds("load-iphone").is_none());
        assert!(cx.debug_bounds("close-panel").is_none());
    };
    let apply = cx.debug_bounds("apply-iphone").expect("Apply");
    cx.simulate_click(apply.center(), Default::default());
    stopped(cx);
    // Esc goes back to the sheet with the draft as it was.
    cx.simulate_keystrokes("escape");
    draw(cx);
    editor.read_with(cx, |e, _| {
        assert!(e.device_panel.is_none() && e.review);
        assert_eq!(e.draft.preview().len(), 1);
    });
    // ⌘Return runs the same checks.
    cx.simulate_keystrokes("cmd-enter");
    stopped(cx);
    let close = cx.debug_bounds("close-stopped").unwrap();
    cx.simulate_click(close.center(), Default::default());
    assert!(editor.read_with(cx, |e, _| e.device_panel.is_none()));
}

#[cfg(debug_assertions)]
#[test]
fn result_screens_name_one_next_step() {
    use homefolio::recovery::{Reading, Report, Status, fixture};
    let mut app = TestAppContext::single();
    let (editor, cx) = app.add_window_view(Editor::new);
    draw(cx);
    // The find field replaces the toolbar's Review button, so the sheet itself holds the focus.
    cx.simulate_keystrokes("cmd-f");
    let show = |cx: &mut VisualTestContext, panel: device::Panel| {
        editor.update_in(cx, |e, window, cx| {
            e.connection.connect_fixture();
            e.device_panel = Some(panel);
            window.focus(&e.review_focus, cx);
            cx.notify();
        });
        draw(cx);
        // These screens end with their own buttons.
        assert!(cx.debug_bounds("close-panel").is_none());
    };
    // How a job ends. Only results that are not verified come this way: a verified and saved
    // one would read the phone.
    let finish = |cx: &mut VisualTestContext, result: Result<device::Panel, &'static str>| {
        editor.update_in(cx, |e, window, cx| {
            e.connection.connect_fixture();
            window.focus(&e.review_focus, cx);
            e.finish_device(result, "iPhone updated", window, cx);
            assert!(e.device_panel.is_some() && !e.connection.busy());
            assert!(e.status.is_empty());
        });
        draw(cx);
        assert!(cx.debug_bounds("close-panel").is_none());
    };
    let closed = |cx: &mut VisualTestContext| {
        cx.simulate_keystrokes("escape");
        draw(cx);
        assert!(editor.read_with(cx, |e, _| e.device_panel.is_none()));
    };
    // A job's sheet is a small dialog. Its title says what happened, and its buttons sit in
    // one row that ends at the right with the main one.
    let dialog = |cx: &mut VisualTestContext, title: &str, buttons: &[&'static str]| {
        let sheet = cx.debug_bounds("sheet").expect("sheet");
        assert!(sheet.size.width <= px(520.) && sheet.size.height < px(300.));
        editor.read_with(cx, |e, _| {
            assert_eq!(e.device_panel.as_ref().unwrap().title(), title);
        });
        let mut last: Option<Bounds<gpui::Pixels>> = None;
        for id in buttons {
            let button = cx
                .debug_bounds(id)
                .unwrap_or_else(|| panic!("missing {id}"));
            if let Some(last) = last {
                assert!(
                    button.left() >= last.right() && button.top() == last.top(),
                    "{id} is out of line"
                );
            }
            last = Some(button);
        }
        if let Some(last) = last {
            assert!(
                sheet.right() - last.right() <= px(24.),
                "{title} is not right-aligned"
            );
        }
    };
    let result = |status, recording_error| {
        let read = Reading {
            device: "test".into(),
            source: fixture(),
            inspected: true,
        };
        device::Panel::Result(
            Box::new(Report {
                status,
                approved: read.clone(),
                observed: Some(read),
                recording_error,
                pins: Default::default(),
                unseen: false,
            }),
            None,
        )
    };
    // A result that is shown ends the session: Apply could only stop on the changed phone.
    let ended = |cx: &mut VisualTestContext| editor.read_with(cx, |e, _| !e.connection.ready());
    finish(cx, Ok(result(Status::Different("iconState"), None)));
    dialog(
        cx,
        "iPhone updated, with differences",
        &["view-backups", "load-iphone"],
    );
    assert!(cx.debug_bounds("check-iphone-again").is_none());
    assert!(ended(cx));
    closed(cx);
    finish(cx, Ok(result(Status::Unknown("Send timed out"), None)));
    dialog(
        cx,
        "Couldn't confirm the result",
        &["view-backups", "check-iphone-again"],
    );
    assert!(cx.debug_bounds("load-iphone").is_none());
    assert!(ended(cx));
    // Tab stays inside the dialog, so the toolbar it covers can never be focused and pressed.
    for key in ["tab", "tab", "tab", "tab", "tab", "shift-tab", "shift-tab"] {
        cx.simulate_keystrokes(key);
        draw(cx);
        let inside = editor.update_in(cx, |e, window, cx| {
            e.review_focus.contains_focused(window, cx)
        });
        assert!(inside, "{key} left the dialog");
    }
    closed(cx);
    show(cx, result(Status::Verified, Some("Cannot write")));
    dialog(cx, "iPhone updated", &["load-iphone"]);
    assert!(cx.debug_bounds("view-backups").is_none());
    assert!(cx.debug_bounds("check-iphone-again").is_none());
    closed(cx);
    // A stop offers a read only when the phone is no longer what was read. That one ends the
    // session too. A shelf to empty does not.
    finish(cx, Err("iconState"));
    dialog(cx, "Nothing was sent", &["close-stopped", "load-iphone"]);
    assert!(ended(cx));
    closed(cx);
    finish(cx, Err("Nonempty shelf"));
    dialog(cx, "Nothing was sent", &["close-stopped"]);
    assert!(cx.debug_bounds("load-iphone").is_none());
    assert!(!ended(cx));
    let close = cx.debug_bounds("close-stopped").unwrap();
    cx.simulate_click(close.center(), Default::default());
    assert!(editor.read_with(cx, |e, _| e.device_panel.is_none()));
    // A job in progress cannot be closed.
    show(cx, device::Panel::Working("Applying to iPhone…"));
    dialog(cx, "Applying to iPhone…", &[]);
    cx.simulate_keystrokes("escape");
    editor.read_with(cx, |e, _| {
        assert!(matches!(e.device_panel, Some(device::Panel::Working(_))));
    });
}

// An unconfirmed result is the only record that a write may have happened.
#[test]
fn check_again_keeps_the_result_when_no_read_can_start() {
    use homefolio::recovery::{Reading, Report, Status, fixture};
    let mut app = TestAppContext::single();
    let (editor, cx) = app.add_window_view(Editor::new);
    editor.update_in(cx, |e, window, cx| {
        // No phone has been read, so nothing here can start a job.
        assert!(e.connection.selected().is_none());
        let read = Reading {
            device: "test".into(),
            source: fixture(),
            inspected: true,
        };
        e.device_panel = Some(device::Panel::Result(
            Box::new(Report {
                status: Status::Unknown("Send timed out"),
                approved: read,
                observed: None,
                recording_error: None,
                pins: Default::default(),
                unseen: false,
            }),
            None,
        ));
        e.check_again(window, cx);
        assert!(matches!(e.device_panel, Some(device::Panel::Result(..))));
    });
}

// A release build's window. The ordinary test run is a development build.
fn release(app: &mut TestAppContext) -> (gpui::Entity<Editor>, &mut VisualTestContext) {
    RELEASE.set(true);
    app.add_window_view(Editor::new)
}

// Every command in the menu bar, by name.
fn menu_items(cx: &mut VisualTestContext) -> Vec<(String, Box<dyn gpui::Action>)> {
    let menus = cx.update(|_, app| app.get_menus()).unwrap();
    let items = menus.into_iter().flat_map(|menu| menu.items);
    items
        .filter_map(|item| match item {
            gpui::OwnedMenuItem::Action { name, action, .. } => Some((name, action)),
            _ => None,
        })
        .collect()
}

#[test]
fn only_a_development_build_has_the_mcp_and_simulation_commands() {
    const OWN: [&str; 2] = ["MCP Server…", "Simulate Apply and Restore…"];
    let names = |cx: &mut VisualTestContext| -> Vec<String> {
        menu_items(cx).into_iter().map(|item| item.0).collect()
    };
    let shortcuts = |cx: &mut VisualTestContext| {
        let keys = cx.update(|_, app| app.key_bindings());
        keys.borrow().bindings_for_action(&Sharing).count()
    };
    let mut app = TestAppContext::single();
    let (_, cx) = app.add_window_view(Editor::new);
    let development = names(cx);
    assert!(
        OWN.iter()
            .all(|own| development.iter().any(|name| name == own))
    );
    assert_eq!(shortcuts(cx), 1);
    let mut app = TestAppContext::single();
    let (_, cx) = release(&mut app);
    let release = names(cx);
    assert_eq!(release.len(), development.len() - OWN.len());
    assert!(release.iter().all(|name| !OWN.contains(&name.as_str())));
    assert!(release.iter().all(|name| development.contains(name)));
    assert_eq!(shortcuts(cx), 0);
}

// GPUI records element bounds only in debug builds.
#[cfg(debug_assertions)]
#[test]
fn a_release_build_starts_with_one_read_button_and_no_layout_to_act_on() {
    use gpui::{Modifiers, MouseButton, point};
    let mut app = TestAppContext::single();
    let (editor, cx) = release(&mut app);
    cx.simulate_resize(size(px(940.), px(786.)));
    draw(cx);
    // Nothing of a layout is drawn, and the toolbar has no second Read button or tools.
    let only_read = |cx: &mut VisualTestContext| {
        draw(cx);
        let read = cx.debug_bounds("read").unwrap();
        assert_eq!(read.center().x, px(470.));
        assert!(read.top() > px(300.) && read.bottom() < px(486.));
        for id in [
            "Page(0)-0",
            "Dock-0",
            "caption-0",
            "add-page",
            "page-menu-0",
            "review",
            "undo",
            "redo",
            "find",
            "organize",
            "new-folder",
            "library",
            "shelf",
            "zoom-in",
            "zoom-out",
            "search",
            "sheet",
            "loading",
            "changes",
            "apply-iphone",
            "status-text",
        ] {
            assert!(cx.debug_bounds(id).is_none(), "{id}");
        }
        read
    };
    let read = only_read(cx);
    let untouched = |cx: &mut VisualTestContext, status: &str| {
        editor.read_with(cx, |e, cx| {
            assert!(e.blank && !e.connection.live() && !e.connection.busy());
            assert_eq!(e.connection.label(), "Homefolio");
            assert_eq!(e.draft.revision(), 0);
            assert!(!e.draft.has_history() && e.draft.preview().is_empty());
            assert_eq!(pages(&e.draft, List::Page(0)).len(), 1);
            assert!(e.selected.is_empty() && e.query.is_none() && e.naming.is_none());
            assert!(!e.review && !e.modal() && !e.show_library && !e.show_shelf);
            assert!(e.open.is_none() && e.popup.is_none() && e.lookup.is_none());
            assert!(!cx.has_active_drag() && !e.holds_work(cx));
            assert_eq!((e.zoom, e.status.as_str()), (1., status));
            // Nothing is stored for a phone that was never read.
            assert!(e.data_root.path().read_dir().unwrap().next().is_none());
        });
    };
    untouched(cx, "");
    // Every shortcut but ⌘R, which would read a phone: Organize, Profiles, Find, the changes
    // sheet, Apply, MCP, selection, navigation, undo, redo, a folder, pages and zoom.
    cx.simulate_keystrokes("cmd-o cmd-p cmd-f a cmd-i cmd-enter cmd-k escape");
    cx.simulate_keystrokes("space enter right down tab shift-tab d end home alt-enter");
    cx.simulate_keystrokes("cmd-z cmd-shift-z alt-cmd-n cmd-right cmd-down backspace");
    cx.simulate_keystrokes("alt-cmd-right cmd-backspace cmd-l cmd-shift-l cmd-= cmd-- cmd-0");
    untouched(cx, "");
    only_read(cx);
    // A click and a drag beside the button.
    let (left, mods) = (MouseButton::Left, Modifiers::default());
    let from = read.center() - point(px(0.), px(120.));
    cx.simulate_click(from, mods);
    cx.simulate_mouse_move(from, None, mods);
    cx.simulate_mouse_down(from, left, mods);
    cx.simulate_mouse_move(from + point(px(40.), px(0.)), Some(left), mods);
    draw(cx);
    untouched(cx, "");
    cx.simulate_mouse_up(from + point(px(40.), px(0.)), left, mods);
    // Every menu command but the read and the two that close the window.
    let mut ran = 0;
    for (name, action) in menu_items(cx) {
        if !["Read iPhone", "Close Window", "Quit Homefolio"].contains(&name.as_str()) {
            cx.update(|window, app| window.dispatch_action(action, app));
            cx.run_until_parked();
            ran += 1;
        }
    }
    assert_eq!(ran, 21);
    // Backups and Compare ask for a phone. Neither opens a sheet or shows a sample.
    untouched(cx, "Read an iPhone to compare");
    cx.dispatch_action(Backups);
    untouched(cx, "Read an iPhone to see its backups");
    // A development build's commands have no handler here.
    cx.dispatch_action(Simulate);
    cx.dispatch_action(Sharing);
    untouched(cx, "Read an iPhone to see its backups");
    editor.read_with(cx, |e, _| {
        assert!(e.rehearsal.is_none() && e.share.is_none())
    });
    draw(cx);
    assert!(cx.debug_bounds("read").is_some() && cx.debug_bounds("status-text").is_some());
    assert!(cx.debug_bounds("sheet").is_none() && cx.debug_bounds("Page(0)-0").is_none());
}

// After its first read a release build is the development build with a phone.
#[cfg(debug_assertions)]
#[test]
fn a_release_build_shows_the_layout_it_read_and_offers_apply_for_an_edit() {
    let mut app = TestAppContext::single();
    let (editor, cx) = release(&mut app);
    cx.simulate_resize(size(px(940.), px(786.)));
    draw(cx);
    assert!(cx.debug_bounds("Page(0)-0").is_none());
    // What a read does, without USB: the phone, then its layout.
    editor.update_in(cx, |e, window, cx| {
        e.connection.connect_fixture();
        e.install(sample::protected_page(), window, cx);
    });
    draw(cx);
    for id in ["Page(0)-0", "Page(0)-4", "caption-0", "add-page", "review"] {
        assert!(cx.debug_bounds(id).is_some(), "{id}");
    }
    // A ready phone needs no Read button.
    assert!(cx.debug_bounds("read").is_none());
    editor.read_with(cx, |e, _| {
        assert!(!e.blank && !e.apply_offered());
        assert_eq!(e.connection.label(), "Test iPhone");
        assert_eq!(e.name(e.draft.layout()[&List::Page(0)][0]), "Alpha");
        assert_eq!(e.primary_label(0), "Apply to iPhone");
    });
    // Still no MCP or rehearsal.
    cx.simulate_keystrokes("cmd-k");
    cx.dispatch_action(Sharing);
    cx.dispatch_action(Simulate);
    editor.read_with(cx, |e, _| assert!(!e.modal() && e.share.is_none()));
    // One edit: Charlie after Delta.
    editor.update_in(cx, |e, window, cx| {
        let list = List::Page(0);
        e.select(e.draft.layout()[&list][3], cx);
        e.activate(Position { list, index: 4 }, false, false, window, cx);
        assert!(!e.draft.preview().is_empty());
    });
    cx.simulate_keystrokes("cmd-i");
    draw(cx);
    for id in [
        "changes",
        "change-0",
        "apply-note",
        "cancel-review",
        "apply-iphone",
    ] {
        assert!(cx.debug_bounds(id).is_some(), "{id}");
    }
    editor.read_with(cx, |e, _| {
        assert!(e.review && e.apply_offered());
        assert_eq!(
            e.apply_note().unwrap(),
            "A backup is saved on this Mac first. iOS may close gaps or remove empty pages."
        );
    });
}
