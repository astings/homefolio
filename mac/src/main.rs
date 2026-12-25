mod art;
mod sample;

use gpui::{
    App, Bounds, Context, Div, FocusHandle, FontWeight, Image, KeyDownEvent, Role, TitlebarOptions,
    Window, WindowBounds, WindowOptions, div, img, prelude::*, px, rgb, rgba, size,
};
use sample::{DOCK, Sample, Tile};
use std::{collections::HashMap, sync::Arc, time::Duration};

struct Demo {
    sample: Sample,
    focus: Vec<FocusHandle>,
    picked: Option<usize>,
    status: String,
    icons: HashMap<String, Arc<Image>>,
    coast: Arc<Image>,
}

fn location(i: usize) -> String {
    if i >= DOCK {
        format!("Dock, position {}", i - DOCK + 1)
    } else {
        format!(
            "Page {}, row {}, column {}",
            i / 24 + 1,
            i % 24 / 4 + 1,
            i % 4 + 1
        )
    }
}

struct Drag(usize, String, Option<Arc<Image>>);

fn picture(name: &str, image: Option<&Arc<Image>>) -> Div {
    div()
        .size(px(46.))
        .rounded(px(11.))
        .flex()
        .items_center()
        .justify_center()
        .map(|el| match image {
            Some(icon) => el.child(img(icon.clone()).size_full()),
            None => el
                .bg(rgba(0xffffff38))
                .child(name.chars().next().unwrap_or('?').to_string()),
        })
}

impl Render for Drag {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        picture(&self.1, self.2.as_ref()).shadow_lg()
    }
}

