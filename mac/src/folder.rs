// The open folder's drawer, the hover preview, folder tiles' badge and the folder commands.
use super::*;
use board::{ACCENT, Board, Frame, ROW, Run, WHITE, picture, row};
use gpui::{
    Anchor, AnchoredPositionMode, Div, DragMoveEvent, FontWeight, Role, Stateful, anchored,
    deferred, div, img, point, rgb, rgba,
};
use homefolio::FolderEdit;
use std::time::Duration;

pub(super) const UNTESTED: &str =
    "Folder changes are experimental. Check the names and contents on the iPhone after applying.";
const PEEK: Duration = Duration::from_millis(500);
const SPRING: Duration = Duration::from_millis(600);
const OPEN: Duration = Duration::from_millis(200);
const PEEK_APPS: usize = 12;
const SHEET: u32 = 0x2c2c2eff;

// One-line text entry for the find field and folder names: typing appends, Delete removes the
// last character, Command-V pastes. False for keys it does not handle.
// ponytail: the caret stays at the end and there is no input method editor. Implement
// EntityInputHandler if composed text is needed.
pub(super) fn type_text(text: &mut String, key: &gpui::Keystroke, cx: &App) -> bool {
    match key.key.as_str() {
        "v" if key.modifiers.platform => {
            if let Some(pasted) = cx.read_from_clipboard().and_then(|item| item.text()) {
                text.push_str(pasted.trim());
            }
        }
        _ if key.modifiers.platform || key.modifiers.control => return false,
        "backspace" => {
            text.pop();
        }
        "space" => text.push(' '),
        _ => match &key.key_char {
            Some(typed) => text.push_str(typed),
            None => return false,
        },
    }
    true
}

// How many apps a folder holds, on its bottom-right corner. White on near-black with a white
// ring, so it reads on any wallpaper, and the number itself carries the meaning.
pub(super) fn count_badge(apps: usize, side: f32) -> Div {
    let size = (side * 0.34).max(14.);
    row()
        .absolute()
        .right(px(-size * 0.3))
        .bottom(px(-size * 0.3))
        .h(px(size))
        .min_w(px(size))
        .px(px(size * 0.2))
        .justify_center()
        .rounded_full()
        .bg(rgba(0x000000d9))
        .border_1()
        .border_color(rgb(WHITE))
        .text_color(rgb(WHITE))
        .text_size(px(size * 0.6))
        .line_height(px(size))
        .font_weight(FontWeight::BOLD)
        .child(apps.to_string())
}

// A card drawn above everything else, beside `extent` (the tile's size) with the given corners
// meeting. It moves to the other side, then slides, to stay inside the window.
fn beside(
    extent: (f32, f32),
    corner: Anchor,
    anchor: Anchor,
    offset: gpui::Point<gpui::Pixels>,
    priority: usize,
    card: impl IntoElement,
) -> Div {
    let target = gpui::Bounds::new(point(px(0.), px(0.)), size(px(extent.0), px(extent.1)));
    div().absolute().top_0().left_0().size_full().child(
        deferred(
            anchored()
                .position_mode(AnchoredPositionMode::Local)
                .attach(target, corner)
                .anchor(anchor)
                .offset(offset)
                .snap_to_window_with_margin(px(8.))
                .child(card),
        )
        .with_priority(priority),
    )
}

impl Editor {
    // Every app in a folder, page by page.
    pub(super) fn folder_apps(&self, id: PlacementId) -> Vec<PlacementId> {
        pages(&self.draft, List::Folder(id, 0))
            .iter()
            .flat_map(|list| self.draft.layout()[list].iter().copied())
            .collect()
    }

    // Open the folder with focus on its first app, or close it when it is open.
    pub(super) fn toggle_folder(
        &mut self,
        id: PlacementId,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.open.is_some_and(|open| open.0 == id) {
            self.close_folder(w, cx);
        } else {
            let list = List::Folder(id, 0);
            self.go(Position { list, index: 0 }, w, cx);
        }
    }

    // Close the drawer and focus the folder's tile.
    pub(super) fn close_folder(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        if let Some((id, _)) = self.open.take() {
            self.naming = None;
            self.go(locate(&self.draft, id), w, cx);
        }
    }

