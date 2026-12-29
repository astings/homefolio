use super::*;
use gpui::{
    AnimationExt, ClickEvent, Div, DragMoveEvent, ExternalPaths, FontWeight, MouseButton,
    MouseDownEvent, ObjectFit, PathPromptOptions, Role, Stateful, WindowAppearance, deferred, div,
    img, rgb, rgba,
};
use homefolio::{Change, usb::Backdrop};
use std::{collections::BTreeSet, os::unix::fs::DirBuilderExt, path::Path};

// Where the phone's latest preview is kept, by kind. Only one is kept at a time.
fn phone_wallpaper(kind: Backdrop) -> &'static str {
    match kind {
        Backdrop::Lock => "phone-lockscreen",
        Backdrop::Home => "phone-wallpaper",
    }
}

// Design tokens. Neutral fills are translucent so they work on light and dark surfaces.
pub(super) const ACCENT: u32 = 0x0a7aff;
pub(super) const LINE: u32 = 0x7f7f7f40;
pub(super) const FILL: u32 = 0x7f7f7f2e;
const FILL_HOVER: u32 = 0x7f7f7f4d;
pub(super) const WHITE: u32 = 0xffffff;
const TOOLBAR: f32 = 52.;
const FOOTER: f32 = 36.;
// Space kept clear for the window's traffic lights.
const INSET: f32 = 84.;
const TRACK: f32 = 110.;
const KNOB: f32 = 12.;
pub(super) const ZOOM_MIN: f32 = 0.35;
// Row height and icon size relative to the cell width.
pub(super) const ROW: f32 = 1.14;
pub(super) const ICON: f32 = 0.76;

pub(super) struct Theme {
    bg: u32,
    bar: u32,
    ink: u32,
    muted: u32,
    warn: u32,
}

const LIGHT: Theme = Theme {
    bg: 0xececec,
    bar: 0xf6f6f6,
    ink: 0x1d1d1f,
    muted: 0x5f5f64,
    warn: 0xa84300,
};
const DARK: Theme = Theme {
    bg: 0x1c1c1e,
    bar: 0x2a2a2d,
    ink: 0xf2f2f7,
    muted: 0xa5a5ad,
    warn: 0xff9f0a,
};

fn theme(window: &Window) -> &'static Theme {
    match window.appearance() {
        WindowAppearance::Dark | WindowAppearance::VibrantDark => &DARK,
        _ => &LIGHT,
    }
}

const GLYPHS: [(&str, &str); 17] = [
    ("up", "m6 15 6-6 6 6"),
    ("down", "m6 9 6 6 6-6"),
    ("clear", "M7 7l10 10M17 7 7 17"),
    ("undo", "M9 14 4 9l5-5M4 9h10a6 6 0 0 1 0 12h-3"),
    ("redo", "m15 14 5-5-5-5M20 9H10a6 6 0 0 0 0 12h3"),
    (
        "find",
        "M11 4a7 7 0 1 0 0 14 7 7 0 0 0 0-14zM20 20l-3.5-3.5",
    ),
    (
        "photo",
        "M5 5h14a2 2 0 0 1 2 2v10a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2V7a2 2 0 0 1 2-2zM3 16l5-5 4 4 3-3 6 6M15.5 9.5h.01",
    ),
    (
        "organize",
        "M4 4h7v7H4zM13 4h7v7h-7zM4 13h7v7H4zM13 13h7v7h-7z",
    ),
    (
        "new-folder",
        "M2 6a2 2 0 0 1 2-2h5l3 3h8a2 2 0 0 1 2 2v9a2 2 0 0 1-2 2H4a2 2 0 0 1-2-2zM12 10v7M8.5 13.5h7",
    ),
    (
        "mcp",
        "M9 12h6M7 8H6a4 4 0 0 0 0 8h1M17 8h1a4 4 0 0 1 0 8h-1",
    ),
    ("lock", "M7 11V8a5 5 0 0 1 10 0v3M6 11h12v9H6z"),
    ("plus", "M12 5v14M5 12h14"),
    ("minus", "M5 12h14"),
    ("back", "m15 5-7 7 7 7"),
    ("shift", "M4 12h16M8 8l-4 4 4 4M16 8l4 4-4 4"),
    (
        "library",
        "M5 4h14a2 2 0 0 1 2 2v12a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2V6a2 2 0 0 1 2-2zM9 4v16",
    ),
    (
        "shelf",
        "M5 4h14a2 2 0 0 1 2 2v12a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2V6a2 2 0 0 1 2-2zM15 4v16",
    ),
];

pub(super) fn glyphs() -> BTreeMap<(&'static str, u32), Arc<Image>> {
    let mut all = BTreeMap::new();
    for (name, path) in GLYPHS {
        for color in [LIGHT.ink, DARK.ink, WHITE] {
            all.insert((name, color), art::svg(&format!(
                r##"<svg xmlns="http://www.w3.org/2000/svg" width="48" height="48" viewBox="0 0 24 24" fill="none" stroke="#{color:06x}" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><path d="{path}"/></svg>"##
            )));
        }
    }
    all
}

pub(super) fn row() -> Div {
    div().flex().items_center()
}

fn control(id: impl Into<String>, label: impl Into<String>) -> Stateful<Div> {
    let id = id.into();
    row()
        .id(id.clone())
        .debug_selector(|| id.clone())
        .accessibility_id(id)
        .role(Role::Button)
        .aria_label(label.into())
        .focusable()
        .tab_stop(true)
        .cursor_pointer()
        .flex_none()
        .h(px(28.))
        .rounded(px(6.))
        .border_1()
        .border_color(rgba(0))
        .justify_center()
        .text_size(px(13.))
        .focus(|s| s.border_color(rgb(ACCENT)))
}

pub(super) fn button(id: impl Into<String>, label: impl Into<String>) -> Stateful<Div> {
    let label = label.into();
    control(id, label.clone())
        .px(px(10.))
        .bg(rgba(FILL))
        .hover(|s| s.opacity(0.75))
        .child(label)
}

pub(super) fn accent(button: Stateful<Div>) -> Stateful<Div> {
    button.bg(rgb(ACCENT)).text_color(rgb(WHITE))
}

pub(super) fn picture(name: &str, image: Option<&Arc<Image>>, side: f32) -> Div {
    let initial = name.chars().next().unwrap_or('?').to_string();
    let placeholder = move || {
        row()
            .size_full()
            .rounded(px(side * 0.23))
            .justify_center()
            .text_size(px(side * 0.45))
            .font_weight(FontWeight::SEMIBOLD)
            .bg(rgb(0x8e8e93))
            .text_color(rgb(WHITE))
            .child(initial.clone())
            .into_any_element()
    };
    let bounds = div()
        .size(px(side))
        .flex_none()
        .rounded(px(side * 0.23))
        .overflow_hidden();
    match image {
        Some(icon) => bounds.child(
            img(icon.clone())
                .size_full()
                .rounded(px(side * 0.23))
                .with_loading(placeholder.clone())
                .with_fallback(placeholder),
        ),
        None => bounds.child(placeholder()),
    }
}

// What follows the pointer: the dragged tile at its size on screen, drawn as on the page.
// GPUI keeps it at the offset where it was grabbed.
struct Drag {
    editor: gpui::Entity<Editor>,
    id: PlacementId,
    // Tile width and height, and the page pitch, in points.
    size: (f32, f32),
    side: f32,
    count: usize,
}

impl Render for Drag {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let editor = self.editor.read(cx);
        let (id, side, (width, height)) = (self.id, self.side, self.size);
        let icon = side * ICON;
        let body = if editor.draft.snapshot().widget(id) {
            div()
                .size_full()
                .p(px((side - icon) / 2.))
                .child(editor.widget(id, width > height, side))
        } else if editor.is_folder(id) {
            editor.folder(id, icon).shadow_lg()
        } else {
            picture(editor.name(id), editor.icons.get(&id), icon).shadow_lg()
        };
        let split = matches!(
            editor.hover_zone(),
            Some(DropZone::Swap | DropZone::Add { .. } | DropZone::NewFolder)
        );
        row()
            .w(px(width))
            .h(px(height))
            .flex_col()
            .justify_center()
            .opacity(if split { 0. } else { 0.8 })
            .debug_selector(|| "drag-preview".into())
            .child(body)
            .when(self.count > 1, |el| el.child(badge(self.count)))
    }
}

fn badge(n: usize) -> Div {
    row()
        .absolute()
        .top_0()
        .right_0()
        .size(px(18.))
        .rounded_full()
        .justify_center()
        .bg(rgb(ACCENT))
        .text_color(rgb(WHITE))
        .font_weight(FontWeight::BOLD)
        .text_size(px(11.))
        .child(n.to_string())
}

// Where one list is drawn inside a screen. `host` marks a dock copy on a page other than the active one.
pub(super) struct Frame {
    pub(super) x: f32,
    pub(super) y: f32,
    pub(super) pitch: f32,
    pub(super) cell_h: f32,
    pub(super) labels: bool,
    pub(super) host: Option<List>,
    // Side panels lay tiles out in reading order so a scroll handle can find them.
    pub(super) flow: bool,
}

// A whole page being dragged to a new position, by its number.
#[derive(Clone, Copy)]
struct PageDrag(usize);

struct Chip(String);

impl Render for Chip {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
            .px(px(12.))
            .py(px(5.))
            .rounded_full()
            .bg(rgb(ACCENT))
            .text_color(rgb(WHITE))
            .text_size(px(12.))
            .font_weight(FontWeight::SEMIBOLD)
            .shadow_lg()
            .child(self.0.clone())
    }
}

pub(super) const PANEL: f32 = 68.;
pub(super) const PROTECTED_PAGE: &str = "This page holds an item Homefolio cannot move";
pub(super) const ONLY_PAGE: &str = "Keep at least one page";
const SLIDE: std::time::Duration = std::time::Duration::from_millis(260);

fn panel_width() -> f32 {
    homefolio::SIDE_COLUMNS as f32 * PANEL + 34.
}

fn screen_size(pitch: f32, columns: usize, rows: usize, dock: usize) -> (f32, f32) {
    (
        columns.max(dock) as f32 * pitch + 0.7 * pitch,
        pitch * screen_factor(rows),
    )
}

// Top inset, rows, gap, dock and bottom inset in cell widths.
fn screen_factor(rows: usize) -> f32 {
    0.5 + rows as f32 * ROW + 0.25 + 1.3 + 0.2
}

// What a secondary click opened a menu for.
#[derive(Clone, Copy)]
pub(super) enum Popup {
    Item(Position),
    Page(usize),
    // The footer's Wallpaper control.
    Wallpaper,
}

pub(super) type Run = Box<dyn Fn(&mut Editor, &mut Window, &mut Context<Editor>)>;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum DropZone {
    Insert(bool),
    Swap,
    NewFolder,
    Add {
        app: PlacementId,
        folder: PlacementId,
    },
}

#[derive(Default)]
pub(super) struct Board {
    pub(super) target: Option<Position>,
    shifted: Vec<PlacementId>,
    // Where the selection would go, and the layout it would make. No layout means refused.
    to: Option<Position>,
    next: Option<Layout>,
    // The page cell a dragged item is aimed at, when it is over its own tile.
    anchor: Option<(usize, usize)>,
    // A single app or folder picked up from a page or the dock.
    source: Option<PlacementId>,
    zone: Option<DropZone>,
    // The selection would move. Its own tiles fade so the outlines read.
    moving: bool,
    // A sheet covers the pages, so their icons leave the tab order.
    pub(super) inert: bool,
    // Option is held: dropping an app on another makes a folder.
    pub(super) option: bool,
    // Search matches, and the one stepped to.
    found: Vec<Position>,
}

impl Board {
    fn split_cue(&self) -> bool {
        match self.zone {
            Some(DropZone::NewFolder) => true,
            Some(DropZone::Swap | DropZone::Add { .. }) => self.next.is_some(),
            _ => false,
        }
    }

    pub(super) fn split_target(&self, list: List) -> Option<PlacementId> {
        self.source
            .filter(|_| matches!(list, List::Page(_) | List::Dock))
    }

