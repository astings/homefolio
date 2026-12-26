use super::*;
use gpui::{
    ClickEvent, Div, DragMoveEvent, ExternalPaths, FontWeight, MouseButton, MouseDownEvent,
    ObjectFit, PathPromptOptions, Role, Stateful, WindowAppearance, div, img, rgb, rgba,
};
use homefolio::Change;
use std::{collections::BTreeSet, os::unix::fs::DirBuilderExt, path::Path};

// Design tokens. Neutral fills are translucent so they work on light and dark surfaces.
pub(super) const ACCENT: u32 = 0x0a7aff;
pub(super) const LINE: u32 = 0x7f7f7f40;
const DANGER: u32 = 0xd93025;
const FILL: u32 = 0x7f7f7f2e;
const FILL_HOVER: u32 = 0x7f7f7f4d;
const WHITE: u32 = 0xffffff;
const TOOLBAR: f32 = 52.;
const FOOTER: f32 = 36.;
// Space kept clear for the window's traffic lights.
const INSET: f32 = 84.;
const TRACK: f32 = 110.;
const KNOB: f32 = 12.;
pub(super) const ZOOM_MIN: f32 = 0.35;
// Row height and icon size relative to the cell width.
const ROW: f32 = 1.14;
const ICON: f32 = 0.76;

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

