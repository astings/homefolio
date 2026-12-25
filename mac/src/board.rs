use super::*;
use gpui::{
    ClickEvent, Div, FontWeight, MouseButton, ObjectFit, Role, Stateful, WindowAppearance, div,
    img, rgb, rgba,
};
use homefolio::Change;
use std::collections::BTreeSet;

pub(super) fn row() -> Div {
    div().flex().items_center()
}

pub(super) fn button(id: impl Into<String>, label: impl Into<String>) -> Stateful<Div> {
    let label = label.into();
    let id = id.into();
    row()
        .id(id.clone())
        .debug_selector(|| id.clone())
        .accessibility_id(id)
        .role(Role::Button)
        .aria_label(label.clone())
        .focusable()
        .tab_stop(true)
        .cursor_pointer()
        .px(px(9.))
        .h(px(30.))
        .rounded(px(8.))
        .border_1()
        .border_color(rgba(0x899aa344))
        .justify_center()
        .text_size(px(13.))
        .hover(|s| s.border_color(rgb(0x40b69f)))
        .focus(|s| s.border_color(rgb(0x36b39d)))
        .child(label)
}

pub(super) fn accent(button: Stateful<Div>) -> Stateful<Div> {
    button.bg(rgb(0x126859)).text_color(rgb(0xffffff))
}

pub(super) fn picture(name: &str, image: Option<&Arc<Image>>, side: f32) -> Div {
    let initial = name.chars().next().unwrap_or('?').to_string();
    let placeholder = move || {
        row()
            .size_full()
            .justify_center()
            .text_size(px(side * 0.45))
            .font_weight(FontWeight::SEMIBOLD)
            .bg(rgb(0x51677b))
            .text_color(rgb(0xffffff))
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
        picture(&self.name, self.image.as_ref(), 44.)
            .shadow_lg()
            .when(self.count > 1, |el| el.child(badge(self.count)))
    }
}

fn badge(n: usize) -> Div {
    row()
        .absolute()
        .top_0()
        .right_0()
        .size(px(19.))
        .rounded_full()
        .justify_center()
        .bg(rgb(0xc5ffdf))
        .text_color(rgb(0x154238))
        .font_weight(FontWeight::BOLD)
        .text_size(px(11.))
        .child(n.to_string())
}