    // The app moves into the folder even if the user picked up the folder.
    fn movers<'a>(&'a self, selected: &'a [PlacementId]) -> &'a [PlacementId] {
        match &self.zone {
            Some(DropZone::Add { app, .. }) => std::slice::from_ref(app),
            _ => selected,
        }
    }
}

impl Editor {
    fn hover_zone(&self) -> Option<DropZone> {
        self.zone
            .filter(|&(at, _)| Some(at) == self.hover)
            .map(|(_, zone)| zone)
    }

    pub(super) fn selection_label(&self) -> String {
        match self.selected.as_slice() {
            [id] => self.name(*id).to_owned(),
            items => format!("{} items", items.len()),
        }
    }

    fn drop_at(&self, pos: Position, zone: Option<DropZone>) -> Position {
        let folder = match zone {
            Some(DropZone::Add { folder, .. }) => folder,
            None if let Some(id) = self.item(pos)
                && self.is_folder(id)
                && !self.selected.iter().any(|&item| self.is_folder(item)) =>
            {
                id
            }
            _ => return pos,
        };
        let list = List::Folder(folder, self.draft.folder_pages(folder) - 1);
        Position {
            list,
            index: self.draft.layout()[&list].len(),
        }
    }

    pub(super) fn feedback(&self, board: &mut Board, dragging: bool) -> String {
        if let Some(query) = &self.query {
            if query.is_empty() {
                return "Type an app or folder name · ↑ ↓ cycle matches · Return to focus".into();
            }
            let found = matches(&self.draft, query);
            if let Some(&pos) = found.get(self.result) {
                let place = match pos.list {
                    List::Folder(id, page) => format!("in {}, page {}", self.name(id), page + 1),
                    _ => self.location(pos),
                };
                return format!(
                    "{} of {}   {} · {place}   ↑ ↓ cycle · Return to focus",
                    self.result + 1,
                    found.len(),
                    self.name(self.item(pos).unwrap()),
                );
            }
            return "No match · Try another name".into();
        }
        if !self.selected.is_empty() {
            let selection = self.selection_label();
            if let Some(pos) = board.target {
                let folder = self.item(pos).is_some_and(|id| self.is_folder(id));
                let target = if dragging {
                    board.zone = self.hover_zone();
                    self.drop_at(pos, board.zone)
                } else {
                    pos
                };
                let movers = board.movers(&self.selected);
                let to = destination(&self.draft, movers, target);
                let prefix = if folder && !dragging {
                    "Return opens folder · Shift + Return: "
                } else {
                    ""
                };
                let anchor = self.anchor.filter(|a| dragging && a.0 == pos.list);
                if dragging && let Some(ids) = self.folder_drop(pos, board.zone, board.option) {
                    if board.zone == Some(DropZone::Swap) {
                        board.zone = Some(DropZone::NewFolder);
                    }
                    let names: Vec<_> = ids.iter().map(|&id| self.name(id)).collect();
                    return match names.as_slice() {
                        [a, b] => format!("New folder with {a} and {b}"),
                        [a, rest @ ..] => format!("New folder with {a} and {} others", rest.len()),
                        _ => String::new(),
                    };
                }
                let proposed = match (anchor, board.zone) {
                    (Some((list, row, column)), _) => {
                        board.anchor = Some((row, column));
                        self.draft.proposed_at(&self.selected, list, row, column)
                    }
                    (None, Some(DropZone::Insert(after))) => {
                        let index = pos.index + usize::from(after);
                        self.draft
                            .proposed_insert(&self.selected, Position { index, ..pos })
                    }
                    _ => self.draft.proposed(movers, to),
                };
                let to = if anchor.is_some() { pos } else { to };
                board.to = Some(to);
                let preview = proposed.and_then(|next| {
                    let changes = self.draft.preview_layout(&next);
                    board.next = Some(next);
                    changes
                });
                match preview {
                    Err(error) => return format!("{prefix}{}", self.explain(error)),
                    Ok(changes) if !changes.is_empty() => {
                        if let Some(DropZone::Add { app, folder }) = board.zone {
                            return format!("Add {} to {}", self.name(app), self.name(folder));
                        }
                        board.moving = true;
                        board.shifted = changes
                            .into_iter()
                            .map(|c| c.id)
                            .filter(|id| !self.selected.contains(id))
                            .collect();
                        let snapshot = self.draft.snapshot();
                        let widget = self.selected.iter().any(|&id| snapshot.widget(id));
                        let action = match (board.zone, board.shifted.as_slice()) {
                            (Some(DropZone::Insert(after)), shifted) => format!(
                                "Insert {selection} {} {} · shifts {}",
                                if after { "after" } else { "before" },
                                self.item(pos).map_or("", |id| self.name(id)),
                                shifted.len()
                            ),
                            (_, []) => {
                                // Where it lands, which a widget clamps inside the page.
                                let next = board.next.as_ref().expect("next");
                                let landing = positions(next, self.selected[0]).unwrap_or(to);
                                format!("Place {selection} at {}", self.location_in(next, landing))
                            }
                            (_, [other]) if !widget => {
                                format!("Swap {selection} with {}", self.name(*other))
                            }
                            (_, [_]) => format!("Move {selection} · moves 1 other"),
                            (_, others) => {
                                format!("Move {selection} · moves {} others", others.len())
                            }
                        };
                        return format!("{prefix}{action}");
                    }
                    Ok(_) => {}
                }
            }
            if self.status.is_empty() {
                return format!("{selection} selected · Choose a destination · Esc cancels");
            }
        }
        self.status.clone()
    }

    pub(super) fn target(
        &self,
        el: Stateful<Div>,
        pos: Position,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        el.on_mouse_move(
            cx.listener(move |this, event: &gpui::MouseMoveEvent, _, cx| {
                if event.pressed_button.is_some() && !cx.has_active_drag() {
                    return;
                }
                if !this.selected.is_empty() {
                    if this.hover != Some(pos) {
                        this.hover = Some(pos);
                        cx.notify();
                    }
                    cx.stop_propagation();
                }
            }),
        )
        .drag_over::<PlacementId>(|s, _, _, _| s.bg(rgba(0xffffff38)).border_color(rgb(WHITE)))
        .on_drop(cx.listener(move |this, _: &PlacementId, window, cx| {
            let anchor = this.anchor.take().filter(|a| a.0 == pos.list);
            let zone = this
                .zone
                .take()
                .filter(|e| e.0 == pos)
                .map(|(_, zone)| zone);
            match (anchor, zone) {
                (Some(cell), _) => this.place_at_cell(cell, window, cx),
                (None, Some(DropZone::Insert(after))) => this.insert(pos, after, window, cx),
                _ => match this.folder_drop(pos, zone, window.modifiers().alt) {
                    Some(ids) => this.new_folder(ids, window, cx),
                    _ => {
                        let to = this.drop_at(pos, zone);
                        if let Some(DropZone::Add { app, .. }) = zone {
                            this.selected = vec![app];
                        }
                        this.place(to, window, cx);
                    }
                },
            }
        }))
    }

    pub(super) fn folder(&self, id: PlacementId, side: f32) -> Div {
        let pitch = side * 0.29;
        let mut folder = div()
            .relative()
            .size(px(side))
            .flex_none()
            .rounded(px(side * 0.23))
            .bg(rgba(0xffffff59))
            .child(folder::count_badge(self.folder_apps(id).len(), side));
        for (i, &item) in self.draft.layout()[&List::Folder(id, 0)]
            .iter()
            .take(9)
            .enumerate()
        {
            folder = folder.child(
                picture(self.name(item), self.icons.get(&item), pitch * 0.86)
                    .absolute()
                    .left(px(side * 0.085 + (i % 3) as f32 * pitch))
                    .top(px(side * 0.085 + (i / 3) as f32 * pitch)),
            );
        }
        folder
    }

    // The owning app's name, or the last part of its identifier when that app is unknown.
    fn widget_name(&self, id: PlacementId) -> String {
        match layout::container(&self.draft, id) {
            Some(bundle) if layout::owner(&self.draft, id).is_none() => {
                let last = bundle.rsplit('.').next().unwrap_or(bundle);
                let mut chars = last.chars();
                chars
                    .next()
                    .map(|first| first.to_uppercase().chain(chars).collect())
                    .unwrap_or_default()
            }
            _ => self.name(id).to_owned(),
        }
    }

    // A card for the app that owns the widget. The phone sends no widget pictures, so the card
    // shows no content. A stack draws two cards behind it and a count.
    fn widget(&self, id: PlacementId, wide: bool, side: f32) -> Div {
        let owner = layout::owner(&self.draft, id);
        let icon = owner.and_then(|app| self.icons.get(&app));
        let tint = owner.and_then(|app| self.tints.get(&app).copied().flatten());
        let name = self.widget_name(id);
        let count = self
            .draft
            .snapshot()
            .record(id)
            .and_then(|r| r.as_dictionary()?.get("elements")?.as_array().map(Vec::len))
            .unwrap_or(0);
        // Dark enough for white text, in the icon's hue.
        let fill = tint.map(|c| gpui::Hsla {
            l: c.l.min(0.32),
            s: c.s.min(0.7),
            ..c
        });
        let radius = px(side * 0.3);
        let small = (side * 0.17).max(7.);
        let card = |el: Div| match fill {
            Some(fill) => el.bg(fill),
            None => el.bg(rgba(0xffffffe6)),
        };
        // Room on the right for a stack's count.
        let text = div()
            .flex()
            .flex_col()
            .min_w_0()
            .when(count > 1, |el| el.pr(px(22.)))
            .child(
                div()
                    .truncate()
                    .font_weight(FontWeight::SEMIBOLD)
                    .child(name.clone()),
            )
            .child(
                div()
                    .truncate()
                    .opacity(0.75)
                    .child(size_name(self.draft.snapshot().size(id))),
            );
        let layer = |depth: f32| {
            let offset = px(side * 0.05 * depth);
            card(div())
                .absolute()
                .left(offset)
                .right(offset)
                .top(-offset)
                .bottom(offset)
                .rounded(radius)
                .opacity(0.55 - 0.2 * depth)
        };
        div()
            .relative()
            .size_full()
            .when(count > 1, |el| el.child(layer(2.)).child(layer(1.)))
            .child(
                card(div())
                    .relative()
                    .size_full()
                    .flex()
                    .map(|el| {
                        if wide {
                            el.flex_row().items_center().gap(px(side * 0.12))
                        } else {
                            el.flex_col().justify_between()
                        }
                    })
                    .overflow_hidden()
                    .p(px(side * 0.14))
                    .rounded(radius)
                    .text_color(rgb(if fill.is_some() { WHITE } else { 0x1c2b36 }))
                    .text_size(px(small))
                    .line_height(px(small * 1.25))
                    .child(picture(&name, icon, side * if wide { 0.5 } else { 0.42 }))
                    .child(text)
                    .when(count > 1, |el| {
                        el.child(
                            row()
                                .absolute()
                                .top(px(side * 0.1))
                                .right(px(side * 0.1))
                                .px(px(6.))
                                .rounded_full()
                                .bg(rgba(FILL_HOVER))
                                .font_weight(FontWeight::BOLD)
                                .child(count.to_string()),
                        )
                    }),
            )
    }

    // A tile, sliding from its previous cell when the last edit moved it within its list.
    pub(super) fn tile(
        &self,
        pos: Position,
        cell: &homefolio::Cell,
        board: &Board,
        frame: &Frame,
        cx: &mut Context<Self>,
    ) -> gpui::AnyElement {
        let tile = self.tile_body(pos, cell, board, frame, cx);
        let slide = self
            .item(pos)
            .and_then(|id| Some((id, *self.slides.get(&id)?)))
            .filter(|_| !frame.flow && self.slide.0.elapsed() < SLIDE);
        let Some((id, (columns, rows))) = slide else {
            return tile.into_any_element();
        };
        let x = frame.x + cell.column as f32 * frame.pitch;
        let y = frame.y + cell.row as f32 * frame.cell_h;
        let (dx, dy) = (columns as f32 * frame.pitch, rows as f32 * frame.cell_h);
        tile.with_animation(
            format!("slide-{}-{id:?}-{:?}", self.slide.1, frame.host),
            gpui::Animation::new(SLIDE).with_easing(gpui::ease_out_quint()),
            move |tile, t| tile.left(px(x + dx * (1. - t))).top(px(y + dy * (1. - t))),
        )
        .into_any_element()
    }