    // The apps a new folder would hold: the selection when it includes `id`, else `id`. Empty
    // unless all are apps. The folder takes the first one's place, which must not be in a
    // folder or the App Library.
    pub(super) fn folder_candidates(&self, id: Option<PlacementId>) -> Vec<PlacementId> {
        let mut ids = match id {
            Some(id) if !self.selected.contains(&id) => vec![id],
            _ => self.selected.clone(),
        };
        let snapshot = self.draft.snapshot();
        if ids
            .iter()
            .any(|&id| !snapshot.movable(id) || snapshot.widget(id) || self.is_folder(id))
        {
            return Vec::new();
        }
        ids.sort_by_key(|&id| {
            matches!(
                locate(&self.draft, id).list,
                List::Folder(..) | List::Library
            )
        });
        ids
    }

    fn new_folder_label(&self, ids: &[PlacementId]) -> String {
        match ids {
            [one] => format!("New folder with {}", self.name(*one)),
            _ => format!("New folder with {} apps", ids.len()),
        }
    }

    pub(super) fn new_folder_entry(&self, id: PlacementId) -> Option<(&'static str, String, Run)> {
        let ids = self.folder_candidates(Some(id));
        (!ids.is_empty()).then(|| {
            let label = self.new_folder_label(&ids);
            let run: Run = Box::new(move |this, w, cx| this.new_folder(ids.clone(), w, cx));
            ("popup-new-folder", label, run)
        })
    }

    // Put the apps in a new folder, open it and edit its name.
    pub(super) fn new_folder(
        &mut self,
        ids: Vec<PlacementId>,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if ids.is_empty() {
            self.status = "Select apps to put in a new folder".into();
            cx.notify();
            return;
        }
        let label = self.new_folder_label(&ids);
        match self.draft.create_folder(&ids, "") {
            Ok(folder) => {
                self.clear(w, cx);
                self.sync_slots(cx);
                let list = List::Folder(folder, 0);
                self.go(Position { list, index: 0 }, w, cx);
                self.naming = Some((self.name(folder).to_owned(), true));
                self.status = label;
            }
            Err(error) => {
                self.status = self.explain_for(&ids, error);
                cx.notify();
            }
        }
    }

    // The target goes first so the new folder takes its position.
    pub(super) fn folder_drop(
        &self,
        pos: Position,
        zone: Option<board::DropZone>,
        option: bool,
    ) -> Option<Vec<PlacementId>> {
        if matches!(zone, Some(board::DropZone::Insert(_)))
            || (!option && zone != Some(board::DropZone::NewFolder))
        {
            return None;
        }
        let target = self.item(pos)?;
        if self.selected.is_empty()
            || self.selected.contains(&target)
            || !matches!(pos.list, List::Page(_) | List::Dock | List::Shelf)
        {
            return None;
        }
        let ids: Vec<_> = std::iter::once(target)
            .chain(self.selected.iter().copied())
            .collect();
        let snapshot = self.draft.snapshot();
        ids.iter()
            .all(|&id| snapshot.movable(id) && !snapshot.widget(id) && !self.is_folder(id))
            .then_some(ids)
    }

    pub(super) fn folder_entries(&self, id: PlacementId) -> Vec<(&'static str, String, Run)> {
        let open = self.open.is_some_and(|open| open.0 == id);
        vec![
            (
                "popup-open",
                if open { "Close Folder" } else { "Open Folder" }.into(),
                Box::new(move |this, w, cx| this.toggle_folder(id, w, cx)),
            ),
            (
                "popup-rename",
                "Rename…".into(),
                Box::new(move |this, w, cx| {
                    if this.open.is_none_or(|open| open.0 != id) {
                        this.toggle_folder(id, w, cx);
                    }
                    this.start_naming(cx);
                }),
            ),
            (
                "popup-ungroup",
                format!("Ungroup {}", self.name(id)),
                Box::new(move |this, w, cx| this.ungroup(id, w, cx)),
            ),
        ]
    }

    pub(super) fn start_naming(&mut self, cx: &mut Context<Self>) {
        if let Some((id, _)) = self.open {
            self.naming = Some((self.name(id).to_owned(), true));
            cx.notify();
        }
    }