struct Board {
    pitch: f32,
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
        if self.status.is_empty() {
            "Drag or click to move · Space or ⌘-click to select several · Return opens a folder"
                .into()
        } else {
            self.status.clone()
        }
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
        .drag_over::<PlacementId>(|s, _, _, _| s.bg(rgba(0x98ecd848)).border_color(rgb(0xd0ffe8)))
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
            .bg(rgb(0xb7cdd8));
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
            (
                "Next connections",
                "18 min",
                "Central     ───●───     Harbour",
            )
        } else {
            ("Departure", "8 min", "North Station")
        };
        div()
            .size_full()
            .flex()
            .flex_col()
            .justify_between()
            .p(px(side * 0.16))
            .rounded(px(side * 0.27))
            .bg(rgb(if wide { 0xcef2df } else { 0xffdfac }))
            .text_color(rgb(0x173e46))
            .font_weight(FontWeight::SEMIBOLD)
            .text_size(px(12.))
            .child(heading)
            .child(
                div()
                    .truncate()
                    .text_size(px(if self.connection.live() {
                        14.
                    } else {
                        side * 0.37
                    }))
                    .line_height(px(side * 0.45))
                    .child(main.to_owned()),
            )
            .child(div().truncate().text_size(px(11.)).child(foot))
    }

    fn tile(
        &self,
        pos: Position,
        cell: &homefolio::Cell,
        board: &Board,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let side = board.pitch;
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
        let element_id = match pos.list {
            List::Folder(_, page) => format!("Folder({page})-{}", pos.index),
            list => format!("{list:?}-{}", pos.index),
        };
        let mut tile = row()
            .id(element_id.clone())
            .debug_selector(|| element_id.clone())
            .accessibility_id(element_id)
            .role(Role::Button)
            .aria_label(location)
            .aria_description("Space toggles selection. Return selects, inserts or opens a folder.")
            .track_focus(&self.focus[&pos.list][pos.index])
            .absolute()
            .left(px(10. + cell.column as f32 * side))
            .top(px(10. + cell.row as f32 * side))
            .w(px(cell.width as f32 * side))
            .h(px(cell.height as f32 * side))
            .flex_col()
            .justify_center()
            .rounded(px(13.))
            .border_2()
            .border_color(rgba(0))
            .text_color(rgb(0xffffff))
            .text_size(px(11.))
            .line_height(px(14.))
            .hover(|s| s.bg(rgba(0xffffff1f)))
            .focus(|s| s.border_color(rgb(0xadffdf)))
            .cursor_pointer()
            .on_click(cx.listener(move |this, event: &ClickEvent, window, cx| {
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
            tile = tile.bg(rgba(0x75e3b94a)).child(
                div()
                    .absolute()
                    .top(px(8.))
                    .bottom(px(8.))
                    .map(|s| if after { s.right_0() } else { s.left_0() })
                    .w(px(4.))
                    .rounded_full()
                    .bg(rgb(0xb0fce0)),
            );
        }
        let tile = self.target(tile, pos, cx);
        let Some(id) = id else {
            return tile.child(
                row()
                    .size(px(side * 0.51))
                    .rounded_full()
                    .justify_center()
                    .bg(rgba(0x142d4199))
                    .border_1()
                    .border_color(rgba(0xffffff66))
                    .text_size(px(23.))
                    .child("+"),
            );
        };
        if cell.width > 1 || cell.height > 1 {
            return tile.p(px(4.)).child(self.widget(id, cell.width > 2, side));
        }
        let icon_size = (side * 0.64).min(side - 22.).max(1.);
        let image = self.icons.get(&id);
        let icon = if folder {
            self.folder(id, icon_size)
        } else {
            picture(name, image, icon_size)
        };
        let mut tile = tile.gap(px(1.)).child(icon).child(
            div()
                .max_w_full()
                .px(px(3.))
                .rounded(px(4.))
                .bg(rgba(0x0d293e80))
                .truncate()
                .child(name.to_owned()),
        );
        if let Some(order) = self.selected.iter().position(|&item| item == id) {
            tile = tile
                .bg(rgba(0x96f4d14d))
                .aria_selected(true)
                .child(badge(order + 1));
        } else if board.shifted.contains(&id) {
            tile = tile.child(
                row()
                    .absolute()
                    .top_0()
                    .right_0()
                    .size(px(18.))
                    .justify_center()
                    .rounded_full()
                    .text_color(rgb(0x21394a))
                    .bg(rgb(0xffdfac))
                    .child("↔"),
            );
        }
        if !movable {
            return tile.child(
                div()
                    .absolute()
                    .top_0()
                    .right_0()
                    .rounded_md()
                    .px_1()
                    .bg(rgb(0x1d394d))
                    .text_size(px(9.))
                    .child("Fixed"),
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

    fn grid(&self, list: List, board: &Board, cx: &mut Context<Self>) -> Div {
        let (columns, rows) = self.draft.snapshot().grid(list);
        let side = board.pitch;
        let mut grid = div()
            .relative()
            .flex_none()
            .rounded(px(23.))
            .overflow_hidden()
            .w(px(columns as f32 * side + 20.))
            .h(px(rows as f32 * side + 20.))
            .bg(rgb(0x203f54))
            .shadow_md();
        if matches!(list, List::Page(_)) {
            grid = grid.child(
                img(self.coast.clone())
                    .absolute()
                    .size_full()
                    .object_fit(ObjectFit::Cover),
            );
        }
        for (index, cell) in self.draft.slots(list).iter().enumerate() {
            grid = grid.child(self.tile(Position { list, index }, cell, board, cx));
        }
        grid
    }
}

fn changed_lists(changes: &[Change]) -> BTreeSet<List> {
    changes
        .iter()
        .flat_map(|c| [c.from.list, c.to.list])
        .collect()
}

impl Editor {
    fn toolbar(&self, changes: &[Change], cx: &mut Context<Self>) -> Div {
        let discard = self.confirm_reset;
        row()
            .w_full()
            .h(px(60.))
            .flex_none()
            .px_4()
            .gap_2()
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .flex()
                    .flex_col()
                    .child(
                        div()
                            .text_size(px(17.))
                            .font_weight(FontWeight::SEMIBOLD)
                            .truncate()
                            .child(self.connection.label().to_owned()),
                    )
                    .child(
                        div()
                            .text_size(px(12.))
                            .truncate()
                            .child("Approximate grid · USB read only"),
                    ),
            )
            .when(!self.connection.live() && !self.connection.busy(), |el| {
                el.child(
                    button("sharing", self.sharing_label())
                        .aria_keyshortcuts("Meta+K")
                        .when(self.share.is_some(), accent)
                        .on_click(cx.listener(|this, _, w, cx| this.open_sharing(w, cx))),
                )
            })
            .child(
                button("undo", "Undo")
                    .aria_keyshortcuts("Meta+Z")
                    .on_click(cx.listener(|this, _, w, cx| this.history(false, w, cx))),
            )
            .child(
                button("redo", "Redo")
                    .aria_keyshortcuts("Meta+Shift+Z")
                    .on_click(cx.listener(|this, _, w, cx| this.history(true, w, cx))),
            )
            .when(!changes.is_empty(), |el| {
                el.child(
                    button(
                        "reset",
                        if discard {
                            "Confirm discard"
                        } else {
                            "Discard…"
                        },
                    )
                    .when(discard, |b| b.bg(rgb(0x9b3b37)).text_color(rgb(0xffffff)))
                    .on_click(cx.listener(
                        |this, event: &ClickEvent, w, cx| {
                            if event.click_count() <= 1 {
                                this.reset(w, cx);
                            }
                        },
                    )),
                )
            })
            .child(
                accent(button("read", self.connection.button()))
                    .aria_keyshortcuts("Meta+R")
                    .when(!self.connection.busy(), |b| {
                        b.on_click(cx.listener(|this, _, w, cx| this.read_usb(w, cx)))
                    }),
            )
    }

    fn navigation(&self, changes: &[Change], width: f32, cx: &mut Context<Self>) -> Div {
        let lists = pages(&self.draft, self.active);
        let count = lists.len();
        let parent = match self.active {
            List::Folder(id, _) => Some(locate(&self.draft, id)),
            _ => None,
        };
        let space = if parent.is_some() { 560. } else { 504. };
        let limit = ((width - space) / 34.).max(3.) as usize;
        let start = page_number(self.active)
            .saturating_sub(limit / 2)
            .min(count.saturating_sub(limit));
        let nav = row().w_full().px_4().h(px(46.)).gap_2().flex_none();
        if let Some(query) = &self.query {
            let at = self.result as isize;
            return nav
                .child(
                    row()
                        .id("search")
                        .role(Role::SearchInput)
                        .aria_label("Find by name")
                        .aria_value(query.clone())
                        .flex_1()
                        .min_w_0()
                        .h(px(30.))
                        .rounded_md()
                        .px_3()
                        .border_1()
                        .border_color(rgb(0x23a78d))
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
                .child(
                    button("close-find", "Done").on_click(cx.listener(|this, _, w, cx| {
                        let query = this.query.take().unwrap_or_default();
                        if let Some(&pos) = matches(&this.draft, &query).get(this.result) {
                            this.go(pos, w, cx);
                        } else {
                            this.jump(this.active, w, cx);
                        }
                    })),
                );
        }
        let summary = if self.review.is_some() {
            "Back to layout".into()
        } else {
            format!("Review · {}", changes.len())
        };
        nav.child(
            button("find", "Find  ⌘F")
                .aria_keyshortcuts("Meta+F")
                .on_click(cx.listener(|this, _, w, cx| this.find(String::new(), 0, w, cx))),
        )
        .child(
            button("profiles", "Profiles")
                .aria_keyshortcuts("Meta+P")
                .on_click(cx.listener(|this, _, w, cx| this.open_panel(true, w, cx))),
        )
        .child(
            button("organize", "Organize")
                .aria_keyshortcuts("Meta+O")
                .on_click(cx.listener(|this, _, w, cx| this.open_panel(false, w, cx))),
        )
        .child(
            row()
                .flex_1()
                .justify_center()
                .gap_1()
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
                        button("back", "Pages").on_click(cx.listener(move |this, _, w, cx| {
                            this.active = list;
                            this.go(parent, w, cx);
                        }));
                    el.child(self.target(back, end, cx))
                })
                .child(
                    button("previous", "‹")
                        .aria_label("Previous page")
                        .on_click(cx.listener(|this, _, w, cx| this.step(false, w, cx))),
                )
                .children(lists.into_iter().skip(start).take(limit).map(|list| {
                    let n = page_number(list);
                    let pos = Position {
                        list,
                        index: self.draft.layout()[&list].len(),
                    };
                    self.target(
                        button(format!("page-{n}"), (n + 1).to_string())
                            .px_0()
                            .w(px(29.))
                            .aria_label(self.title(list))
                            .when(self.active == list, accent)
                            .on_click(cx.listener(move |this, _, w, cx| this.jump(list, w, cx))),
                        pos,
                        cx,
                    )
                }))
                .child(
                    button("next", "›")
                        .aria_label("Next page")
                        .on_click(cx.listener(|this, _, w, cx| this.step(true, w, cx))),
                ),
        )
        .child(
            button("review", summary)
                .track_focus(&self.review_focus)
                .aria_keyshortcuts("Meta+I")
                .on_click(cx.listener(|this, _, w, cx| this.review(w, cx))),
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
                        div()
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_size(px(19.))
                            .child(if changes.is_empty() {
                                "No changes yet".into()
                            } else {
                                format!("{} changed positions", changes.len())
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
                                .border_color(rgba(0x899aa344))
                                .rounded_md()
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
                                    .focus(|s| s.border_color(rgb(0x23a78d)))
                                    .hover(|s| s.bg(rgba(0x899aa322)))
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
        let dark = matches!(
            window.appearance(),
            WindowAppearance::Dark | WindowAppearance::VibrantDark
        );
        let (bg, ink, surface) = if dark {
            (0x162632, 0xeaf0f4, 0x20323d)
        } else {
            (0xf2f5f6, 0x183341, 0xffffff)
        };
        let focus = self.focused(window);
        if let Some(pos) = focus
            && pos.list != List::Dock
        {
            self.active = pos.list;
        }
        let (cols, rows) = self.draft.snapshot().grid(self.active);
        let dock = self.draft.snapshot().grid(List::Dock).0;
        let pitch = ((height - 264.) / (rows + 1) as f32)
            .min(74.)
            .min((width - 130.) / cols.max(dock) as f32)
            .max(1.);
        self.columns = ((width - 16.) / (cols as f32 * pitch + 42.)).max(1.) as usize;
        let lists = visible_pages(&self.draft, self.active, self.columns);
        let mut board = Board {
            pitch,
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
            .bg(rgb(bg))
            .text_color(rgb(ink))
            .text_size(px(13.))
            .capture_key_down(cx.listener(Self::key));
        if self.sharing || self.profiles.is_some() || self.organizer.is_some() {
            let (title, panel) = if self.sharing {
                ("MCP sharing", self.sharing_panel(height, cx))
            } else if self.profiles.is_some() {
                ("Profiles", self.profile_panel(cx))
            } else {
                ("Organize", self.organizer_panel(cx))
            };
            return app
                .child(
                    row()
                        .w_full()
                        .h(px(56.))
                        .flex_none()
                        .px_4()
                        .gap_3()
                        .bg(rgb(surface))
                        .child(
                            div()
                                .text_size(px(18.))
                                .font_weight(FontWeight::SEMIBOLD)
                                .child(title),
                        )
                        .child(
                            div()
                                .flex_1()
                                .min_w_0()
                                .truncate()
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
            .on_mouse_move(cx.listener(|this, _, _, cx| {
                if this.hover.take().is_some() {
                    cx.notify();
                }
            }))
            .on_mouse_up(
                MouseButton::Left,
                cx.listener(|this, _, w, cx| {
                    if cx.has_active_drag() {
                        this.clear(w, cx);
                    }
                }),
            )
            .on_mouse_up_out(
                MouseButton::Left,
                cx.listener(|this, _, w, cx| {
                    if cx.has_active_drag() {
                        this.clear(w, cx);
                    }
                }),
            )
            .child(self.toolbar(&changes, cx).bg(rgb(surface)))
            .child(self.navigation(&changes, width, cx));
        if self.review.is_some() {
            app = app.child(self.details(&changes, height - 265., cx));
        } else {
            app = app
                .child(
                    row()
                        .flex_1()
                        .justify_center()
                        .gap(px(22.))
                        .children(lists.iter().map(|&list| {
                            let title = self.title(list);
                            let count = self.draft.layout()[&list].len();
                            div()
                                .flex()
                                .flex_col()
                                .gap(px(7.))
                                .w(px(cols as f32 * pitch + 20.))
                                .child(
                                    row()
                                        .w_full()
                                        .justify_between()
                                        .px_2()
                                        .gap_2()
                                        .child(
                                            div()
                                                .id(format!("title-{list:?}"))
                                                .role(Role::Heading)
                                                .aria_label(title.clone())
                                                .min_w_0()
                                                .truncate()
                                                .text_size(px(15.))
                                                .font_weight(FontWeight::SEMIBOLD)
                                                .child(title),
                                        )
                                        .child(if changed.contains(&list) {
                                            format!("{count} items · edited")
                                        } else {
                                            format!("{count} items")
                                        }),
                                )
                                .child(self.grid(list, &board, cx))
                        })),
                )
                .child(
                    row()
                        .gap_3()
                        .mb_3()
                        .child(div().font_weight(FontWeight::SEMIBOLD).child(
                            if changed.contains(&List::Dock) {
                                "Dock · edited"
                            } else {
                                "Dock"
                            },
                        ))
                        .child(self.grid(List::Dock, &board, cx)),
                );
        }
        let hint = if self.connection.notice().is_empty() {
            "1–9 pages · [ ] previous / next · D dock · Esc cancel"
        } else {
            self.connection.notice()
        };
        app.child(
            div()
                .w_full()
                .h(px(58.))
                .flex_none()
                .bg(rgb(surface))
                .px_4()
                .flex()
                .flex_col()
                .justify_center()
                .gap_1()
                .child(
                    div()
                        .id("status")
                        .role(Role::Status)
                        .aria_label(status.clone())
                        .truncate()
                        .font_weight(FontWeight::SEMIBOLD)
                        .child(status),
                )
                .child(
                    div()
                        .text_size(px(12.))
                        .line_height(px(14.))
                        .max_h(px(28.))
                        .overflow_hidden()
                        .child(hint.to_owned()),
                ),
        )
    }
}