    pub(super) fn label(&self, pos: Position, cell: &homefolio::Cell) -> String {
        let id = self.item(pos);
        let name = id.map(|id| self.name(id)).unwrap_or("Append");
        if let Some(id) = id
            && self.draft.snapshot().widget(id)
        {
            let size = size_name(self.draft.snapshot().size(id));
            return format!(
                "{} widget, {size}, {}",
                self.widget_name(id),
                self.location(pos)
            );
        }
        let movable = id.is_some_and(|id| self.draft.snapshot().movable(id));
        let folder = id.is_some_and(|id| self.is_folder(id));
        let kind = if folder {
            ", folder"
        } else if id.is_some() && !movable {
            ", fixed"
        } else {
            ""
        };
        // Page locations already name the cell.
        match (pos.list, id) {
            (List::Page(_), None) => format!("Empty, {}", self.location(pos)),
            (List::Page(_), Some(_)) => format!("{name}{kind}, {}", self.location(pos)),
            (List::Folder(folder, page), _) => format!(
                "{name}, in {}, page {}, row {}, column {}",
                self.name(folder),
                page + 1,
                cell.row + 1,
                cell.column + 1
            ),
            _ => format!(
                "{name}{kind}, {}, row {}, column {}",
                self.location(pos),
                cell.row + 1,
                cell.column + 1
            ),
        }
    }

    fn tile_body(
        &self,
        pos: Position,
        cell: &homefolio::Cell,
        board: &Board,
        frame: &Frame,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let side = frame.pitch;
        let id = self.item(pos);
        let name = id.map(|id| self.name(id)).unwrap_or("Append");
        let movable = id.is_some_and(|id| self.draft.snapshot().movable(id));
        let folder = id.is_some_and(|id| self.is_folder(id));
        let location = self.label(pos, cell);
        let widget = id.is_some_and(|id| self.draft.snapshot().widget(id));
        // Side panels pack one cell per item. A widget there keeps its shape, at most the
        // panel's width.
        let (width, height) = match id {
            Some(id) if widget && frame.flow => {
                let (w, h) = self.draft.snapshot().size(id);
                let scale = (homefolio::SIDE_COLUMNS as f32 / w as f32).min(1.);
                (w as f32 * scale, h as f32 * scale)
            }
            _ => (cell.width as f32, cell.height as f32),
        };
        let host = frame.host;
        let element_id = match (pos.list, host) {
            (List::Dock, Some(host)) => format!("Dock@{}-{}", page_number(host), pos.index),
            (List::Folder(_, page), _) => format!("Folder({page})-{}", pos.index),
            (list, _) => format!("{list:?}-{}", pos.index),
        };
        let label_size = (side * 0.17).clamp(9., 12.);
        let mut tile = row()
            .id(element_id.clone())
            .debug_selector(|| element_id.clone())
            .accessibility_id(element_id)
            .role(Role::Button)
            .aria_label(location)
            .aria_description(
                "Space toggles selection. Return selects, places, swaps or opens a folder. Command arrows nudge.",
            )
            // Only the active page's dock takes keyboard focus. The copies stay clickable.
            .when(host.is_none() && !board.inert, |tile| {
                tile.track_focus(&self.focus[&pos.list][pos.index])
            })
            .map(|tile| {
                if frame.flow {
                    tile.relative().flex_none()
                } else {
                    tile.absolute()
                        .left(px(frame.x + cell.column as f32 * side))
                        .top(px(frame.y + cell.row as f32 * frame.cell_h))
                }
            })
            .w(px(width * side))
            .h(px(height * frame.cell_h))
            .flex_col()
            .justify_center()
            .gap(px(side * 0.05))
            .rounded(px(side * 0.22))
            .border_2()
            .border_color(rgba(0))
            .text_color(rgb(WHITE))
            .text_size(px(label_size))
            .line_height(px(label_size * 1.25))
            // An empty cell stays invisible until something is waiting to be placed.
            .when(id.is_some() || !self.selected.is_empty(), |tile| {
                tile.hover(|s| s.bg(rgba(0xffffff24)))
            })
            // The focus ring would read as a second target while the pointer drags.
            .when(!cx.has_active_drag(), |tile| {
                tile.focus(|s| s.border_color(rgb(WHITE)))
            })
            .cursor_pointer()
            .on_click(cx.listener(move |this, event: &ClickEvent, window, cx| {
                if let Some(host) = host {
                    this.active = host;
                }
                this.activate(
                    pos,
                    event.modifiers().platform,
                    event.modifiers().shift,
                    window,
                    cx,
                );
            }));
        if board.target == Some(pos) && !self.selected.is_empty() {
            tile = tile.bg(rgba(0xffffff33));
        }
        // The search match stepped to.
        if self.query.is_some() && board.found.get(self.result) == Some(&pos) {
            tile = tile.bg(rgba(0x0a7aff8c)).border_color(rgb(ACCENT));
        }
        let mut tile = self.target(tile, pos, cx);
        // A dragged widget lands with its top-left cell where the card's top-left cell is,
        // wherever it was grabbed. The tile under the pointer measures the cells.
        let snapshot = self.draft.snapshot();
        if matches!(self.selected.as_slice(), [one] if snapshot.widget(*one))
            && matches!(pos.list, List::Page(_))
            && !frame.flow
        {
            let (cell, cell_h) = (*cell, frame.cell_h);
            tile = tile.on_drag_move(cx.listener(
                move |this, event: &DragMoveEvent<PlacementId>, _, cx| {
                    let (at, bounds) = (event.event.position, event.bounds);
                    if !bounds.contains(&at) {
                        return;
                    }
                    let corner = at - this.grab - bounds.origin;
                    let cells = |offset: gpui::Pixels, size: f32, from: usize, count: usize| {
                        let step = (f32::from(offset) / size + 0.5).floor() as isize;
                        from.saturating_add_signed(step).min(count - 1)
                    };
                    let (columns, rows) = this.draft.snapshot().grid(pos.list);
                    let anchor = Some((
                        pos.list,
                        cells(corner.y, cell_h, cell.row, rows),
                        cells(corner.x, side, cell.column, columns),
                    ));
                    if this.anchor != anchor || this.hover != Some(pos) {
                        this.anchor = anchor;
                        this.hover = Some(pos);
                        cx.notify();
                    }
                },
            ));
        }
        let icon_size = side * ICON;
        let Some(id) = id else {
            // The free slot only shows while something is waiting to be placed: a faint plus,
            // boxed when it is the target.
            let plus = img(self.glyph("plus", WHITE)).size(px(icon_size * 0.4));
            return tile.when(!self.selected.is_empty(), |tile| {
                if board.target == Some(pos) {
                    tile.child(
                        row()
                            .size(px(icon_size))
                            .rounded(px(icon_size * 0.23))
                            .justify_center()
                            .bg(rgba(0xffffff1f))
                            .border_1()
                            .border_dashed()
                            .border_color(rgba(0xffffffb3))
                            .child(plus),
                    )
                } else {
                    tile.child(plus.opacity(0.25))
                }
            });
        };
        let split = board.target == Some(pos) && board.split_cue();
        let mut tile = if widget {
            tile.p(px((side - icon_size) / 2.))
                .child(self.widget(id, width > height, side))
        } else {
            let icon = if folder {
                self.folder(id, icon_size)
            } else {
                picture(name, self.icons.get(&id), icon_size)
            };
            tile.child(icon.when(split, |icon| icon.opacity(0.22)))
                .when(frame.labels && side >= 40., |tile| {
                    tile.child(
                        div()
                            .when(split, |label| label.opacity(0.))
                            .max_w_full()
                            .px(px(2.))
                            .truncate()
                            .child(name.to_owned()),
                    )
                })
        };
        if folder {
            let found = board
                .found
                .iter()
                .any(|at| matches!(at.list, List::Folder(f, _) if f == id));
            let size = (width * side, height * frame.cell_h);
            tile = self.folder_tile(tile, pos, host, size, found, board, cx);
        }
        let marker = |el: Div| el.absolute().top_0().right_0().size(px(18.)).rounded_full();
        if let Some(order) = self.selected.iter().position(|&item| item == id) {
            tile = tile
                .bg(rgba(0xffffff3d))
                .border_color(rgb(WHITE))
                .aria_selected(true)
                .when(board.moving, |tile| tile.opacity(0.35))
                .when(self.selected.len() > 1, |tile| tile.child(badge(order + 1)));
        } else if board.shifted.contains(&id) && !split {
            tile = tile.child(
                marker(row())
                    .justify_center()
                    .bg(rgb(WHITE))
                    .child(img(self.glyph("shift", LIGHT.ink)).size(px(12.))),
            );
        }
        // The side quarters insert. Two folders can swap but cannot nest.
        let snapshot = self.draft.snapshot();
        let inserts = matches!(self.selected.as_slice(), [one] if *one != id && !snapshot.widget(*one))
            && movable
            && !widget
            && !frame.flow
            && matches!(pos.list, List::Page(_) | List::Dock | List::Folder(..));
        if inserts {
            let lower = board.split_target(pos.list).and_then(|source| {
                match (self.is_folder(source), folder) {
                    (false, false) => Some(DropZone::NewFolder),
                    (false, true) => Some(DropZone::Add {
                        app: source,
                        folder: id,
                    }),
                    (true, false) => Some(DropZone::Add {
                        app: id,
                        folder: source,
                    }),
                    (true, true) => None,
                }
            });
            tile = tile.on_drag_move(cx.listener(
                move |this, event: &DragMoveEvent<PlacementId>, _, cx| {
                    let (at, bounds) = (event.event.position, event.bounds);
                    if !bounds.contains(&at) {
                        return;
                    }
                    let x = (at.x - bounds.origin.x) / bounds.size.width;
                    let zone = if !(0.25..=0.75).contains(&x) {
                        Some(DropZone::Insert(x > 0.75))
                    } else {
                        lower.map(|action| {
                            if at.y < bounds.center().y {
                                DropZone::Swap
                            } else {
                                action
                            }
                        })
                    }
                    .map(|zone| (pos, zone));
                    if this.zone != zone || this.hover != Some(pos) {
                        this.zone = zone;
                        this.hover = Some(pos);
                        cx.notify();
                    }
                },
            ));
        }
        let zone = board.zone.filter(|_| board.target == Some(pos));
        if let Some(DropZone::Insert(after)) = zone {
            tile = tile.child(
                div()
                    .absolute()
                    .top_0()
                    .bottom_0()
                    .w(px(5.))
                    .rounded_full()
                    .bg(rgb(ACCENT))
                    .border_1()
                    .border_color(rgb(WHITE))
                    .map(|bar| {
                        if after {
                            bar.right(px(-4.))
                        } else {
                            bar.left(px(-4.))
                        }
                    })
                    .debug_selector(|| "insert-bar".into()),
            );
        } else if split {
            let swap = zone == Some(DropZone::Swap);
            let diameter = (side * 0.46).min(34.);
            for (top, glyph) in [(true, "shift"), (false, "new-folder")] {
                let active = top == swap;
                let cue = row()
                    .size(px(diameter))
                    .justify_center()
                    .rounded_full()
                    .bg(rgba(0x0000009e))
                    .opacity(if active { 1. } else { 0.38 })
                    .when(active, |el| {
                        el.border_1()
                            .border_color(rgba(0xffffffba))
                            .debug_selector(move || {
                                if top {
                                    "drop-swap".into()
                                } else {
                                    "drop-add".into()
                                }
                            })
                    })
                    .child(img(self.glyph(glyph, WHITE)).size(px(diameter * 0.66)));
                tile = tile.child(
                    row()
                        .absolute()
                        .left_0()
                        .right_0()
                        .h(gpui::relative(0.5))
                        .map(|el| if top { el.top_0() } else { el.bottom_0() })
                        .justify_center()
                        .child(cue),
                );
            }
        }
        tile = tile.on_mouse_down(
            MouseButton::Right,
            cx.listener(move |this, event: &MouseDownEvent, _, cx| {
                this.popup = Some((event.position, Popup::Item(pos)));
                cx.notify();
            }),
        );
        if !movable {
            return tile.child(
                marker(row())
                    .justify_center()
                    .bg(rgba(0x000000a6))
                    .child(img(self.glyph("lock", WHITE)).size(px(11.))),
            );
        }
        let editor = cx.entity();
        let (size, side) = ((width * side, height * frame.cell_h), side);
        tile.cursor_move().on_drag(id, move |id, grab, window, cx| {
            let drag = editor.update(cx, |this, cx| {
                this.grab = grab;
                this.query = None;
                this.hover = None;
                this.held = None;
                this.peek = None;
                this.anchor = None;
                this.zone = None;
                this.status.clear();
                if !this.selected.contains(id) {
                    this.selected = vec![*id];
                }
                window.focus(&this.focus[&pos.list][pos.index], cx);
                cx.notify();
                Drag {
                    editor: cx.entity(),
                    id: *id,
                    size,
                    side,
                    count: this.selected.len(),
                }
            });
            cx.new(|_| drag)
        })
    }