    // Return renames, Esc cancels. The first key replaces the selected name.
    pub(super) fn naming_key(&mut self, event: &KeyDownEvent, cx: &mut Context<Self>) {
        let key = &event.keystroke;
        let Some((text, all)) = self.naming.as_mut() else {
            return;
        };
        match key.key.as_str() {
            "escape" => self.naming = None,
            "enter" => self.commit_name(cx),
            _ if *all => {
                let mut fresh = String::new();
                if type_text(&mut fresh, key, cx) {
                    *text = fresh;
                    *all = false;
                }
            }
            _ => {
                type_text(text, key, cx);
            }
        }
        cx.notify();
    }

    fn commit_name(&mut self, cx: &mut Context<Self>) {
        let (Some((id, _)), Some((text, _))) = (self.open, self.naming.take()) else {
            return;
        };
        let before = self.name(id).to_owned();
        match self.draft.rename_folder(id, &text) {
            Ok(()) => {
                self.sync_slots(cx);
                self.status = if self.name(id) == before {
                    String::new()
                } else {
                    format!("Renamed {before} to {}", self.name(id))
                };
            }
            Err(_) => {
                self.status = "Folder names need 1 to 60 characters".into();
                self.naming = Some((text, false));
            }
        }
    }

    // Take the apps out of the folder. Those without room go to the shelf.
    pub(super) fn ungroup(&mut self, id: PlacementId, w: &mut Window, cx: &mut Context<Self>) {
        let name = self.name(id).to_owned();
        let first = self.folder_apps(id).first().copied();
        let shelf = self.draft.shelf().len();
        match self.draft.dissolve_folder(id) {
            Ok(()) => {
                self.clear(w, cx);
                self.sync_slots(cx);
                if let Some(app) = first {
                    self.go(locate(&self.draft, app), w, cx);
                }
                self.status = match self.draft.shelf().len() - shelf {
                    0 => format!("Ungrouped {name}"),
                    1 => format!("Ungrouped {name} · 1 app moved to the shelf"),
                    n => format!("Ungrouped {name} · {n} apps moved to the shelf"),
                };
            }
            Err(error) => {
                self.status = self.explain_for(&[id], error);
                cx.notify();
            }
        }
    }