impl Demo {
    fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let sample = Sample::load();
        let focus: Vec<_> = (0..sample.0.len())
            .map(|_| cx.focus_handle().tab_stop(true))
            .collect();
        window.focus(&focus[1], cx);
        let names: Vec<_> = sample
            .0
            .iter()
            .filter_map(|t| match t {
                Tile::Icon(name) => Some(name.clone()),
                _ => None,
            })
            .collect();
        cx.spawn(async move |this, cx| {
            for name in names {
                cx.background_executor()
                    .timer(Duration::from_millis(110))
                    .await;
                if this
                    .update(cx, |demo: &mut Demo, cx| {
                        demo.icons.insert(name.clone(), art::icon(&name));
                        cx.notify();
                    })
                    .is_err()
                {
                    break;
                }
            }
        })
        .detach();
        Self {
            sample,
            focus,
            picked: None,
            status: String::new(),
            icons: HashMap::new(),
            coast: art::svg(include_str!("coast.svg")),
        }
    }

    fn place(&mut self, from: usize, to: usize, window: &mut Window, cx: &mut Context<Self>) {
        self.picked = None;
        if self.sample.move_icon(from, to) {
            if let Tile::Icon(name) = &self.sample.0[to] {
                self.status = format!("{name} moved to {}", location(to));
            }
            window.focus(&self.focus[to], cx);
        } else {
            self.status.clear();
        }
        cx.notify();
    }

    fn activate(&mut self, slot: usize, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(from) = self.picked {
            self.place(from, slot, window, cx);
        } else if let Tile::Icon(name) = &self.sample.0[slot] {
            self.picked = Some(slot);
            self.status = format!("{name} selected · Choose a slot or press Esc");
            window.focus(&self.focus[slot], cx);
            cx.notify();
        }
    }

    fn key(&mut self, event: &KeyDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        let key = &event.keystroke;
        if key.modifiers.platform && matches!(key.key.as_str(), "q" | "w") {
            window.remove_window();
            return;
        }
        if key.modifiers.platform || key.modifiers.control || key.modifiers.alt {
            return;
        }
        match key.key.as_str() {
            "tab" if key.modifiers.shift => window.focus_prev(cx),
            "tab" => window.focus_next(cx),
            "escape" => {
                cx.stop_active_drag(window);
                self.picked = None;
                self.status.clear();
                cx.notify();
            }
            "1" | "2" | "d" if !event.is_held && !cx.has_active_drag() => {
                let Some(from) = self
                    .picked
                    .or_else(|| self.focus.iter().position(|f| f.is_focused(window)))
                else {
                    return;
                };
                if !matches!(self.sample.0[from], Tile::Icon(_)) {
                    return;
                }
                let dest = match key.key.as_str() {
                    "1" => 0..24,
                    "2" => 24..DOCK,
                    _ => DOCK..DOCK + 4,
                };
                if let Some(to) = dest.into_iter().find(|&i| self.sample.0[i] == Tile::Empty) {
                    self.place(from, to, window, cx);
                } else {
                    self.status = "Full · Select another icon to swap".into();
                    cx.notify();
                }
            }
            _ => (),
        }
    }

    fn cell(&self, i: usize, cx: &mut Context<Self>) -> gpui::Stateful<Div> {
        let tile = &self.sample.0[i];
        let caption = match tile {
            Tile::Icon(name) => name.as_str(),
            Tile::Empty => "Empty",
            Tile::Unknown => "Unknown",
            _ => unreachable!(),
        };
        let label = format!("{caption}, {}", location(i));
        let cell = div()
            .id(("cell", i))
            .size(px(72.))
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .gap(px(2.))
            .rounded(px(13.))
            .border_2()
            .border_color(rgba(0))
            .text_color(rgb(0xffffff))
            .text_size(px(11.))
            .line_height(px(14.))
            .aria_label(label)
            .accessibility_id(format!("slot-{i}"));
        if matches!(tile, Tile::Unknown) {
            return cell
                .role(Role::Image)
                .child(picture("?", None))
                .child("Unknown");
        }
        let cell = cell
            .track_focus(&self.focus[i])
            .role(Role::Button)
            .aria_description("Select a source, then a destination. Occupied icons swap.")
            .aria_keyshortcuts("1 2 D")
            .hover(|s| s.bg(rgba(0xffffff20)))
            .focus(|s| s.border_color(rgb(0xb7f8e6)))
            .when(self.picked == Some(i), |s| s.bg(rgba(0xa6ffdc55)))
            .drag_over::<Drag>(|s, _, _, _| s.bg(rgba(0x99ffdc66)).border_color(rgb(0xffffff)))
            .on_drop(
                cx.listener(move |this, drag: &Drag, window, cx| this.place(drag.0, i, window, cx)),
            )
            .on_click(cx.listener(move |this, _, window, cx| this.activate(i, window, cx)));
        if let Tile::Icon(name) = tile {
            let image = self.icons.get(name);
            cell.cursor_move()
                .child(picture(name, image))
                .child(name.clone())
                .on_drag(Drag(i, name.clone(), image.cloned()), |drag, _, _, cx| {
                    cx.new(|_| Drag(drag.0, drag.1.clone(), drag.2.clone()))
                })
        } else {
            cell.cursor_pointer()
                .child(div().size(px(5.)).rounded_full().bg(rgba(0xffffff80)))
        }
    }

    fn page(&self, start: usize, cx: &mut Context<Self>) -> Div {
        let title = format!("Page {}", start / 24 + 1);
        let mut page = div()
            .relative()
            .w(px(336.))
            .h(px(456.))
            .rounded(px(26.))
            .bg(rgb(0x193950))
            .shadow_md()
            .child(img(self.coast.clone()).absolute().size_full());
        for i in start..start + 24 {
            let content = match self.sample.0[i] {
                Tile::Covered => continue,
                Tile::Widget => widget(i).into_any_element(),
                _ => self.cell(i, cx).into_any_element(),
            };
            page = page.child(
                div()
                    .absolute()
                    .left(px(15. + 78. * (i % 4) as f32))
                    .top(px(12. + 72. * ((i - start) / 4) as f32))
                    .child(content),
            );
        }
        div()
            .flex()
            .flex_col()
            .gap_2()
            .child(
                div()
                    .id(("page", start))
                    .role(Role::Heading)
                    .aria_label(title.clone())
                    .pl_2()
                    .font_weight(FontWeight::SEMIBOLD)
                    .child(title),
            )
            .child(page)
    }
}