    // One iPhone screen: wallpaper, the page and the dock.
    fn screen(&self, list: List, p: f32, board: &Board, cx: &mut Context<Self>) -> Div {
        let snapshot = self.draft.snapshot();
        let (columns, rows) = snapshot.grid(List::Page(0));
        let dock = snapshot.grid(List::Dock).0;
        let (width, height) = screen_size(p, columns, rows, dock);
        let bar = (dock as f32 * p + 0.3 * p, 1.3 * p);
        let bar_top = height - 0.2 * p - bar.1;
        let mut screen = div()
            .relative()
            .flex_none()
            .w(px(width))
            .h(px(height))
            .rounded(px(p * 0.62))
            .overflow_hidden()
            .bg(rgb(0x203f54))
            .shadow_lg()
            .child(
                img(self.wallpaper.clone())
                    .absolute()
                    .size_full()
                    .rounded(px(p * 0.62))
                    .object_fit(ObjectFit::Cover),
            )
            // A scrim keeps white labels readable on any wallpaper.
            .child(
                div()
                    .absolute()
                    .size_full()
                    .rounded(px(p * 0.62))
                    .bg(rgba(0x00000030)),
            );
        let frame = Frame {
            x: (width - columns as f32 * p) / 2.,
            y: 0.5 * p,
            pitch: p,
            cell_h: ROW * p,
            labels: true,
            host: None,
            flow: false,
        };
        for (index, cell) in self.draft.slots(list).iter().enumerate() {
            screen = screen.child(self.tile(Position { list, index }, cell, board, &frame, cx));
        }
        screen = screen.children(self.outlines(list, board, &frame));
        let bar_left = (width - bar.0) / 2.;
        screen = screen.child(
            div()
                .absolute()
                .left(px(bar_left))
                .top(px(bar_top))
                .w(px(bar.0))
                .h(px(bar.1))
                .rounded(px(p * 0.45))
                .bg(rgba(0xffffff38)),
        );
        let frame = Frame {
            x: bar_left + 0.15 * p,
            y: bar_top,
            pitch: p,
            cell_h: bar.1,
            labels: false,
            host: (list != self.active).then_some(list),
            flow: false,
        };
        let list = List::Dock;
        for (index, cell) in self.draft.slots(list).iter().enumerate() {
            screen = screen.child(self.tile(Position { list, index }, cell, board, &frame, cx));
        }
        screen.children(self.outlines(list, board, &frame))
    }

    // Where the selection would land in one list, with a thinner outline where each item it
    // moves would go. A refused widget shows its footprint dashed with a lock.
    pub(super) fn outlines(&self, list: List, board: &Board, frame: &Frame) -> Vec<Div> {
        let snapshot = self.draft.snapshot();
        let at = |cell: &homefolio::Cell| {
            div()
                .absolute()
                .left(px(frame.x + cell.column as f32 * frame.pitch))
                .top(px(frame.y + cell.row as f32 * frame.cell_h))
                .w(px(cell.width as f32 * frame.pitch))
                .h(px(cell.height as f32 * frame.cell_h))
                .rounded(px(frame.pitch * 0.22))
                .border_color(rgb(WHITE))
        };
        if frame.host.is_some() {
            return Vec::new();
        }
        if let Some(next) = &board.next {
            let Some(ids) = next.get(&list) else {
                return Vec::new();
            };
            return ids
                .iter()
                .zip(self.draft.cells(list, ids))
                .filter_map(|(&id, cell)| {
                    let selector = move || format!("outline-{id:?}");
                    if board.movers(&self.selected).contains(&id) {
                        Some(at(&cell).border_2().bg(rgba(0xffffff1f)))
                    } else if board.shifted.contains(&id) {
                        Some(at(&cell).border_1())
                    } else {
                        None
                    }
                    .map(|el| el.debug_selector(selector))
                })
                .collect();
        }
        let refused = board.to.filter(|to| to.list == list).and_then(|to| {
            let &[id] = self.selected.as_slice() else {
                return None;
            };
            let (row, column) = match board.anchor {
                Some(anchor) => anchor,
                None => {
                    let target = self.draft.slots(list).get(to.index).copied()?;
                    (target.row, target.column)
                }
            };
            let (columns, rows) = snapshot.grid(list);
            let (width, height) = snapshot.size(id);
            snapshot.widget(id).then(|| homefolio::Cell {
                row: row.min(rows.saturating_sub(height)),
                column: column.min(columns.saturating_sub(width)),
                width,
                height,
            })
        });
        refused
            .map(|cell| {
                at(&cell)
                    .border_2()
                    .border_dashed()
                    .bg(rgba(0x0000004d))
                    .flex()
                    .items_center()
                    .justify_center()
                    .child(
                        row()
                            .size(px(frame.pitch * 0.42))
                            .rounded_full()
                            .justify_center()
                            .bg(rgba(0x000000a6))
                            .child(img(self.glyph("lock", WHITE)).size(px(frame.pitch * 0.24))),
                    )
                    .debug_selector(|| "outline-refused".into())
            })
            .into_iter()
            .collect()
    }
}

// Where `id` sits in `layout`.
fn positions(layout: &Layout, id: PlacementId) -> Option<Position> {
    layout.iter().find_map(|(&list, ids)| {
        let index = ids.iter().position(|&other| other == id)?;
        Some(Position { list, index })
    })
}

fn size_name((width, height): (usize, usize)) -> String {
    match (width, height) {
        (2, 2) => "Small".into(),
        (4, 2) => "Medium".into(),
        (4, 4) => "Large".into(),
        _ => format!("{width} × {height}"),
    }
}

fn changed_lists(changes: &[Change]) -> BTreeSet<List> {
    changes
        .iter()
        .flat_map(|c| [c.from.list, c.to.list])
        .collect()
}

// "3 changes on Dock, Page 8 and Travel". More than three lists end in a count.
pub(super) fn headline(changes: usize, lists: &[String]) -> String {
    let count = match changes {
        0 => return "No changes yet".into(),
        1 => "1 change".to_owned(),
        n => format!("{n} changes"),
    };
    match lists {
        [] => count,
        [a] => format!("{count} on {a}"),
        [a, b] => format!("{count} on {a} and {b}"),
        [a, b, c] => format!("{count} on {a}, {b} and {c}"),
        [a, b, rest @ ..] => format!("{count} on {a}, {b} and {} more", rest.len()),
    }
}

// A single click, or Space on the focused button. Return alone never applies, and a double
// click counts once.
pub(super) fn deliberate(event: &ClickEvent) -> bool {
    event.click_count() <= 1
        && !matches!(event, ClickEvent::Keyboard(key) if key.button == gpui::KeyboardButton::Enter)
}

// Show full layout, or Show layout. `Editor::full_layout` is closed again each time a sheet
// opens.
pub(super) fn disclosure(what: &str, open: bool, cx: &Context<Editor>) -> Div {
    let (mark, verb) = if open {
        ("▾", "Hide")
    } else {
        ("▸", "Show")
    };
    row().flex_none().child(
        control("show-layout", format!("{verb} {what}"))
            .child(format!("{mark}  {verb} {what}"))
            .on_click(cx.listener(|this, _, _, cx| {
                this.full_layout = !this.full_layout;
                cx.notify();
            })),
    )
}

impl Editor {
    pub(super) fn glyph(&self, name: &'static str, color: u32) -> Arc<Image> {
        self.glyphs[&(name, color)].clone()
    }

    // A borderless toolbar button: an icon, plus its label when there is room.
    fn tool(
        &self,
        id: &'static str,
        glyph: &'static str,
        label: impl Into<String>,
        show_label: bool,
        t: &Theme,
    ) -> Stateful<Div> {
        let label = label.into();
        control(id, label.clone())
            .min_w(px(28.))
            .px(px(5.))
            .gap(px(5.))
            .hover(|s| s.bg(rgba(FILL_HOVER)))
            .child(img(self.glyph(glyph, t.ink)).size(px(16.)).flex_none())
            .when(show_label, |tool| tool.child(label))
    }

    pub(super) fn load_wallpaper(&mut self, cx: &App) {
        // The picture chosen on the Mac wins, shown sharp. Else the phone's preview, without
        // what SpringBoard drew on it.
        let dir = self.data_dir();
        let read = |name| art::photo(std::fs::read(dir.join(name)).ok()?);
        let phone = |kind| art::backdrop(&*read(phone_wallpaper(kind))?, kind, cx.svg_renderer());
        self.wallpaper = read("wallpaper")
            .or_else(|| phone(Backdrop::Lock))
            .or_else(|| phone(Backdrop::Home))
            .unwrap_or_else(|| art::svg(include_str!("coast.svg")));
    }

    // Keep the phone's latest preview for later reads. It shows unless a Mac picture was chosen.
    pub(super) fn save_phone_wallpaper(&mut self, kind: Backdrop, bytes: Vec<u8>, cx: &App) {
        let dir = self.data_dir();
        for old in [Backdrop::Lock, Backdrop::Home] {
            let _ = std::fs::remove_file(dir.join(phone_wallpaper(old)));
        }
        let _ = std::fs::DirBuilder::new()
            .recursive(true)
            .mode(0o700)
            .create(&dir)
            .and_then(|()| std::fs::write(dir.join(phone_wallpaper(kind)), bytes));
        self.load_wallpaper(cx);
    }

    // The picture stays on this Mac, in the selected phone's private folder. It is never sent to the phone.
    // shortcut: reads on the main thread, move to the background executor if large photos stall the window.
    pub(super) fn set_wallpaper(&mut self, path: &Path, cx: &mut Context<Self>) {
        let photo = std::fs::metadata(path)
            .ok()
            .filter(|file| file.len() <= 40 << 20)
            .and_then(|_| std::fs::read(path).ok())
            .and_then(|bytes| art::photo(bytes.clone()).map(|image| (bytes, image)));
        self.status = if let Some((bytes, image)) = photo {
            self.wallpaper = image;
            let dir = self.data_dir();
            let saved = std::fs::DirBuilder::new()
                .recursive(true)
                .mode(0o700)
                .create(&dir)
                .and_then(|()| std::fs::write(dir.join("wallpaper"), bytes));
            if saved.is_ok() {
                "Wallpaper updated on this Mac"
            } else {
                "Wallpaper shown for now · It could not be saved"
            }
        } else {
            "Choose a PNG, JPEG, WebP or GIF image under 40 MB"
        }
        .into();
        cx.notify();
    }

    pub(super) fn choose_wallpaper(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let paths = cx.prompt_for_paths(PathPromptOptions {
            files: true,
            directories: false,
            multiple: false,
            prompt: Some("Use as Wallpaper".into()),
        });
        cx.spawn_in(window, async move |this, cx| {
            if let Ok(Ok(Some(paths))) = paths.await
                && let Some(path) = paths.first()
            {
                let _ = this.update(cx, |editor, cx| editor.set_wallpaper(path, cx));
            }
        })
        .detach();
    }

    pub(super) fn set_zoom(&mut self, zoom: f32, cx: &mut Context<Self>) {
        self.zoom = zoom.clamp(ZOOM_MIN, 1.);
        self.scroll.scroll_to_item(page_number(self.active));
        cx.notify();
    }