    // Rest on a folder tile: after a moment a drag opens it, otherwise it shows a preview.
    fn hold(
        &mut self,
        id: PlacementId,
        host: Option<List>,
        delay: Duration,
        cx: &mut Context<Self>,
    ) {
        self.ticket += 1;
        let ticket = self.ticket;
        self.held = Some((id, host, ticket));
        cx.spawn(async move |this, cx| {
            cx.background_executor().timer(delay).await;
            this.update(cx, |this, cx| {
                if this.held.is_none_or(|held| held.2 != ticket) {
                    return;
                }
                this.held = None;
                if cx.has_active_drag() {
                    this.open = Some((id, 0));
                    this.naming = None;
                } else {
                    this.peek = Some((id, host));
                }
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    // A folder tile: marked while open or holding a search match, with its preview beside it,
    // spring-loaded only while a drop would put an app inside.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn folder_tile(
        &self,
        mut tile: Stateful<Div>,
        pos: Position,
        host: Option<List>,
        extent: (f32, f32),
        found: bool,
        board: &Board,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let id = self.item(pos).expect("folder");
        let open = self.open.is_some_and(|open| open.0 == id);
        if open || found {
            tile = tile.border_color(rgb(ACCENT));
        }
        if open {
            tile = tile.bg(rgba(0xffffff33));
        }
        let apps = !self.selected.is_empty() && !self.selected.iter().any(|&s| self.is_folder(s));
        if apps && !open {
            let split = board.split_target(pos.list).is_some();
            tile = tile.on_drag_move(cx.listener(
                move |this, event: &DragMoveEvent<PlacementId>, _, cx| {
                    let (at, bounds) = (event.event.position, event.bounds);
                    let x = (at.x - bounds.origin.x) / bounds.size.width;
                    let inside = bounds.contains(&at)
                        && (0.25..=0.75).contains(&x)
                        && (!split || at.y >= bounds.center().y);
                    let held = this.held.is_some_and(|h| h.0 == id && h.1 == host);
                    if inside && !held {
                        this.hold(id, host, SPRING, cx);
                    } else if !inside && held {
                        this.held = None;
                    }
                },
            ));
        }
        tile = tile.on_hover(cx.listener(move |this, hovered: &bool, _, cx| {
            if *hovered {
                if !cx.has_active_drag()
                    && this.popup.is_none()
                    && this.open.is_none_or(|open| open.0 != id)
                {
                    this.hold(id, host, PEEK, cx);
                }
                return;
            }
            if this.held.is_some_and(|h| h.0 == id && h.1 == host) {
                this.held = None;
            }
            if this.peek == Some((id, host)) {
                this.peek = None;
                cx.notify();
            }
        }));
        // The preview hangs below the tile, or above it when the window ends first, so the
        // tile itself stays visible.
        let peek = !board.inert
            && !open
            && self.peek == Some((id, host))
            && self.popup.is_none()
            && !cx.has_active_drag();
        if peek {
            let bubble = self.peek_bubble(id);
            let offset = point(px(0.), px(6.));
            tile = tile.child(beside(
                extent,
                Anchor::BottomLeft,
                Anchor::TopLeft,
                offset,
                2,
                bubble,
            ));
        }
        tile
    }

    // The drawer's width at page pitch `p`: the folder grid's columns, padding and border.
    fn drawer_width(&self, id: PlacementId, p: f32) -> f32 {
        let columns = self.draft.snapshot().grid(List::Folder(id, 0)).0;
        columns as f32 * p + 2. * (p * 0.22).round() + 2.
    }

    // A folder page's rows in use, plus one spare, up to the folder grid.
    fn drawer_rows(&self, list: List) -> usize {
        let rows = self.draft.snapshot().grid(list).1;
        let slots = self.draft.slots(list);
        let used = slots.iter().map(|c| c.row + c.height).max().unwrap_or(1);
        (used + 1).min(rows)
    }

    // The drawer's height as `folder_drawer` lays it out: border, padding, title, grid, dots.
    fn drawer_height(&self, id: PlacementId, page: usize, q: f32) -> f32 {
        let grid = self.drawer_rows(List::Folder(id, page)) as f32 * ROW * q;
        let dots = if self.draft.folder_pages(id) > 1 {
            6. + 18.
        } else {
            0.
        };
        2. + 2. * (q * 0.22).round() + 28. + 6. + grid + dots
    }

    // The middle of the folder's tile, from the top of the phone screen it is drawn on.
    fn folder_row(&self, id: PlacementId, p: f32, screen_h: f32) -> Option<f32> {
        let at = locate(&self.draft, id);
        match at.list {
            List::Page(_) => {
                let cell = self.draft.slots(at.list).get(at.index).copied()?;
                Some(0.5 * p + (cell.row as f32 + cell.height as f32 / 2.) * ROW * p)
            }
            // The dock bar's middle. See `screen`.
            List::Dock => Some(screen_h - 0.2 * p - 0.65 * p),
            _ => None,
        }
    }

    // The open folder's drawer and a closing one, each with the page it follows, and the width
    // they take from the strip now. The pages slide apart over `OPEN` as the drawer opens, the
    // strip keeps the drawer in view meanwhile, and they slide back as it closes.
    pub(super) fn drawers(
        &mut self,
        p: f32,
        gap: f32,
        screen_h: f32,
        board: &Board,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> (Vec<(usize, gpui::AnyElement)>, f32) {
        let now = cx.background_executor().now();
        let open = self.open.map(|(id, page)| {
            let host = match locate(&self.draft, id).list {
                List::Page(n) => n,
                _ => page_number(self.active),
            };
            // Half a gap more after it: the drawer sits nearer its own page than the next, and
            // off the window's edge when scrolled into view.
            (id, page, host, 1.5 * gap + self.drawer_width(id, p))
        });
        if open.map(|o| o.0) != self.drawn.map(|d| d.0) {
            self.closing = self.drawn.map(|(_, host, width)| (host, width));
            self.moved = Some(now);
        }
        self.drawn = open.map(|(id, _, host, width)| (id, host, width));
        let sliding = self.moved.is_some();
        let t = self.moved.map_or(1., |at| {
            gpui::ease_out_quint()(((now - at).as_secs_f32() / OPEN.as_secs_f32()).min(1.))
        });
        if t < 1. {
            window.request_animation_frame();
        } else {
            self.moved = None;
            self.closing = None;
        }
        let mut drawers = Vec::new();
        let mut room = 0.;
        if let Some((id, page, host, width)) = open {
            // Through the frame where the slide ends, so the drawer is in view at full width.
            if sliding {
                self.scroll.scroll_to_item(host);
            }
            room += width * t;
            // A line across the gap at the folder's row points from the page to the drawer.
            // The drawer starts at the top of the screen, and moves down only as far as needed
            // to meet a lower folder's row, as in the dock.
            let row = self.folder_row(id, p, screen_h);
            let height = self.drawer_height(id, page, p);
            let top = row.map_or(0., |y| {
                (y + ROW * p - height).clamp(0., (screen_h - height).max(0.))
            });
            let link = row.map(|y| {
                div()
                    .debug_selector(|| "folder-link".into())
                    .absolute()
                    .left_0()
                    .top(px(y - 2.))
                    .w(px(gap))
                    .h(px(4.))
                    .rounded_full()
                    .bg(rgb(ACCENT))
            });
            let drawer = self.folder_drawer(id, page, p, screen_h, board, cx);
            let slot = div()
                .relative()
                .flex_none()
                .w(px(width * t))
                .h(px(screen_h))
                .overflow_hidden()
                .children(link)
                .child(drawer.absolute().top(px(top)).left(px(gap)));
            drawers.push((host, slot.into_any_element()));
        }
        if let Some((host, width)) = self.closing {
            room += width * (1. - t);
            let slot = div().flex_none().w(px(width * (1. - t)));
            drawers.push((host, slot.into_any_element()));
        }
        (drawers, room)
    }

    // The open folder: its name, one page by the reported folder grid at the pages' pitch, and
    // page dots. Its rows in use show, plus one spare.
    fn folder_drawer(
        &self,
        id: PlacementId,
        page: usize,
        q: f32,
        screen_h: f32,
        board: &Board,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let list = List::Folder(id, page);
        let columns = self.draft.snapshot().grid(list).0;
        let slots = self.draft.slots(list);
        let frame = Frame {
            x: 0.,
            y: 0.,
            pitch: q,
            cell_h: ROW * q,
            labels: true,
            host: None,
            flow: false,
        };
        let end = |list| Position {
            list,
            index: self.draft.layout()[&list].len(),
        };
        let grid =
            div()
                .id("folder-grid")
                .relative()
                .flex_none()
                .w(px(columns as f32 * q))
                .h(px(self.drawer_rows(list) as f32 * ROW * q))
                .children(slots.iter().enumerate().map(|(index, cell)| {
                    self.tile(Position { list, index }, cell, board, &frame, cx)
                }))
                .children(self.outlines(list, board, &frame));
        let name = self.name(id).to_owned();
        let field = row()
            .id("folder-title")
            .debug_selector(|| "folder-title".into())
            .flex_1()
            .min_w_0()
            .h(px(28.))
            .px(px(6.))
            .rounded(px(6.))
            .font_weight(FontWeight::SEMIBOLD)
            .text_size(px(15.));
        let title = match &self.naming {
            Some((text, all)) => field
                .role(Role::TextInput)
                .aria_label("Folder name")
                .aria_value(text.clone())
                .bg(rgba(0xffffff26))
                .border_1()
                .border_color(rgb(ACCENT))
                .child(
                    div()
                        .truncate()
                        .when(*all, |text| text.bg(rgba(0x0a7affb3)).rounded(px(3.)))
                        .child(text.clone()),
                )
                .when(!*all, |field| {
                    field.child(div().flex_none().w(px(1.5)).h(px(16.)).bg(rgb(WHITE)))
                }),
            None => field
                .role(Role::Button)
                .aria_label(format!("{name}, rename"))
                .cursor_text()
                .hover(|s| s.bg(rgba(0xffffff1f)))
                .child(div().truncate().child(name.clone()))
                .on_click(cx.listener(|this, _, _, cx| this.start_naming(cx))),
        };
        let close = row()
            .id("folder-close")
            .debug_selector(|| "folder-close".into())
            .role(Role::Button)
            .aria_label("Close folder")
            .flex_none()
            .size(px(24.))
            .justify_center()
            .rounded_full()
            .cursor_pointer()
            .bg(rgba(0xffffff26))
            .hover(|s| s.bg(rgba(0xffffff40)))
            .child(img(self.glyph("clear", WHITE)).size(px(14.)))
            .on_click(cx.listener(|this, _, w, cx| this.close_folder(w, cx)));
        let pages = self.draft.folder_pages(id);
        let dots = row().justify_center().children((0..pages).map(|n| {
            let dot = row()
                .id(("folder-page", n))
                .debug_selector(move || format!("folder-page-{n}"))
                .role(Role::Button)
                .aria_label(format!("{name} page {}", n + 1))
                .size(px(18.))
                .justify_center()
                .rounded_full()
                .cursor_pointer()
                .child(div().size(px(7.)).rounded_full().bg(if n == page {
                    rgba(0xffffffff)
                } else {
                    rgba(0xffffff66)
                }))
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.open = Some((id, n));
                    cx.notify();
                }));
            self.target(dot, end(List::Folder(id, n)), cx)
        }));
        let drawer = div()
            .id("folder-panel")
            .debug_selector(|| "folder-panel".into())
            .role(Role::Group)
            .aria_label(format!("{name} folder"))
            .w(px(self.drawer_width(id, q)))
            // ponytail: a folder grid taller than a phone screen is cut off at the bottom.
            // Scroll the grid if a device ever reports one.
            .max_h(px(screen_h))
            .overflow_hidden()
            .flex()
            .flex_col()
            .gap(px(6.))
            .p(px((q * 0.22).round()))
            .rounded(px(q * 0.3))
            .bg(rgba(SHEET))
            .border_1()
            .border_color(rgba(0xffffff33))
            .shadow_lg()
            .text_color(rgb(WHITE))
            .text_size(px(12.))
            .child(row().gap(px(8.)).child(title).child(close))
            .child(grid)
            .when(pages > 1, |drawer| drawer.child(dots));
        // The drawer's free space takes an app at the end of the page shown. It keeps its own
        // fill under a drag.
        self.target(drawer, end(list), cx)
            .drag_over::<PlacementId>(|s, _, _, _| s.bg(rgba(SHEET)).border_color(rgba(0xffffff80)))
    }

    // Every app in a folder as small icons with names, up to 12.
    fn peek_bubble(&self, id: PlacementId) -> Div {
        let apps = self.folder_apps(id);
        let more = apps.len().saturating_sub(PEEK_APPS);
        div()
            .debug_selector(|| "folder-peek".into())
            .w(px(4. * 64. + 16.))
            .p(px(8.))
            .flex()
            .flex_col()
            .gap(px(6.))
            .rounded(px(12.))
            .bg(rgba(SHEET))
            .border_1()
            .border_color(rgba(0xffffff33))
            .shadow_lg()
            .text_color(rgb(WHITE))
            .text_size(px(11.))
            .child(
                div()
                    .px(px(4.))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_size(px(12.))
                    .child(self.name(id).to_owned()),
            )
            .child(div().flex().flex_wrap().gap_y(px(4.)).children(
                apps.iter().take(PEEK_APPS).map(|&app| {
                    div()
                        .w(px(64.))
                        .flex()
                        .flex_col()
                        .items_center()
                        .gap(px(2.))
                        .child(picture(self.name(app), self.icons.get(&app), 30.))
                        .child(
                            div()
                                .max_w_full()
                                .px(px(2.))
                                .truncate()
                                .child(self.name(app).to_owned()),
                        )
                }),
            ))
            .when(more > 0, |el| {
                el.child(
                    div()
                        .px(px(4.))
                        .text_color(rgba(0xffffffb3))
                        .child(format!("+{more} more")),
                )
            })
    }

    // Folder edits for the review, in plain words.
    pub(super) fn folder_lines(&self) -> Vec<String> {
        self.draft
            .folder_edits()
            .into_iter()
            .map(|edit| match edit {
                FolderEdit::Created { id, name } => match self.folder_apps(id).len() {
                    1 => format!("New folder {name} with 1 app"),
                    n => format!("New folder {name} with {n} apps"),
                },
                FolderEdit::Renamed { from, to, .. } => format!("Renamed {from} to {to}"),
                FolderEdit::Removed { name, .. } => format!("Removed folder {name}"),
            })
            .collect()
    }
}