const GLYPHS: [(&str, &str); 14] = [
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
        "profiles",
        "M12 3 3 8l9 5 9-5-9-5zM3 12l9 5 9-5M3 16l9 5 9-5",
    ),
    (
        "organize",
        "M4 4h7v7H4zM13 4h7v7h-7zM4 13h7v7H4zM13 13h7v7h-7z",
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

struct Drag {
    name: String,
    image: Option<Arc<Image>>,
    count: usize,
}

impl Render for Drag {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        picture(&self.name, self.image.as_ref(), 52.)
            .shadow_lg()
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
struct Frame {
    x: f32,
    y: f32,
    pitch: f32,
    cell_h: f32,
    labels: bool,
    host: Option<List>,
    // Side panels lay tiles out in reading order so a scroll handle can find them.
    flow: bool,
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

const PANEL: f32 = 68.;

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

struct Board {
    target: Option<Position>,
    shifted: Vec<PlacementId>,
}

impl Editor {
    pub(super) fn selection_label(&self) -> String {
        match self.selected.as_slice() {
            [id] => self.name(*id).to_owned(),
            items => format!("{} items", items.len()),
        }
    }

    fn drop_at(&self, pos: Position) -> Position {
        if let Some(id) = self.item(pos)
            && self.is_folder(id)
            && !self.selected.iter().any(|&item| self.is_folder(item))
        {
            let list = List::Folder(id, 0);
            Position {
                list,
                index: self.draft.layout()[&list].len(),
            }
        } else {
            pos
        }
    }

    fn feedback(&self, board: &mut Board, dragging: bool) -> String {
        if self.confirm_reset {
            return "Discard every edit and clear undo history? Press Esc to keep editing.".into();
        }
        if let Some(query) = &self.query {
            if query.is_empty() {
                return "Type an app or folder name · ↑ ↓ cycle matches · Return to focus".into();
            }
            let found = matches(&self.draft, query);
            if let Some(&pos) = found.get(self.result) {
                return format!(
                    "{} of {}   {} · {}   ↑ ↓ cycle · Return to focus",
                    self.result + 1,
                    found.len(),
                    self.name(self.item(pos).unwrap()),
                    self.location(pos)
                );
            }
            return "No match · Try another name".into();
        }
        if !self.selected.is_empty() {
            let selection = self.selection_label();
            if let Some(pos) = board.target {
                let folder = self.item(pos).is_some_and(|id| self.is_folder(id));
                let target = if dragging { self.drop_at(pos) } else { pos };
                let to = destination(&self.draft, &self.selected, target);
                let action = if folder && !dragging {
                    "Return opens · Shift + Return inserts"
                } else {
                    "Insert"
                };
                match self.draft.preview_move(&self.selected, to) {
                    Err(error) if folder && !dragging => {
                        return format!("Return opens folder · {}", self.explain(error));
                    }
                    Err(error) => return self.explain(error),
                    Ok(changes) if !changes.is_empty() => {
                        board.shifted = changes
                            .into_iter()
                            .map(|c| c.id)
                            .filter(|id| !self.selected.contains(id))
                            .collect();
                        let count = board.shifted.len();
                        let shifts = match count {
                            0 => "No other changes".into(),
                            1 => format!("Shifts {}", self.name(board.shifted[0])),
                            _ => {
                                format!("Shifts {count} including {}", self.name(board.shifted[0]))
                            }
                        };
                        return format!("{action} {selection} at {} · {shifts}", self.location(to));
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

    fn target(&self, el: Stateful<Div>, pos: Position, cx: &mut Context<Self>) -> Stateful<Div> {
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
            this.place(this.drop_at(pos), window, cx);
        }))
    }

    fn folder(&self, id: PlacementId, side: f32) -> Div {
        let pitch = side * 0.29;
        let mut folder = div()
            .size(px(side))
            .flex_none()
            .rounded(px(side * 0.23))
            .bg(rgba(0xffffff59));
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

    fn widget(&self, id: PlacementId, wide: bool, side: f32) -> Div {
        let (heading, main, foot) = if self.connection.live() {
            ("Widget", self.name(id), "Fixed position")
        } else if wide {
            ("Next connections", "18 min", "Central to Harbour")
        } else {
            ("Departure", "8 min", "North Station")
        };
        let small = (side * 0.17).max(7.);
        let large = if self.connection.live() {
            small * 1.25
        } else {
            side * 0.4
        };
        div()
            .size_full()
            .flex()
            .flex_col()
            .justify_between()
            .overflow_hidden()
            .p(px(side * 0.17))
            .rounded(px(side * 0.3))
            .bg(rgba(0xffffffe6))
            .text_color(rgb(0x1c2b36))
            .font_weight(FontWeight::SEMIBOLD)
            .text_size(px(small))
            .line_height(px(small * 1.25))
            .child(div().truncate().child(heading))
            .child(
                div()
                    .truncate()
                    .text_size(px(large))
                    .line_height(px(large * 1.1))
                    .child(main.to_owned()),
            )
            .child(div().truncate().child(foot))
    }

    fn tile(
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
        let kind = if folder {
            ", folder"
        } else if id.is_some() && !movable {
            ", fixed"
        } else {
            ""
        };
        let location = format!(
            "{name}{kind}, {}, row {}, column {}",
            self.location(pos),
            cell.row + 1,
            cell.column + 1
        );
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
            .aria_description("Space toggles selection. Return selects, inserts or opens a folder.")
            // Only the active page's dock takes keyboard focus. The copies stay clickable.
            .when(host.is_none(), |tile| {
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
            .w(px(cell.width as f32 * side))
            .h(px(cell.height as f32 * frame.cell_h))
            .flex_col()
            .justify_center()
            .gap(px(side * 0.05))
            .rounded(px(side * 0.22))
            .border_2()
            .border_color(rgba(0))
            .text_color(rgb(WHITE))
            .text_size(px(label_size))
            .line_height(px(label_size * 1.25))
            .hover(|s| s.bg(rgba(0xffffff24)))
            .focus(|s| s.border_color(rgb(WHITE)))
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
            let after = self.draft.layout()[&pos.list][..pos.index]
                .iter()
                .any(|id| self.selected.contains(id));
            tile = tile.bg(rgba(0xffffff33)).child(
                div()
                    .absolute()
                    .top(px(side * 0.12))
                    .bottom(px(side * 0.12))
                    .map(|s| if after { s.right_0() } else { s.left_0() })
                    .w(px(3.))
                    .rounded_full()
                    .bg(rgb(WHITE)),
            );
        }
        let tile = self.target(tile, pos, cx);
        let icon_size = side * ICON;
        let Some(id) = id else {
            // The free slot only shows while something is waiting to be placed.
            return tile.when(!self.selected.is_empty(), |tile| {
                tile.child(
                    row()
                        .size(px(icon_size))
                        .rounded(px(icon_size * 0.23))
                        .justify_center()
                        .bg(rgba(0xffffff1f))
                        .border_1()
                        .border_color(rgba(0xffffff80))
                        .child(img(self.glyph("plus", WHITE)).size(px(icon_size * 0.4))),
                )
            });
        };
        let mut tile = if cell.width > 1 || cell.height > 1 {
            tile.p(px((side - icon_size) / 2.))
                .child(self.widget(id, cell.width > 2, side))
        } else {
            let icon = if folder {
                self.folder(id, icon_size)
            } else {
                picture(name, self.icons.get(&id), icon_size)
            };
            tile.child(icon).when(frame.labels && side >= 40., |tile| {
                tile.child(
                    div()
                        .max_w_full()
                        .px(px(2.))
                        .truncate()
                        .child(name.to_owned()),
                )
            })
        };
        let marker = |el: Div| el.absolute().top_0().right_0().size(px(18.)).rounded_full();
        if let Some(order) = self.selected.iter().position(|&item| item == id) {
            tile = tile
                .bg(rgba(0xffffff3d))
                .border_color(rgb(WHITE))
                .aria_selected(true)
                .when(self.selected.len() > 1, |tile| tile.child(badge(order + 1)));
        } else if board.shifted.contains(&id) {
            tile = tile.child(
                marker(row())
                    .justify_center()
                    .bg(rgb(WHITE))
                    .child(img(self.glyph("shift", LIGHT.ink)).size(px(12.))),
            );
        }
        if !movable {
            return tile.child(
                marker(row())
                    .justify_center()
                    .bg(rgba(0x000000a6))
                    .child(img(self.glyph("lock", WHITE)).size(px(11.))),
            );
        }
        let editor = cx.entity();
        tile.cursor_move().on_drag(id, move |id, _, window, cx| {
            let drag = editor.update(cx, |this, cx| {
                this.query = None;
                this.hover = None;
                this.confirm_reset = false;
                this.status.clear();
                if !this.selected.contains(id) {
                    this.selected = vec![*id];
                }
                window.focus(&this.focus[&pos.list][pos.index], cx);
                cx.notify();
                Drag {
                    name: this.name(*id).to_owned(),
                    image: this.icons.get(id).cloned(),
                    count: this.selected.len(),
                }
            });
            cx.new(|_| drag)
        })
    }

    // One iPhone screen: wallpaper, the page or an open folder, and the dock.
    fn screen(&self, list: List, p: f32, board: &Board, cx: &mut Context<Self>) -> Div {
        let snapshot = self.draft.snapshot();
        let (columns, rows) = snapshot.grid(List::Page(0));
        let dock = snapshot.grid(List::Dock).0;
        let (width, height) = screen_size(p, columns, rows, dock);
        let bar = (dock as f32 * p + 0.3 * p, 1.3 * p);
        let bar_top = height - 0.2 * p - bar.1;
        let folder = match list {
            List::Folder(id, _) => Some(id),
            _ => None,
        };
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
            .child(div().absolute().size_full().rounded(px(p * 0.62)).bg(rgba(
                if folder.is_some() {
                    0x00000080
                } else {
                    0x00000030
                },
            )));
        let frame = if let Some(id) = folder {
            let (columns, rows) = snapshot.grid(list);
            let panel = (
                columns as f32 * p + 0.5 * p,
                rows as f32 * ROW * p + 0.5 * p,
            );
            let (left, top) = ((width - panel.0) / 2., (bar_top - panel.1) / 2. + 0.3 * p);
            screen = screen
                .child(
                    row()
                        .absolute()
                        .left_0()
                        .top(px(top - 0.6 * p))
                        .w_full()
                        .justify_center()
                        .text_color(rgb(WHITE))
                        .text_size(px((p * 0.28).max(9.)))
                        .font_weight(FontWeight::SEMIBOLD)
                        .child(self.name(id).to_owned()),
                )
                .child(
                    div()
                        .absolute()
                        .left(px(left))
                        .top(px(top))
                        .w(px(panel.0))
                        .h(px(panel.1))
                        .rounded(px(p * 0.5))
                        .bg(rgba(0xffffff38)),
                );
            Frame {
                x: left + 0.25 * p,
                y: top + 0.25 * p,
                pitch: p,
                cell_h: ROW * p,
                labels: true,
                host: None,
                flow: false,
            }
        } else {
            Frame {
                x: (width - columns as f32 * p) / 2.,
                y: 0.5 * p,
                pitch: p,
                cell_h: ROW * p,
                labels: true,
                host: None,
                flow: false,
            }
        };
        for (index, cell) in self.draft.slots(list).iter().enumerate() {
            screen = screen.child(self.tile(Position { list, index }, cell, board, &frame, cx));
        }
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
        screen
    }
}

fn changed_lists(changes: &[Change]) -> BTreeSet<List> {
    changes
        .iter()
        .flat_map(|c| [c.from.list, c.to.list])
        .collect()
}

impl Editor {
    fn glyph(&self, name: &'static str, color: u32) -> Arc<Image> {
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

    pub(super) fn load_wallpaper(&mut self) {
        self.wallpaper = std::fs::read(self.data_dir().join("wallpaper"))
            .ok()
            .and_then(art::photo)
            .unwrap_or_else(|| art::svg(include_str!("coast.svg")));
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

    fn choose_wallpaper(&mut self, window: &mut Window, cx: &mut Context<Self>) {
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

    fn toolbar(&self, changes: &[Change], t: &Theme, width: f32, cx: &mut Context<Self>) -> Div {
        let wide = width >= 960.;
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
            return bar
                .child(
                    row()
                        .id("search")
                        .role(Role::SearchInput)
                        .aria_label("Find by name")
                        .aria_value(query.clone())
                        .w(px(200.))
                        .min_w_0()
                        .h(px(28.))
                        .rounded(px(7.))
                        .px(px(8.))
                        .gap(px(6.))
                        .bg(rgba(FILL))
                        .border_1()
                        .border_color(rgb(ACCENT))
                        .child(img(self.glyph("find", t.ink)).size(px(14.)).flex_none())
                        .child(div().truncate().child(if query.is_empty() {
                            "Type a name…".into()
                        } else {
                            format!("{query}│")
                        })),
                )
                .child(button("prev-match", "Previous").on_click(cx.listener(
                    move |this, _, w, cx| {
                        this.find(this.query.clone().unwrap_or_default(), at - 1, w, cx);
                    },
                )))
                .child(
                    button("next-match", "Next").on_click(cx.listener(move |this, _, w, cx| {
                        this.find(this.query.clone().unwrap_or_default(), at + 1, w, cx);
                    })),
                )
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
        let summary = if self.review.is_some() {
            "Back to layout".into()
        } else if changes.is_empty() {
            "Review".into()
        } else {
            format!("Review · {}", changes.len())
        };
        bar.child(
            self.tool("library", "library", "App Library", false, t)
                .aria_keyshortcuts("Meta+L")
                .when(self.show_library, |b| b.bg(rgba(FILL)))
                .on_click(cx.listener(|this, _, _, cx| {
                    this.show_library = !this.show_library;
                    cx.notify();
                })),
        )
        .child(
            self.tool("sharing", "mcp", self.sharing_label(), wide, t)
                .aria_keyshortcuts("Meta+K")
                .when(self.share.is_some(), |b| b.bg(rgba(FILL)))
                .on_click(cx.listener(|this, _, w, cx| this.open_sharing(w, cx))),
        )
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
            self.tool("profiles", "profiles", "Profiles", wide, t)
                .aria_keyshortcuts("Meta+P")
                .on_click(cx.listener(|this, _, w, cx| this.open_panel(true, w, cx))),
        )
        .child(
            self.tool("organize", "organize", "Organize", wide, t)
                .aria_keyshortcuts("Meta+O")
                .on_click(cx.listener(|this, _, w, cx| this.open_panel(false, w, cx))),
        )
        .child(
            button("review", summary)
                .track_focus(&self.review_focus)
                .aria_keyshortcuts("Meta+I")
                .when(!changes.is_empty() && self.review.is_none(), accent)
                .on_click(cx.listener(|this, _, w, cx| this.review(w, cx))),
        )
        .child(
            button("read", self.connection.button())
                .aria_keyshortcuts("Meta+R")
                .when(!self.connection.live(), accent)
                .when(!self.connection.busy(), |b| {
                    b.on_click(cx.listener(|this, _, w, cx| this.read_usb(w, cx)))
                }),
        )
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

    // Page dots in the middle, the way out of a folder on the left and zoom on the right.
    fn footer(&self, t: &Theme, cx: &mut Context<Self>) -> Div {
        let parent = match self.active {
            List::Folder(id, _) => Some(locate(&self.draft, id)),
            _ => None,
        };
        let part = (self.zoom - ZOOM_MIN) / (1. - ZOOM_MIN);
        row()
            .w_full()
            .h(px(FOOTER))
            .flex_none()
            .px(px(16.))
            .child(
                row()
                    .w(px(190.))
                    .gap(px(4.))
                    .child(
                        self.tool("wallpaper", "photo", "Wallpaper", parent.is_none(), t)
                            .on_click(cx.listener(|this, _, w, cx| this.choose_wallpaper(w, cx))),
                    )
                    .when_some(parent, |el, parent| {
                        let list = if parent.list == List::Dock {
                            List::Page(0)
                        } else {
                            parent.list
                        };
                        let end = Position {
                            list,
                            index: self.draft.layout()[&list].len(),
                        };
                        let back =
                            self.tool("back", "back", "Pages", true, t)
                                .on_click(cx.listener(move |this, _, w, cx| {
                                    this.active = list;
                                    this.go(parent, w, cx);
                                }));
                        el.child(self.target(back, end, cx))
                    }),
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

    pub(super) fn details(
        &mut self,
        changes: &[Change],
        available: f32,
        cx: &mut Context<Self>,
    ) -> Div {
        let rows = (available / 46.).max(1.) as usize;
        let page = self
            .review
            .unwrap_or_default()
            .min(changes.len().saturating_sub(1) / rows);
        self.review = Some(page);
        let discard = self.confirm_reset;
        let scope = changed_lists(changes)
            .into_iter()
            .map(|list| self.title(list))
            .collect::<Vec<_>>()
            .join("  ·  ");
        div()
            .flex_1()
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .when(!self.sharing, |el| el.px_6())
            .w_full()
            .child(
                div()
                    .w_full()
                    .max_w(px(840.))
                    .flex()
                    .flex_col()
                    .gap_2()
                    .child(
                        row()
                            .gap_2()
                            .child(
                                div()
                                    .flex_1()
                                    .min_w_0()
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_size(px(19.))
                                    .child(if changes.is_empty() {
                                        "No changes yet".into()
                                    } else {
                                        format!("{} changed positions", changes.len())
                                    }),
                            )
                            .when(!changes.is_empty() && !self.sharing, |el| {
                                el.child(
                                    button(
                                        "reset",
                                        if discard {
                                            "Confirm discard"
                                        } else {
                                            "Discard all…"
                                        },
                                    )
                                    .when(discard, |b| b.bg(rgb(DANGER)).text_color(rgb(WHITE)))
                                    .on_click(cx.listener(
                                        |this, event: &ClickEvent, w, cx| {
                                            if event.click_count() <= 1 {
                                                this.reset(w, cx);
                                            }
                                        },
                                    )),
                                )
                            }),
                    )
                    .child(div().truncate().child(scope))
                    .children(changes.iter().skip(page * rows).take(rows).enumerate().map(
                        |(i, c)| {
                            let pos = c.to;
                            let title = self.name(c.id).to_owned();
                            let route =
                                format!("{} → {}", self.location(c.from), self.location(pos));
                            let item = row()
                                .id(("change", i))
                                .debug_selector(move || format!("change-{i}"))
                                .aria_label(format!("{title}, {route}"))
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
                                    .on_click(
                                        cx.listener(move |this, _, w, cx| this.go(pos, w, cx)),
                                    )
                            }
                        },
                    ))
                    .when(changes.len() > rows, |el| {
                        el.child(
                            row()
                                .gap_2()
                                .justify_center()
                                .child(button("prev-changes", "Previous").on_click(cx.listener(
                                    move |this, _, _, cx| {
                                        this.review = Some(page.saturating_sub(1));
                                        cx.notify();
                                    },
                                )))
                                .child(format!("{} / {}", page + 1, changes.len().div_ceil(rows)))
                                .child(button("next-changes", "Next").on_click(cx.listener(
                                    move |this, _, _, cx| {
                                        this.review = Some(page + 1);
                                        cx.notify();
                                    },
                                ))),
                        )
                    }),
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
            && canvas(pos.list)
        {
            self.active = pos.list;
        }
        let snapshot = self.draft.snapshot();
        let (cols, rows) = snapshot.grid(List::Page(0));
        let dock = snapshot.grid(List::Dock).0;
        // Zoom 1 fits one screen and its caption between the toolbar and the footer.
        let fit = (height - TOOLBAR - FOOTER - 78.) / screen_factor(rows);
        let pitch = (fit.min(88.) * self.zoom).max(8.);
        let screen = screen_size(pitch, cols, rows, dock).0;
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
            .capture_key_down(cx.listener(Self::key));
        if self.sharing || self.profiles.is_some() || self.organizer.is_some() {
            let (title, panel) = if self.sharing {
                ("MCP server", self.sharing_panel(height, cx))
            } else if self.profiles.is_some() {
                ("Profiles", self.profile_panel(cx))
            } else {
                ("Organize", self.organizer_panel(cx))
            };
            return app
                .child(
                    row()
                        .w_full()
                        .h(px(TOOLBAR))
                        .flex_none()
                        .pl(px(INSET))
                        .pr(px(12.))
                        .gap_3()
                        .bg(rgb(t.bar))
                        .border_b_1()
                        .border_color(rgba(LINE))
                        .child(
                            div()
                                .text_size(px(15.))
                                .font_weight(FontWeight::SEMIBOLD)
                                .child(title),
                        )
                        .child(
                            div()
                                .flex_1()
                                .min_w_0()
                                .truncate()
                                .text_color(rgb(t.muted))
                                .child(self.connection.label().to_owned()),
                        )
                        .when(!self.sharing && self.share.is_some(), |el| {
                            el.child(self.sharing_label())
                        })
                        .child(
                            button("close-panel", "Back to layout")
                                .track_focus(&self.review_focus)
                                .on_click(cx.listener(|this, _, w, cx| this.close_panel(w, cx))),
                        ),
                )
                .child(panel);
        }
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
            .on_mouse_up_out(
                MouseButton::Left,
                cx.listener(|this, _, w, cx| {
                    this.zooming = false;
                    if cx.has_active_drag() {
                        this.clear(w, cx);
                    }
                }),
            )
            .child(self.toolbar(&changes, t, width, cx));
        if self.review.is_some() {
            app = app.child(self.details(&changes, height - TOOLBAR - FOOTER - 110., cx));
        } else {
            let fits = lists.len() as f32 * self.span - gap + 80. <= room;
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
                .on_drag_move(
                    cx.listener(|this, event: &DragMoveEvent<PlacementId>, _, cx| {
                        this.edge_scroll(event.event.position, event.bounds, cx);
                    }),
                )
                .on_drag_move(cx.listener(|this, event: &DragMoveEvent<PageDrag>, _, cx| {
                    this.edge_scroll(event.event.position, event.bounds, cx);
                }))
                .on_drop(cx.listener(|this, files: &ExternalPaths, _, cx| {
                    if let Some(path) = files.paths().first() {
                        this.set_wallpaper(path, cx);
                    }
                }))
                .children(lists.iter().map(|&list| {
                    let title = self.title(list);
                    let count = self.draft.layout()[&list].len();
                    let n = page_number(list);
                    let page = matches!(list, List::Page(_));
                    div()
                        .id(("column", n))
                        .flex_none()
                        .flex()
                        .flex_col()
                        .items_center()
                        .gap(px(10.))
                        // Drop a dragged page caption on another page to take its place.
                        .when(page, |column| {
                            column
                                .drag_over::<PageDrag>(|style, _, _, _| style.opacity(0.55))
                                .on_drop(cx.listener(move |this, drag: &PageDrag, w, cx| {
                                    this.move_page(drag.0, n, w, cx);
                                }))
                        })
                        .child(self.screen(list, pitch, &board, cx))
                        .child(
                            row()
                                .id(("caption", n))
                                .when(page, |caption| {
                                    caption.cursor_move().on_drag(
                                        PageDrag(n),
                                        move |_, _, _, cx| {
                                            cx.new(|_| Chip(format!("Page {}", n + 1)))
                                        },
                                    )
                                })
                                .gap(px(8.))
                                .text_size(px(12.))
                                .child(
                                    div()
                                        .id(format!("title-{list:?}"))
                                        .role(Role::Heading)
                                        .aria_label(title.clone())
                                        .font_weight(FontWeight::SEMIBOLD)
                                        .child(title),
                                )
                                .child(
                                    div()
                                        .text_color(rgb(t.muted))
                                        .child(format!("{count} items")),
                                )
                                .when(
                                    changed.contains(&list) || changed.contains(&List::Dock),
                                    |el| {
                                        el.child(
                                            div()
                                                .text_color(rgb(t.warn))
                                                .font_weight(FontWeight::SEMIBOLD)
                                                .child(if changed.contains(&list) {
                                                    "Edited"
                                                } else {
                                                    "Dock edited"
                                                }),
                                        )
                                    },
                                ),
                        )
                }));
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
        app.child(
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
                                    .max_w_full()
                                    .truncate()
                                    .px(px(12.))
                                    .py(px(5.))
                                    .rounded_full()
                                    .bg(rgb(0x3a3a3c))
                                    .shadow_md()
                                    .text_color(rgb(WHITE))
                                    .text_size(px(12.))
                                    .child(status),
                            ),
                    )
                })
                .child(self.footer(t, cx)),
        )
    }
}