    fn zoom_at(&mut self, x: gpui::Pixels, cx: &mut Context<Self>) {
        let part = (f32::from(x) - self.slider - KNOB / 2.) / (TRACK - KNOB);
        self.set_zoom(ZOOM_MIN + part.clamp(0., 1.) * (1. - ZOOM_MIN), cx);
    }

    // The toolbar's primary action: review the changes, or send them once a phone is ready.
    pub(super) fn primary_label(&self, edits: usize) -> String {
        if self.review {
            return "Back to layout".into();
        }
        let label = if self.can_apply() {
            "Apply to iPhone"
        } else {
            "Review"
        };
        match edits {
            0 => label.into(),
            n => format!("{label} · {n}"),
        }
    }

    fn toolbar(&self, changes: &[Change], t: &Theme, width: f32, cx: &mut Context<Self>) -> Div {
        let wide = width >= 820.;
        let subtitle = if self.connection.notice().is_empty() {
            format!(
                "{} pages · Approximate grid",
                pages(&self.draft, List::Page(0)).len()
            )
        } else {
            self.connection.notice().to_owned()
        };
        let bar = row()
            .w_full()
            .h(px(TOOLBAR))
            .flex_none()
            .pl(px(INSET))
            .pr(px(12.))
            .gap(px(4.))
            .bg(rgb(t.bar))
            .border_b_1()
            .border_color(rgba(LINE))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .flex()
                    .flex_col()
                    .child(
                        div()
                            .font_weight(FontWeight::SEMIBOLD)
                            .truncate()
                            .child(self.connection.label().to_owned()),
                    )
                    .child(
                        div()
                            .text_size(px(11.))
                            .text_color(rgb(t.muted))
                            .truncate()
                            .child(subtitle),
                    ),
            );
        if let Some(query) = &self.query {
            let at = self.result as isize;
            let empty = query.is_empty();
            let found = matches(&self.draft, query).len();
            let count = if empty {
                String::new()
            } else if found == 0 {
                "No matches".into()
            } else {
                format!("{} of {found}", self.result + 1)
            };
            let caret = div().flex_none().w(px(1.5)).h(px(15.)).bg(rgb(ACCENT));
            let text = div()
                .truncate()
                .when(empty, |text| text.text_color(rgb(t.muted)))
                .child(if empty {
                    "Find by name".to_owned()
                } else {
                    query.clone()
                });
            let step = |id, glyph, label, by: isize| {
                self.tool(id, glyph, label, false, t).on_click(cx.listener(
                    move |this, _, w, cx| {
                        this.find(this.query.clone().unwrap_or_default(), at + by, w, cx);
                    },
                ))
            };
            // ponytail: key-driven field with the caret fixed at the end and no input method editor. Implement EntityInputHandler if composed text is needed.
            return bar
                .child(
                    row()
                        .id("search")
                        .role(Role::SearchInput)
                        .aria_label("Find by name")
                        .aria_value(query.clone())
                        .w(px(260.))
                        .min_w_0()
                        .h(px(28.))
                        .rounded(px(7.))
                        .pl(px(8.))
                        .pr(px(4.))
                        .gap(px(6.))
                        .bg(rgba(FILL))
                        .border_1()
                        .border_color(rgb(ACCENT))
                        .child(img(self.glyph("find", t.ink)).size(px(14.)).flex_none())
                        .child(row().flex_1().min_w_0().gap(px(1.)).map(|field| {
                            if empty {
                                field.child(caret).child(text)
                            } else {
                                field.child(text).child(caret)
                            }
                        }))
                        .child(
                            div()
                                .id("match-count")
                                .flex_none()
                                .text_size(px(11.))
                                .text_color(rgb(t.muted))
                                .child(count),
                        )
                        .when(!empty, |field| {
                            field.child(
                                self.tool("clear-find", "clear", "Clear", false, t)
                                    .h(px(20.))
                                    .min_w(px(20.))
                                    .px(px(2.))
                                    .on_click(cx.listener(|this, _, w, cx| {
                                        this.find(String::new(), 0, w, cx);
                                    })),
                            )
                        }),
                )
                .child(step("prev-match", "up", "Previous match", -1))
                .child(step("next-match", "down", "Next match", 1))
                .child(accent(button("close-find", "Done")).on_click(cx.listener(
                    |this, _, w, cx| {
                        let query = this.query.take().unwrap_or_default();
                        if let Some(&pos) = matches(&this.draft, &query).get(this.result) {
                            this.go(pos, w, cx);
                        } else {
                            this.jump(this.active, w, cx);
                        }
                    },
                )));
        }
        let edits = changes.len() + self.draft.folder_edits().len();
        bar.child(
            self.tool("library", "library", "App Library", false, t)
                .aria_keyshortcuts("Meta+L")
                .when(self.show_library, |b| b.bg(rgba(FILL)))
                .on_click(cx.listener(|this, _, _, cx| {
                    this.show_library = !this.show_library;
                    cx.notify();
                })),
        )
        // MCP lives in the View menu. While a draft is shared, the toolbar says so.
        .when(self.share.is_some(), |bar| {
            bar.child(
                self.tool("sharing", "mcp", self.sharing_label(), true, t)
                    .aria_keyshortcuts("Meta+K")
                    .bg(rgba(FILL))
                    .on_click(cx.listener(|this, _, w, cx| this.open_sharing(w, cx))),
            )
        })
        .child(
            self.tool("undo", "undo", "Undo", false, t)
                .aria_keyshortcuts("Meta+Z")
                .on_click(cx.listener(|this, _, w, cx| this.history(false, w, cx))),
        )
        .child(
            self.tool("redo", "redo", "Redo", false, t)
                .aria_keyshortcuts("Meta+Shift+Z")
                .on_click(cx.listener(|this, _, w, cx| this.history(true, w, cx))),
        )
        .child(
            self.tool("find", "find", "Find", false, t)
                .aria_keyshortcuts("Meta+F")
                .on_click(cx.listener(|this, _, w, cx| this.find(String::new(), 0, w, cx))),
        )
        .child(
            self.tool("organize", "organize", "Organize", wide, t)
                .aria_keyshortcuts("Meta+O")
                .on_click(cx.listener(|this, _, w, cx| this.open_panel(false, w, cx))),
        )
        .child(
            self.tool("new-folder", "new-folder", "New Folder", wide, t)
                .aria_keyshortcuts("Alt+Meta+N")
                .on_click(cx.listener(|this, _, w, cx| {
                    this.new_folder(this.folder_candidates(None), w, cx);
                })),
        )
        .child(
            button("review", self.primary_label(edits))
                .track_focus(&self.review_focus)
                .aria_keyshortcuts("Meta+I")
                .when(self.can_apply() && edits > 0 && !self.review, accent)
                .on_click(cx.listener(|this, _, w, cx| this.review(w, cx))),
        )
        // Once a phone is ready, reading it again stays in the File menu and on ⌘R.
        .when(!self.connection.ready() || self.connection.busy(), |bar| {
            bar.child(
                button("read", self.connection.button())
                    .aria_keyshortcuts("Meta+R")
                    .when(!self.connection.busy(), |b| {
                        accent(b)
                            .on_click(cx.listener(|this, _, w, cx| this.read_usb(false, w, cx)))
                    }),
            )
        })
        .child(
            self.tool("shelf", "shelf", "Shelf", false, t)
                .aria_keyshortcuts("Meta+Shift+L")
                .when(self.shelf_open(), |b| b.bg(rgba(FILL)))
                .on_click(cx.listener(|this, _, _, cx| {
                    this.show_shelf = !this.shelf_open();
                    if !this.show_shelf && !this.draft.shelf().is_empty() {
                        this.status = "The shelf stays open while it holds icons".into();
                    }
                    cx.notify();
                })),
        )
    }

    // Move the item, or the selection it belongs to, to the end of a side list.
    fn send(&mut self, id: PlacementId, list: List, window: &mut Window, cx: &mut Context<Self>) {
        if !self.selected.contains(&id) {
            self.selected = vec![id];
        }
        let index = self.draft.layout()[&list].len();
        self.place(Position { list, index }, window, cx);
    }

    pub(super) fn popup_entries(&self, target: Popup) -> Vec<(&'static str, String, Run)> {
        let mut entries: Vec<(&'static str, String, Run)> = Vec::new();
        match target {
            Popup::Wallpaper => {
                entries.push((
                    "popup-choose-wallpaper",
                    "Choose picture…".into(),
                    Box::new(|this, w, cx| this.choose_wallpaper(w, cx)),
                ));
                let saved = |kind| self.data_dir().join(phone_wallpaper(kind)).is_file();
                let shown = if saved(Backdrop::Lock) {
                    Some(("Use iPhone wallpaper", "Showing the iPhone wallpaper"))
                } else if saved(Backdrop::Home) {
                    Some((
                        "Use iPhone colours",
                        "Showing the iPhone wallpaper's colours",
                    ))
                } else {
                    None
                };
                if let Some((label, status)) = shown {
                    entries.push((
                        "popup-phone-wallpaper",
                        label.into(),
                        Box::new(move |this, _, cx| {
                            let _ = std::fs::remove_file(this.data_dir().join("wallpaper"));
                            this.load_wallpaper(cx);
                            this.status = status.into();
                            cx.notify();
                        }),
                    ));
                }
            }
            Popup::Page(n) => {
                let last = pages(&self.draft, List::Page(0)).len().saturating_sub(1);
                entries.push((
                    "popup-add-before",
                    "Add page before".into(),
                    Box::new(move |this, w, cx| this.add_page(n, w, cx)),
                ));
                entries.push((
                    "popup-add-after",
                    "Add page after".into(),
                    Box::new(move |this, w, cx| this.add_page(n + 1, w, cx)),
                ));
                entries.push((
                    "popup-close-gaps",
                    "Close gaps on this page".into(),
                    Box::new(move |this, w, cx| this.close_gaps(n, w, cx)),
                ));
                // The same rules as `Draft::delete_page`, said in plain words.
                let snapshot = self.draft.snapshot();
                let protected = self.draft.layout()[&List::Page(n)]
                    .iter()
                    .any(|&id| !id.is_gap() && !snapshot.movable(id));
                let (id, label): (_, String) = if last == 0 {
                    ("popup-delete-last", format!("Delete page · {ONLY_PAGE}"))
                } else if protected {
                    (
                        "popup-delete-protected",
                        format!("Delete page · {PROTECTED_PAGE}"),
                    )
                } else {
                    ("popup-delete", "Delete page".into())
                };
                entries.push((
                    id,
                    label,
                    Box::new(move |this, w, cx| this.delete_page(n, w, cx)),
                ));
                if n > 0 {
                    entries.push((
                        "popup-left",
                        "Move Page Left".into(),
                        Box::new(move |this, w, cx| this.move_page(n, n - 1, w, cx)),
                    ));
                }
                if n < last {
                    entries.push((
                        "popup-right",
                        "Move Page Right".into(),
                        Box::new(move |this, w, cx| this.move_page(n, n + 1, w, cx)),
                    ));
                }
            }
            Popup::Item(pos) => {
                let Some(id) = self.item(pos) else {
                    return entries;
                };
                let snapshot = self.draft.snapshot();
                let folder = self.is_folder(id);
                if !snapshot.movable(id) {
                    entries.push((
                        "popup-fixed",
                        format!("{} has a fixed position", self.name(id)),
                        Box::new(|_, _, _| {}),
                    ));
                    return entries;
                }
                let label = if self.selected.contains(&id) {
                    "Deselect"
                } else {
                    "Select"
                };
                entries.push((
                    "popup-select",
                    label.into(),
                    Box::new(move |this, _, cx| this.select(id, cx)),
                ));
                if folder {
                    entries.extend(self.folder_entries(id));
                } else if let Some(entry) = self.new_folder_entry(id) {
                    entries.push(entry);
                }
                if pos.list != List::Shelf {
                    entries.push((
                        "popup-shelf",
                        "Move to Shelf".into(),
                        Box::new(move |this, w, cx| this.send(id, List::Shelf, w, cx)),
                    ));
                }
                if !folder && !snapshot.widget(id) && pos.list != List::Library {
                    entries.push((
                        "popup-remove",
                        "Remove from Home Screen".into(),
                        Box::new(move |this, w, cx| this.send(id, List::Library, w, cx)),
                    ));
                }
            }
        }
        entries
    }

    fn shelf_open(&self) -> bool {
        self.show_shelf || !self.draft.shelf().is_empty()
    }

    // The App Library or the shelf: a dark tray of tiles beside the pages.
    fn panel(&self, list: List, board: &Board, cx: &mut Context<Self>) -> Div {
        let count = self.draft.layout()[&list].len();
        let (title, hint, scroll) = if list == List::Library {
            (
                "App Library",
                "Every installed app is on a page.",
                &self.library_scroll,
            )
        } else {
            (
                "Shelf",
                "Park icons here while you rearrange.",
                &self.shelf_scroll,
            )
        };
        let frame = Frame {
            x: 0.,
            y: 0.,
            pitch: PANEL,
            cell_h: PANEL * ROW + 2.,
            labels: true,
            host: None,
            flow: true,
        };
        let tiles = div()
            .id(format!("panel-{list:?}"))
            .flex()
            .flex_wrap()
            .content_start()
            .flex_1()
            .min_h_0()
            .rounded(px(8.))
            .overflow_y_scroll()
            .track_scroll(scroll)
            .children(
                self.draft
                    .slots(list)
                    .iter()
                    .enumerate()
                    .map(|(index, cell)| {
                        self.tile(Position { list, index }, cell, board, &frame, cx)
                    }),
            );
        let end = Position { list, index: count };
        div()
            .flex_none()
            .w(px(panel_width()))
            .h_full()
            .p(px(10.))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .size_full()
                    .p(px(7.))
                    .gap(px(4.))
                    .rounded(px(14.))
                    .bg(rgb(0x2c2c2e))
                    .text_color(rgb(WHITE))
                    .text_size(px(12.))
                    .child(
                        row()
                            .px(px(5.))
                            .gap(px(6.))
                            .child(div().font_weight(FontWeight::SEMIBOLD).child(title))
                            .child(div().text_color(rgba(0xffffffa6)).child(count.to_string())),
                    )
                    .when(count == 0, |el| {
                        el.child(
                            div()
                                .px(px(5.))
                                .text_size(px(11.))
                                .text_color(rgba(0xffffffa6))
                                .child(hint),
                        )
                    })
                    .child(self.target(tiles, end, cx)),
            )
    }

    // shortcut: scrolls only while the pointer moves near an edge, add a timer if holding still should keep going.
    fn edge_scroll(
        &mut self,
        at: gpui::Point<gpui::Pixels>,
        bounds: gpui::Bounds<gpui::Pixels>,
        cx: &mut Context<Self>,
    ) {
        if !bounds.contains(&at) {
            return;
        }
        let step = if at.x < bounds.left() + px(56.) {
            px(18.)
        } else if at.x > bounds.right() - px(56.) {
            px(-18.)
        } else {
            return;
        };
        let mut offset = self.scroll.offset();
        offset.x = (offset.x + step)
            .max(-self.scroll.max_offset().x)
            .min(px(0.));
        self.scroll.set_offset(offset);
        cx.notify();
    }

    // Page dots in the middle, the wallpaper on the left and zoom on the right.
    fn footer(&self, t: &Theme, cx: &mut Context<Self>) -> Div {
        let part = (self.zoom - ZOOM_MIN) / (1. - ZOOM_MIN);
        row()
            .w_full()
            .h(px(FOOTER))
            .flex_none()
            .px(px(16.))
            .child(
                row().w(px(190.)).gap(px(4.)).child(
                    self.tool("wallpaper", "photo", "Wallpaper", true, t)
                        .on_click(cx.listener(|this, event: &ClickEvent, window, cx| {
                            // A menu of one entry would only add a click.
                            if let [(_, _, run)] = &this.popup_entries(Popup::Wallpaper)[..] {
                                run(this, window, cx);
                            } else {
                                this.popup = Some((event.position(), Popup::Wallpaper));
                            }
                            cx.notify();
                        })),
                ),
            )
            .child(row().flex_1().min_w_0().justify_center().children(
                pages(&self.draft, self.active).into_iter().map(|list| {
                    let n = page_number(list);
                    let pos = Position {
                        list,
                        index: self.draft.layout()[&list].len(),
                    };
                    self.target(
                        control(format!("page-{n}"), self.title(list))
                            .h(px(18.))
                            .w(px(18.))
                            .rounded_full()
                            .hover(|s| s.bg(rgba(FILL_HOVER)))
                            .child(
                                div()
                                    .size(px(7.))
                                    .rounded_full()
                                    .bg(if self.active == list {
                                        rgb(t.ink)
                                    } else {
                                        rgba(0x7f7f7f99)
                                    }),
                            )
                            .on_click(cx.listener(move |this, _, w, cx| this.jump(list, w, cx))),
                        pos,
                        cx,
                    )
                }),
            ))
            .child(
                row()
                    .w(px(190.))
                    .justify_end()
                    .gap(px(6.))
                    .child(
                        self.tool("zoom-out", "minus", "Zoom out", false, t)
                            .aria_keyshortcuts("Meta+-")
                            .on_click(
                                cx.listener(|this, _, _, cx| this.set_zoom(this.zoom - 0.1, cx)),
                            ),
                    )
                    .child(
                        div()
                            .id("zoom")
                            .role(Role::Slider)
                            .aria_label("Zoom")
                            .aria_value(format!("{:.0}%", self.zoom * 100.))
                            .relative()
                            .flex_none()
                            .w(px(TRACK))
                            .h(px(18.))
                            .on_mouse_down(
                                MouseButton::Left,
                                cx.listener(|this, event: &MouseDownEvent, _, cx| {
                                    this.zooming = true;
                                    this.zoom_at(event.position.x, cx);
                                }),
                            )
                            .child(
                                div()
                                    .absolute()
                                    .left_0()
                                    .top(px(8.))
                                    .w_full()
                                    .h(px(2.))
                                    .rounded_full()
                                    .bg(rgba(0x7f7f7f80)),
                            )
                            .child(
                                div()
                                    .absolute()
                                    .left(px(part * (TRACK - KNOB)))
                                    .top(px(3.))
                                    .size(px(KNOB))
                                    .rounded_full()
                                    .bg(rgb(WHITE))
                                    .border_1()
                                    .border_color(rgba(0x00000040))
                                    .shadow_sm(),
                            ),
                    )
                    .child(
                        self.tool("zoom-in", "plus", "Zoom in", false, t)
                            .aria_keyshortcuts("Meta+=")
                            .on_click(
                                cx.listener(|this, _, _, cx| this.set_zoom(this.zoom + 0.1, cx)),
                            ),
                    ),
            )
    }

    pub(super) fn scroll_review(&mut self, down: bool, cx: &mut Context<Self>) {
        let mut offset = self.review_scroll.offset();
        let step = if down { px(-92.) } else { px(92.) };
        offset.y = (offset.y + step)
            .max(-self.review_scroll.max_offset().y)
            .min(px(0.));
        self.review_scroll.set_offset(offset);
        cx.notify();
    }

    // Apply is offered in a development build, for a ready phone, an empty shelf and at least
    // one change.
    pub(super) fn apply_offered(&self) -> bool {
        self.can_apply()
            && self.draft.shelf().is_empty()
            && !(self.draft.preview().is_empty() && self.draft.folder_edits().is_empty())
    }

    // The sheet's one sentence: what Apply does, or why it is not offered. Nothing changed
    // needs none.
    pub(super) fn apply_note(&self) -> Option<String> {
        let folders = !self.draft.folder_edits().is_empty();
        if self.draft.preview().is_empty() && !folders {
            return None;
        }
        let note = if self.apply_offered() {
            let backup =
                "A backup is saved on this Mac first. iOS may close gaps or remove empty pages.";
            if folders {
                return Some(format!(
                    "{backup} Folder changes are untested on a real iPhone, so check them afterwards."
                ));
            }
            backup
        } else if !self.connection.live() {
            "This is a sample. Read an iPhone to apply changes to it."
        } else if !self.connection.ready() {
            "Read the iPhone again to apply."
        } else if !cfg!(debug_assertions) {
            "This version can't change the iPhone yet."
        } else if !self.draft.shelf().is_empty() {
            "Move everything off the shelf to apply."
        } else {
            // A read or a comparison is running.
            return None;
        };
        Some(note.into())
    }

    // The Apply sheet's body: a headline, the folder edits and every changed position in one
    // scrolling list, then the full layout on request, one note and the buttons. An MCP
    // proposal shows the list alone. Drawing it marks the changes as reviewed. `before` and
    // `after` are the layouts the changes' positions index.
    pub(super) fn details(
        &mut self,
        changes: &[Change],
        before: &Layout,
        after: &Layout,
        cx: &mut Context<Self>,
    ) -> Div {
        self.review = true;
        let sheet = !self.sharing;
        let folders = self.folder_lines();
        let edited = !changes.is_empty() || !folders.is_empty();
        // A folder counts once, whichever of its pages changed.
        let mut lists = Vec::new();
        for list in changed_lists(changes) {
            let name = match list {
                List::Folder(id, _) => self.name(id).to_owned(),
                _ => self.title(list),
            };
            if !lists.contains(&name) {
                lists.push(name);
            }
        }
        let list = div()
            .id("changes")
            .debug_selector(|| "changes".into())
            .flex()
            .flex_col()
            .gap(px(6.))
            .flex_initial()
            .min_h_0()
            // Beside the full layout, up to three changes stay in view: 38 points each and
            // the gaps between them.
            .when(sheet, |list| {
                list.min_h(px((changes.len().min(3) * 44).saturating_sub(6) as f32))
            })
            .overflow_y_scroll()
            .track_scroll(&self.review_scroll)
            .children(changes.iter().enumerate().map(|(i, c)| {
                let pos = c.to;
                let title = self.name(c.id).to_owned();
                let route = if pos.list == List::Library {
                    format!(
                        "Remove from Home Screen · {}",
                        self.location_in(before, c.from)
                    )
                } else {
                    format!(
                        "{} → {}",
                        self.location_in(before, c.from),
                        self.location_in(after, pos)
                    )
                };
                let item = row()
                    .id(("change", i))
                    .debug_selector(move || format!("change-{i}"))
                    .aria_label(format!("{title}, {route}"))
                    .flex_none()
                    .border_1()
                    .border_color(rgba(LINE))
                    .rounded(px(8.))
                    .h(px(38.))
                    .gap_2()
                    .px_2()
                    .child(picture(&title, self.icons.get(&c.id), 26.))
                    .child(
                        div()
                            .w(px(154.))
                            .truncate()
                            .font_weight(FontWeight::SEMIBOLD)
                            .child(title),
                    )
                    .child(div().flex_1().min_w_0().truncate().child(route));
                if self.sharing {
                    item.role(Role::Label)
                } else {
                    item.role(Role::Button)
                        .focusable()
                        .tab_stop(true)
                        .cursor_pointer()
                        .focus(|s| s.border_color(rgb(ACCENT)))
                        .hover(|s| s.bg(rgba(FILL)))
                        .on_click(cx.listener(move |this, _, w, cx| this.go(pos, w, cx)))
                }
            }));
        let body = div()
            .flex()
            .flex_col()
            .flex_initial()
            .min_h_0()
            .w_full()
            .gap_2()
            .child(
                div()
                    .flex_none()
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_size(px(17.))
                    .child(headline(changes.len() + folders.len(), &lists)),
            )
            .children(folders.into_iter().enumerate().map(|(i, line)| {
                div()
                    .id(("folder-edit", i))
                    .debug_selector(move || format!("folder-edit-{i}"))
                    .flex_none()
                    .font_weight(FontWeight::SEMIBOLD)
                    .child(line)
            }))
            .child(list);
        if !sheet {
            return body;
        }
        let offered = self.apply_offered();
        let close = |id, label| {
            button(id, label).on_click(cx.listener(|this, _, w, cx| this.review(w, cx)))
        };
        let footer = row()
            .flex_none()
            .pt_1()
            .gap_2()
            .when(edited, |el| {
                el.child(button("reset", "Discard Changes").on_click(cx.listener(
                    |this, event: &ClickEvent, w, cx| {
                        if event.click_count() <= 1 {
                            this.reset(w, cx);
                        }
                    },
                )))
            })
            .child(div().flex_1());
        // Only a development build has a way to write.
        #[cfg(debug_assertions)]
        let footer = footer.when(offered, |el| {
            el.child(close("cancel-review", "Cancel")).child(
                accent(button("apply-iphone", "Apply  ⌘↩"))
                    .aria_label("Apply to iPhone")
                    .aria_keyshortcuts("Meta+Enter")
                    .on_click(cx.listener(|this, event: &ClickEvent, w, cx| {
                        if deliberate(event) {
                            this.apply_now(w, cx);
                        }
                    })),
            )
        });
        body.when(edited, |el| {
            let removals = changes
                .iter()
                .filter(|c| c.to.list == List::Library)
                .map(|c| self.name(c.id).to_owned())
                .collect();
            el.child(disclosure("full layout", self.full_layout, cx))
                .when(self.full_layout, |el| {
                    el.child(device::contents(&self.draft, removals).flex_initial())
                })
        })
        .when_some(self.apply_note(), |el, note| {
            el.child(
                div()
                    .id("apply-note")
                    .debug_selector(|| "apply-note".into())
                    .flex_none()
                    .opacity(0.7)
                    .child(note),
            )
        })
        .child(footer.when(!offered, |el| el.child(close("close-review", "Done"))))
    }

    // The one question a read asks: the iPhone holds another layout, and loading it would lose
    // changes or undo history.
    fn read_dialog(&self, cx: &mut Context<Self>) -> Div {
        div()
            .w_full()
            .flex()
            .flex_col()
            .p_5()
            .gap_4()
            .child(self.read_loss())
            .child(
                row()
                    .justify_end()
                    .gap_2()
                    .child(
                        button("keep-draft", "Keep Draft")
                            .on_click(cx.listener(|this, _, w, cx| this.keep_draft(w, cx))),
                    )
                    .child(
                        // ⌘Return's button holds the focus, so the editor still gets the keys.
                        accent(button("load-iphone-layout", "Load iPhone Layout  ⌘↩"))
                            .track_focus(&self.review_focus)
                            .aria_label("Load iPhone Layout")
                            .aria_keyshortcuts("Meta+Enter")
                            // The dialog can open under your hands with the focus here. The
                            // key handler swallows keys then; this keeps a key press from
                            // loading even if that changes. A mouse click or ⌘Return loads.
                            .on_click(cx.listener(|this, event: &ClickEvent, w, cx| {
                                if deliberate(event) && !matches!(event, ClickEvent::Keyboard(_)) {
                                    this.read_usb(true, w, cx);
                                }
                            })),
                    ),
            )
    }
}