fn widget(i: usize) -> Div {
    let wide = i == 24;
    let (heading, time, route) = if wide {
        (
            "Next connections",
            "18 min",
            "Central   ────●────   Harbour",
        )
    } else {
        ("Departure", "8 min", "North Station")
    };
    div()
        .w(px(if wide { 298. } else { 142. }))
        .h(px(132.))
        .m(px(5.))
        .rounded(px(19.))
        .bg(rgb(if wide { 0xcef2df } else { 0xffdfac }))
        .text_color(rgb(0x173e46))
        .flex()
        .flex_col()
        .justify_between()
        .p(px(15.))
        .font_weight(FontWeight::SEMIBOLD)
        .text_size(px(13.))
        .child(heading)
        .child(div().text_size(px(30.)).child(time))
        .child(div().text_size(px(12.)).child(route))
}

impl Render for Demo {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div().id("homefolio").role(Role::Application).aria_label("Homefolio sample")
            .size_full().flex().flex_col().items_center().bg(rgb(0xf3f5f6))
            .text_color(rgb(0x172b37)).text_size(px(14.))
            .on_key_down(cx.listener(Self::key))
            .child(div().w_full().h(px(58.)).px_6().flex().items_center().justify_between()
                .bg(rgb(0xffffff)).border_b_1().border_color(rgb(0xdce3e5))
                .child(div().flex().items_center().gap_3()
                    .child(div().font_weight(FontWeight::SEMIBOLD).text_size(px(18.)).child("Home Screen"))
                    .child(div().text_size(px(13.)).text_color(rgb(0x536874)).child("Sample iPhone")))
                .child(div().id("reset").role(Role::Button).aria_label("Reset sample")
                    .focusable().tab_stop(true).cursor_pointer().px_3().py_1().rounded_md()
                    .border_1().border_color(rgb(0xc9d3d8)).hover(|s| s.bg(rgb(0xeff4f5)))
                    .focus(|s| s.border_color(rgb(0x087064))).child("Reset sample")
                    .on_click(cx.listener(|this,_,window,cx| {
                        this.sample = Sample::load();
                        this.picked = None;
                        this.status.clear();
                        window.focus(&this.focus[1], cx);
                        cx.notify();
                    }))))
            .child(div().flex().flex_1().items_center().gap_6().child(self.page(0,cx)).child(self.page(24,cx)))
            .child(div().flex().items_center().gap_3().mb_3()
                .child(div().font_weight(FontWeight::SEMIBOLD).child("Dock"))
                .child(div().flex().gap(px(6.)).p(px(6.)).rounded(px(21.)).bg(rgb(0x223f51))
                    .children((DOCK..DOCK+4).map(|i| self.cell(i,cx)))))
            .child(div().w_full().h(px(40.)).bg(rgb(0xffffff)).border_t_1().border_color(rgb(0xdce3e5))
                .px_5().flex().items_center().justify_between().text_color(rgb(0x425968)).text_size(px(12.))
                .child(if self.status.is_empty() { "Drag an icon or select two slots to swap".to_owned() } else { self.status.clone() })
                .child("Tab   Navigate       1 / 2   Move to page       D   Dock       Esc   Cancel"))
    }
}

fn main() {
    gpui_platform::application().run(|cx: &mut App| {
        cx.on_window_closed(|cx, _| cx.quit()).detach();
        let bounds = Bounds::centered(None, size(px(844.), px(744.)), cx);
        cx.open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                window_min_size: Some(size(px(756.), px(718.))),
                titlebar: Some(TitlebarOptions {
                    title: Some("Homefolio".into()),
                    ..Default::default()
                }),
                ..Default::default()
            },
            |window, cx| cx.new(|cx| Demo::new(window, cx)),
        )
        .detach_and_log_err(cx);
        cx.activate(true);
    });
}