impl Render for Editor {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let width = f32::from(window.viewport_size().width);
        let height = f32::from(window.viewport_size().height);
        let t = theme(window);
        let focus = self.focused(window);
        if let Some(pos) = focus
            && matches!(pos.list, List::Page(_))
        {
            self.active = pos.list;
        }
        let renderer = cx.svg_renderer();
        let owners: Vec<_> = self
            .draft
            .layout()
            .values()
            .flatten()
            .filter_map(|&id| layout::owner(&self.draft, id))
            .filter(|app| self.icons.contains_key(app) && !self.tints.contains_key(app))
            .collect();
        for app in owners {
            let tint = self.icons[&app]
                .to_image_data(renderer.clone())
                .ok()
                .and_then(|image| organizer_panel::mean_color(image.as_bytes(0)?));
            self.tints.insert(app, tint);
        }
        let snapshot = self.draft.snapshot();
        let (cols, rows) = snapshot.grid(List::Page(0));
        let dock = snapshot.grid(List::Dock).0;
        // Zoom 1 fits one screen and its caption between the toolbar and the footer.
        let fit = (height - TOOLBAR - FOOTER - 78.) / screen_factor(rows);
        let pitch = (fit.min(88.) * self.zoom).max(8.);
        let (screen, screen_h) = screen_size(pitch, cols, rows, dock);
        let gap = (pitch * 0.6).max(14.);
        self.span = screen + gap;
        let shelf_open = self.shelf_open();
        let panels = [self.show_library, shelf_open]
            .iter()
            .filter(|open| **open)
            .count();
        let room = width - panels as f32 * panel_width();
        self.columns = (((room - 80. + gap) / self.span) as usize).max(1);
        self.slider = width - 16. - 28. - 6. - TRACK;
        let lists = pages(&self.draft, self.active);
        let mut board = Board {
            target: self.hover.or(focus),
            shifted: Vec::new(),
            to: None,
            next: None,
            anchor: None,
            source: match self.selected.as_slice() {
                [id] if cx.has_active_drag()
                    && !snapshot.widget(*id)
                    && matches!(locate(&self.draft, *id).list, List::Page(_) | List::Dock) =>
                {
                    Some(*id)
                }
                _ => None,
            },
            zone: None,
            moving: false,
            inert: false,
            option: window.modifiers().alt,
            found: self
                .query
                .as_ref()
                .map_or_else(Vec::new, |query| matches(&self.draft, query)),
        };
        let status = self.feedback(&mut board, cx.has_active_drag());
        let changes = self.draft.preview();
        let changed = changed_lists(&changes);
        let mut app = div()
            .id("homefolio")
            .role(Role::Application)
            .aria_label("Homefolio")
            .size_full()
            .flex()
            .flex_col()
            .items_center()
            .bg(rgb(t.bg))
            .text_color(rgb(t.ink))
            .text_size(px(13.))
            .capture_key_down(cx.listener(Self::key))
            // Option over a drop target changes what the drop does.
            .on_modifiers_changed(cx.listener(|_, _, _, cx| cx.notify()));
        app = Self::commands(app, cx);
        // Panels and the review open as a sheet over the pages.
        let modal = self.modal();
        let dialog = self.confirm_read;
        // The Apply sheet, with Apply offered.
        let apply = !modal && self.review && self.apply_offered();
        let backups = matches!(self.device_panel, Some(device::Panel::Copies { .. }));
        // A device job's screens are dialogs too: a title, what to know and their own buttons.
        let job = self.device_panel.is_some() && !backups;
        let compact = dialog || job;
        // Done closes a panel. A dialog and the Apply sheet end with their own buttons.
        let done = modal && !compact;
        let sheet = if dialog {
            // The focused tile is not drawn under a sheet. Keep Esc and Return reaching the editor.
            if !self.review_focus.is_focused(window) {
                window.focus(&self.review_focus, cx);
            }
            Some(("The iPhone's layout has changed", self.read_dialog(cx)))
        } else if let Some(panel) = &self.device_panel {
            Some((panel.title(), panel.render(self.full_layout, cx)))
        } else if let Some(trial) = &self.rehearsal {
            Some(("Apply and Restore · Simulation", trial.panel(cx)))
        } else if self.sharing {
            Some(("MCP server", self.sharing_panel(cx)))
        } else if self.profiles.is_some() {
            Some(("Profiles", self.profile_panel(cx)))
        } else if self.organizer.is_some() {
            Some(("Organize", self.organizer_panel(cx)))
        } else if self.review {
            Some((
                if apply { "Apply to iPhone?" } else { "Changes" },
                div()
                    .flex()
                    .flex_col()
                    .flex_initial()
                    .min_h_0()
                    .w_full()
                    .p_5()
                    .child({
                        let (before, after) = (
                            self.draft.snapshot().original().clone(),
                            self.draft.layout().clone(),
                        );
                        self.details(&changes, &before, &after, cx)
                    }),
            ))
        } else {
            None
        };
        board.inert = sheet.is_some();
        app = app
            .on_mouse_move(cx.listener(|this, event: &gpui::MouseMoveEvent, _, cx| {
                if this.zooming {
                    if event.pressed_button == Some(MouseButton::Left) {
                        this.zoom_at(event.position.x, cx);
                    } else {
                        this.zooming = false;
                    }
                }
                if this.hover.take().is_some() {
                    cx.notify();
                }
            }))
            .on_mouse_up(
                MouseButton::Left,
                cx.listener(|this, _, w, cx| {
                    this.zooming = false;
                    if cx.has_active_drag() {
                        this.clear(w, cx);
                    }
                }),
            )
            // Released outside the window.
            .on_mouse_up_out(
                MouseButton::Left,
                cx.listener(|this, event: &gpui::MouseUpEvent, w, cx| {
                    this.zooming = false;
                    let window = gpui::Bounds::new(gpui::Point::default(), w.viewport_size());
                    if cx.has_active_drag() && !window.contains(&event.position) {
                        this.clear(w, cx);
                    }
                }),
            )
            .child(self.toolbar(&changes, t, width, cx));
        if let Some((done, total)) = self.loading(cx) {
            // One indicator while a new layout's icons arrive, instead of pages filling in.
            // The focused tile is not drawn. Keep keys such as Esc reaching the editor.
            if !self.review_focus.contains_focused(window, cx) {
                window.focus(&self.review_focus, cx);
            }
            app = app.child(
                div()
                    .id("loading")
                    .debug_selector(|| "loading".into())
                    .role(Role::Status)
                    .aria_label(format!("Reading iPhone, {done} of {total} icons"))
                    .flex_1()
                    .w_full()
                    .min_h_0()
                    .flex()
                    .flex_col()
                    .items_center()
                    .justify_center()
                    .gap(px(8.))
                    .child(
                        div()
                            .size(px(12.))
                            .rounded_full()
                            .bg(rgb(ACCENT))
                            .with_animation(
                                "reading",
                                gpui::Animation::new(std::time::Duration::from_millis(900))
                                    .repeat()
                                    .with_easing(gpui::pulsating_between(0.25, 1.)),
                                |dot, t| dot.opacity(t),
                            ),
                    )
                    .child(
                        div()
                            .text_size(px(15.))
                            .font_weight(FontWeight::SEMIBOLD)
                            .child("Reading iPhone…"),
                    )
                    .child(
                        div()
                            .text_color(rgb(t.muted))
                            .child(format!("{done} of {total} icons")),
                    )
                    .child(
                        div()
                            .text_size(px(11.))
                            .text_color(rgb(t.muted))
                            .child("Esc shows the pages now"),
                    ),
            );
        } else {
            let (mut drawers, drawer_room) = self.drawers(pitch, gap, screen_h, &board, window, cx);
            let fits = (lists.len() + 1) as f32 * self.span - gap + 80. + drawer_room <= room;
            let editor = cx.entity();
            let total = lists.len();
            // A caption dropped outside the strip leaves `page_drop` set. Draw it only mid-drag.
            let page_drop = self.page_drop.filter(|_| cx.has_active_drag());
            let strip = row()
                .id("strip")
                .flex_1()
                .min_w_0()
                .h_full()
                .gap(px(gap))
                .px(px(40.))
                .when(fits, |strip| strip.justify_center())
                .overflow_x_scroll()
                .track_scroll(&self.scroll)
                // Keep the point under the fingers in place: pages scale with zoom past the
                // strip's 40 pt padding, so scale that distance and scroll by the difference.
                // ponytail: horizontal only, and off by the gap's 14 pt floor at small zoom.
                .on_pinch(cx.listener(|this, event: &gpui::PinchEvent, _, cx| {
                    let before = this.zoom;
                    this.zoom = (before * (1. + event.delta)).clamp(ZOOM_MIN, 1.);
                    let mut offset = this.scroll.offset();
                    let local = f32::from(event.position.x - this.scroll.bounds().left());
                    let content = local - f32::from(offset.x) - 40.;
                    offset.x = px((local - 40. - content * this.zoom / before).min(0.));
                    this.scroll.set_offset(offset);
                    cx.notify();
                }))
                .on_drag_move(
                    cx.listener(|this, event: &DragMoveEvent<PlacementId>, _, cx| {
                        this.edge_scroll(event.event.position, event.bounds, cx);
                    }),
                )
                .on_drag_move(cx.listener(|this, event: &DragMoveEvent<PageDrag>, _, cx| {
                    this.edge_scroll(event.event.position, event.bounds, cx);
                }))
                // The drop lands where the insertion bar is, between pages.
                .on_drop(cx.listener(|this, drag: &PageDrag, w, cx| {
                    if let Some(at) = this.page_drop.take() {
                        let to = if at > drag.0 { at - 1 } else { at };
                        this.move_page(drag.0, to, w, cx);
                    }
                    cx.notify();
                }))
                .on_drop(cx.listener(|this, files: &ExternalPaths, _, cx| {
                    if let Some(path) = files.paths().first() {
                        this.set_wallpaper(path, cx);
                    }
                }))
                .children(lists.iter().map(|&list| {
                    let editor = editor.clone();
                    let title = self.title(list);
                    let count = self.draft.layout()[&list]
                        .iter()
                        .filter(|id| !id.is_gap())
                        .count();
                    let n = page_number(list);
                    // An open folder's drawer follows its page, in the same strip item so
                    // scrolling to the page shows the drawer too.
                    let mut beside = Vec::new();
                    while let Some(i) = drawers.iter().position(|d| d.0 == n) {
                        beside.push(drawers.remove(i).1);
                    }
                    let column = div()
                        .id(("column", n))
                        .flex_none()
                        .flex()
                        .flex_col()
                        .items_center()
                        .gap(px(10.))
                        // A dragged caption over this page lands before it, or after it right
                        // of its middle. A 3-point bar in the gap shows where.
                        .map(|column| {
                            column
                                .relative()
                                .on_drag_move(cx.listener(
                                    move |this, event: &DragMoveEvent<PageDrag>, _, cx| {
                                        let (at, bounds) = (event.event.position, event.bounds);
                                        if !bounds.contains(&at) {
                                            return;
                                        }
                                        let after = at.x > bounds.center().x;
                                        let index = Some(n + usize::from(after));
                                        if this.page_drop != index {
                                            this.page_drop = index;
                                            cx.notify();
                                        }
                                    },
                                ))
                                .children([n, n + 1].into_iter().filter_map(|index| {
                                    let shown =
                                        page_drop == Some(index) && (index == n || index == total);
                                    shown.then(|| {
                                        let side = -gap / 2. - 1.5;
                                        div()
                                            .id(("page-drop", index))
                                            .debug_selector(|| "page-drop".into())
                                            .absolute()
                                            .top_0()
                                            .bottom_0()
                                            .w(px(3.))
                                            .rounded_full()
                                            .bg(rgb(ACCENT))
                                            .map(|bar| {
                                                if index == n {
                                                    bar.left(px(side))
                                                } else {
                                                    bar.right(px(side))
                                                }
                                            })
                                    })
                                }))
                        })
                        .child(self.screen(list, pitch, &board, cx))
                        .child(
                            row()
                                .id(("caption", n))
                                .debug_selector(move || format!("caption-{n}"))
                                .map(|caption| {
                                    caption
                                        .on_mouse_down(
                                            MouseButton::Right,
                                            cx.listener(
                                                move |this, event: &MouseDownEvent, _, cx| {
                                                    this.popup =
                                                        Some((event.position, Popup::Page(n)));
                                                    cx.notify();
                                                },
                                            ),
                                        )
                                        .cursor_move()
                                        // A drawer closes first, so pages hold still.
                                        .on_drag(PageDrag(n), move |_, _, _, cx| {
                                            editor.update(cx, |this, cx| {
                                                if this.open.take().is_some() {
                                                    this.naming = None;
                                                    cx.notify();
                                                }
                                            });
                                            cx.new(|_| Chip(format!("Page {}", n + 1)))
                                        })
                                })
                                .max_w(px(screen))
                                .gap(px(8.))
                                .text_size(px(12.))
                                .child(
                                    div()
                                        .id(format!("title-{list:?}"))
                                        .flex_none()
                                        .role(Role::Heading)
                                        .aria_label(title.clone())
                                        .font_weight(FontWeight::SEMIBOLD)
                                        .child(title),
                                )
                                .child(
                                    div()
                                        .min_w_0()
                                        .truncate()
                                        .text_color(rgb(t.muted))
                                        .child(format!("{count} items")),
                                )
                                .when(
                                    changed.contains(&list) || changed.contains(&List::Dock),
                                    |el| {
                                        el.child(
                                            div()
                                                .min_w_0()
                                                .truncate()
                                                .text_color(rgb(t.warn))
                                                .font_weight(FontWeight::SEMIBOLD)
                                                .child(if changed.contains(&list) {
                                                    "Edited"
                                                } else {
                                                    "Dock edited"
                                                }),
                                        )
                                    },
                                )
                                // Always visible, so deleting a page is findable without a
                                // right-click.
                                .map(|el| {
                                    el.child(
                                        control(format!("page-menu-{n}"), "Page actions")
                                            .w(px(24.))
                                            .h(px(18.))
                                            .text_color(rgb(t.muted))
                                            .font_weight(FontWeight::BOLD)
                                            .hover(|s| s.bg(rgba(FILL_HOVER)))
                                            .child("…")
                                            .on_click(cx.listener(
                                                move |this, event: &ClickEvent, _, cx| {
                                                    this.popup =
                                                        Some((event.position(), Popup::Page(n)));
                                                    cx.notify();
                                                },
                                            )),
                                    )
                                }),
                        );
                    row()
                        .flex_none()
                        .items_start()
                        .child(column)
                        .children(beside)
                }))
                .child(
                    div()
                        .flex_none()
                        .flex()
                        .flex_col()
                        .items_center()
                        .gap(px(10.))
                        .child(
                            control("add-page", "Add page")
                                .w(px(screen))
                                .h(px(screen_h))
                                .justify_center()
                                .rounded(px(pitch * 0.4))
                                .border_2()
                                .border_dashed()
                                .border_color(rgba(LINE))
                                .text_color(rgb(t.muted))
                                .text_size(px(pitch * 0.5))
                                .hover(|s| s.bg(rgba(FILL_HOVER)))
                                .child("+")
                                .on_click(cx.listener(move |this, _, w, cx| {
                                    this.add_page(total, w, cx);
                                })),
                        )
                        .child(
                            div()
                                .text_size(px(12.))
                                .text_color(rgb(t.muted))
                                .child("Add page"),
                        ),
                );
            app = app.child(
                div()
                    .flex()
                    .flex_1()
                    .w_full()
                    .min_h_0()
                    .when(self.show_library, |el| {
                        el.child(self.panel(List::Library, &board, cx))
                    })
                    .child(strip)
                    .when(shelf_open, |el| {
                        el.child(self.panel(List::Shelf, &board, cx))
                    }),
            );
        }
        app = app.child(
            div()
                .relative()
                .w_full()
                .flex_none()
                // The message floats over the bottom of the canvas so the layout never jumps.
                .when(!status.is_empty(), |el| {
                    el.child(
                        row()
                            .absolute()
                            .left_0()
                            .bottom(px(FOOTER + 6.))
                            .w_full()
                            .px(px(40.))
                            .justify_center()
                            .child(
                                div()
                                    .id("status")
                                    .role(Role::Status)
                                    .aria_label(status.clone())
                                    .when(!board.split_cue(), |el| {
                                        el.debug_selector(|| "status-text".into())
                                            .max_w_full()
                                            .truncate()
                                            .px(px(12.))
                                            .py(px(5.))
                                            .rounded_full()
                                            .bg(rgb(0x3a3a3c))
                                            .shadow_md()
                                            .text_color(rgb(WHITE))
                                            .text_size(px(12.))
                                            .child(status)
                                    }),
                            ),
                    )
                })
                .child(self.footer(t, cx)),
        );
        let Some((title, panel)) = sheet else {
            if let Some((at, target)) = self.popup {
                let entries = self.popup_entries(target);
                let left = f32::from(at.x).min(width - 232.).max(8.);
                // A reason wraps to a second line.
                let lines = entries.len() + entries.iter().filter(|e| e.1.contains(" · ")).count();
                let top = f32::from(at.y)
                    .min(height - lines as f32 * 26. - 20.)
                    .max(8.);
                let mut card = div()
                    .id("popup")
                    .absolute()
                    .left(px(left))
                    .top(px(top))
                    .w(px(224.))
                    .flex()
                    .flex_col()
                    .p(px(5.))
                    .rounded(px(8.))
                    .bg(rgb(t.bar))
                    .border_1()
                    .border_color(rgba(LINE))
                    .shadow_lg()
                    .on_mouse_down_out(cx.listener(|this, _, _, cx| {
                        this.popup = None;
                        cx.notify();
                    }));
                for (id, label, run) in entries {
                    // Entries that only explain why nothing can be done look disabled.
                    let inert = matches!(
                        id,
                        "popup-fixed" | "popup-delete-protected" | "popup-delete-last"
                    );
                    card = card.child(
                        control(id, label.clone())
                            .flex_none()
                            .h(px(26.))
                            .px(px(8.))
                            .justify_start()
                            .rounded(px(5.))
                            // A reason wraps instead of being cut off.
                            .when(inert, |el| {
                                el.h_auto()
                                    .min_h(px(26.))
                                    .py(px(4.))
                                    .text_color(rgb(t.muted))
                                    .cursor_default()
                            })
                            .when(!inert, |el| {
                                el.hover(|s| s.bg(rgb(ACCENT)).text_color(rgb(WHITE)))
                            })
                            .child(
                                div()
                                    .min_w_0()
                                    .when(!inert, |el| el.truncate())
                                    .child(label),
                            )
                            .on_click(cx.listener(move |this, _, w, cx| {
                                this.popup = None;
                                run(this, w, cx);
                                cx.notify();
                            })),
                    );
                }
                // Above the folder preview, which is drawn late too.
                app = app.child(
                    deferred(
                        div()
                            .absolute()
                            .top_0()
                            .left_0()
                            .size_full()
                            .occlude()
                            .child(card),
                    )
                    .with_priority(3),
                );
            }
            return app;
        };
        let phone = if self.rehearsal.is_some() {
            "Offline sample".to_owned()
        } else if apply || backups {
            format!("{} · Experimental", self.connection.label())
        } else {
            self.connection.label().to_owned()
        };
        app.child(
            div()
                .absolute()
                // The toolbar stays live under the review. A panel covers it.
                .top(px(if modal { 0. } else { TOOLBAR }))
                .left_0()
                .right_0()
                .bottom_0()
                .occlude()
                .flex()
                .flex_col()
                .items_center()
                .px(px(20.))
                .pb(px(20.))
                .pt(px(if modal { TOOLBAR } else { 0. }))
                .bg(rgba(0x00000059))
                .child(
                    div()
                        .id("sheet")
                        .debug_selector(|| "sheet".into())
                        .flex()
                        .flex_col()
                        .items_center()
                        .w_full()
                        .max_w(px(if dialog {
                            460.
                        } else if job {
                            500.
                        } else {
                            880.
                        }))
                        .max_h_full()
                        // A dialog is as tall as what it says.
                        .when(modal && !compact, |card| card.h_full())
                        .rounded_b(px(12.))
                        .when(modal, |card| card.rounded_t(px(12.)))
                        // Without Done the card holds the focus, so Esc still reaches the
                        // editor when the find field has replaced the toolbar's button.
                        .when(modal && !dialog && !done, |card| {
                            card.track_focus(&self.review_focus)
                        })
                        .bg(rgb(t.bar))
                        .border_1()
                        .border_color(rgba(LINE))
                        .shadow_lg()
                        .child(
                            row()
                                .w_full()
                                .h(px(48.))
                                .flex_none()
                                .px(px(20.))
                                .gap_3()
                                .border_b_1()
                                .border_color(rgba(LINE))
                                .child(
                                    div()
                                        .text_size(px(15.))
                                        .font_weight(FontWeight::SEMIBOLD)
                                        .child(title),
                                )
                                // A dialog has its title only: its buttons are the way out.
                                .when(!compact, |header| {
                                    header
                                        .child(
                                            div()
                                                .flex_1()
                                                .min_w_0()
                                                .truncate()
                                                .text_color(rgb(t.muted))
                                                .child(phone),
                                        )
                                        .when(!self.sharing && self.share.is_some(), |el| {
                                            el.child(self.sharing_label())
                                        })
                                        .when(done, |header| {
                                            header.child(
                                                button("close-panel", "Done")
                                                    .track_focus(&self.review_focus)
                                                    .on_click(cx.listener(|this, _, w, cx| {
                                                        this.close_panel(w, cx)
                                                    })),
                                            )
                                        })
                                }),
                        )
                        .child(panel),
                ),
        )
    }
}
