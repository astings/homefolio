use super::*;
use crate::{
    board::{accent, button, picture, row},
    genres,
    organize::{self, Order, Scope},
};
use gpui::{Div, FontWeight, Hsla, Rgba, Task, div, rgba};
use homefolio::Layout;
use plist::{Dictionary, Value};
use std::{borrow::Cow, path::Path};

#[derive(Clone, Copy, PartialEq)]
enum Mode {
    Category,
    Name,
    Color,
}

#[derive(Clone, Copy, PartialEq)]
enum Area {
    Selection,
    Page,
    All,
}

pub(super) struct Organizer {
    mode: Mode,
    area: Area,
    choices: Option<Dictionary>,
    // App Store genres by bundle identifier, kept on this Mac. "" when Apple has none.
    genres: Dictionary,
    lookup: Option<Task<()>>,
    destinations: BTreeMap<String, List>,
    // Category groups go to new folders instead of the chosen pages.
    new_folders: bool,
    // A Name or Color sort over pages empties their folders first.
    unpack: bool,
    editing: Option<(PlacementId, String)>,
    message: String,
    colors: BTreeMap<PlacementId, u32>,
    decoding: Option<Task<()>>,
}

fn load_choices(path: &Path) -> Option<Dictionary> {
    match std::fs::read(path) {
        Ok(data) => {
            let entries = Value::from_reader(std::io::Cursor::new(data))
                .ok()?
                .into_dictionary()?;
            entries
                .values()
                .all(|v| v.as_string().is_some())
                .then_some(entries)
        }
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Some(Dictionary::new()),
        Err(_) => None,
    }
}

// GPUI decodes both the demo SVGs and phone PNGs to BGRA. Neutrals follow the hue wheel.
fn color_key(bytes: &[u8]) -> Option<u32> {
    let color = mean_color(bytes)?;
    let hue = if color.s < 0.1 {
        360
    } else {
        (color.h * 360.) as u32
    };
    Some(hue * 256 + (color.l * 255.) as u32)
}

// The average of an icon's opaque pixels. Widget cards are tinted with it too.
pub(super) fn mean_color(bytes: &[u8]) -> Option<Hsla> {
    let (mut r, mut g, mut b, mut n) = (0u64, 0u64, 0u64, 0u64);
    for pixel in bytes.as_chunks::<4>().0.iter().filter(|p| p[3] >= 128) {
        b += u64::from(pixel[0]);
        g += u64::from(pixel[1]);
        r += u64::from(pixel[2]);
        n += 1;
    }
    if n == 0 {
        return None;
    }
    let mean = |sum| sum as f32 / (255. * n as f32);
    Some(Hsla::from(Rgba {
        r: mean(r),
        g: mean(g),
        b: mean(b),
        a: 1.,
    }))
}

impl Editor {
    pub(super) fn open_organizer(&mut self, cx: &mut Context<Self>) {
        self.organizer = Some(Organizer {
            mode: Mode::Category,
            area: if self.selected.is_empty() {
                Area::All
            } else {
                Area::Selection
            },
            choices: load_choices(&self.data_dir().join("categories.plist")),
            genres: load_choices(&self.data_dir().join("genres.plist")).unwrap_or_default(),
            lookup: None,
            destinations: BTreeMap::new(),
            // A phone has no destinations yet, so start with the choice that needs none.
            new_folders: self.connection.live(),
            unpack: false,
            editing: None,
            message: String::new(),
            colors: BTreeMap::new(),
            decoding: None,
        });
        cx.notify();
    }

    fn set_mode(&mut self, mode: Mode, cx: &mut Context<Self>) {
        let panel = self.organizer.as_mut().unwrap();
        panel.mode = mode;
        panel.editing = None;
        panel.message.clear();
        if mode == Mode::Color {
            let icons = self.icons.clone();
            let renderer = cx.svg_renderer();
            let work = cx.background_spawn(async move {
                icons
                    .into_iter()
                    .filter_map(|(id, image)| {
                        let rendered = image.to_image_data(renderer.clone()).ok()?;
                        Some((id, color_key(rendered.as_bytes(0)?)?))
                    })
                    .collect()
            });
            panel.decoding = Some(cx.spawn(async move |this, cx| {
                let colors = work.await;
                let _ = this.update(cx, |editor, cx| {
                    if let Some(panel) = &mut editor.organizer {
                        panel.colors = colors;
                        panel.decoding = None;
                        cx.notify();
                    }
                });
            }));
        }
        cx.notify();
    }

    fn bundle(&self, id: PlacementId) -> &str {
        self.draft
            .snapshot()
            .record(id)
            .unwrap()
            .as_dictionary()
            .unwrap()["bundleIdentifier"]
            .as_string()
            .unwrap()
    }

    fn category(&self, id: PlacementId) -> (&str, &'static str) {
        let bundle = self.bundle(id);
        let panel = self.organizer.as_ref().unwrap();
        if let Some(value) = panel
            .choices
            .as_ref()
            .and_then(|choices| choices.get(bundle))
            .and_then(Value::as_string)
        {
            return (value, "Your choice");
        }
        if let Some(genre) = panel.genres.get(bundle).and_then(Value::as_string)
            && !genre.is_empty()
        {
            return (genre, "App Store");
        }
        if !self.connection.live() {
            match bundle {
                "example.files" | "example.messages" | "example.focus" => {
                    return ("Business", "Example");
                }
                "example.photos" | "example.podcasts" | "example.books" => {
                    return ("Entertainment", "Example");
                }
                _ => {}
            }
        }
        ("", "Uncategorized")
    }

    /// The bundle identifiers a lookup would send: those of the listed apps of a phone that
    /// have neither a saved choice nor a cached answer. Nothing in the demo.
    fn lookup_ids(&self) -> Vec<String> {
        let panel = self.organizer.as_ref().unwrap();
        let (true, Some(choices)) = (self.connection.live(), &panel.choices) else {
            return Vec::new();
        };
        let mut ids: Vec<_> = organize::candidates(&self.draft, self.scope())
            .into_iter()
            .map(|id| self.bundle(id))
            .filter(|&id| genres::sendable(id))
            .filter(|&id| !choices.contains_key(id) && !panel.genres.contains_key(id))
            .map(str::to_owned)
            .collect();
        ids.sort();
        ids.dedup();
        ids
    }

    // Runs on a click only. The answers are kept beside the saved choices.
    fn lookup_categories(&mut self, cx: &mut Context<Self>) {
        let ids = self.lookup_ids();
        let path = self.data_dir().join("genres.plist");
        let panel = self.organizer.as_mut().unwrap();
        if ids.is_empty() || panel.lookup.is_some() {
            return;
        }
        panel.message.clear();
        // ponytail: closing the sheet drops the answer, but a lookup under way still sends
        // its remaining batches. Fetch one batch per task if that matters.
        let work = cx.background_spawn(async move { genres::fetch(&ids) });
        panel.lookup = Some(cx.spawn(async move |this, cx| {
            let (found, complete) = work.await;
            let _ = this.update(cx, |editor, cx| {
                let Some(panel) = &mut editor.organizer else {
                    return;
                };
                panel.lookup = None;
                for (id, genre) in found {
                    panel.genres.insert(id, genre.into());
                }
                let cache = Value::Dictionary(panel.genres.clone());
                if !complete {
                    panel.message = "The App Store did not answer.".into();
                }
                if crate::storage::save(&path, &cache, true).is_err() && complete {
                    panel.message = "Could not save the categories.".into();
                }
                cx.notify();
            });
        }));
        cx.notify();
    }

    fn save_category(&mut self) {
        let panel = self.organizer.as_ref().unwrap();
        let Some((id, text)) = &panel.editing else {
            return;
        };
        let Some(mut updated) = panel.choices.clone() else {
            return;
        };
        updated.insert(self.bundle(*id).to_owned(), text.trim().into());
        let path = self.data_dir().join("categories.plist");
        let panel = self.organizer.as_mut().unwrap();
        if crate::storage::save(&path, &Value::Dictionary(updated.clone()), true).is_ok() {
            panel.choices = Some(updated);
            panel.editing = None;
            panel.message.clear();
        } else {
            panel.message = "Could not save the category.".into();
        }
    }

    pub(super) fn organizer_key(
        &mut self,
        event: &KeyDownEvent,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let key = &event.keystroke;
        let panel = self.organizer.as_mut().unwrap();
        if let Some((_, text)) = &mut panel.editing {
            match key.key.as_str() {
                "escape" => {
                    panel.editing = None;
                    panel.message.clear();
                }
                "enter" => self.save_category(),
                "backspace" => {
                    text.pop();
                }
                "space" if text.chars().count() < 32 => text.push(' '),
                _ if !key.modifiers.platform && !key.modifiers.control => {
                    if let Some(s) = &key.key_char {
                        text.extend(
                            s.chars()
                                .filter(|c| !c.is_control())
                                .take(32 - text.chars().count()),
                        );
                    }
                }
                _ => return,
            }
        } else {
            match key.key.as_str() {
                "escape" => self.close_panel(w, cx),
                "enter" if key.modifiers.platform => self.commit_organization(w, cx),
                "tab" if key.modifiers.shift => w.focus_prev(cx),
                "tab" => w.focus_next(cx),
                _ => return,
            }
        }
        w.prevent_default();
        cx.stop_propagation();
        cx.notify();
    }

    fn scope(&self) -> Scope<'_> {
        match self.organizer.as_ref().unwrap().area {
            Area::All => Scope::All,
            Area::Page => Scope::Page(self.active),
            Area::Selection => Scope::Selection(&self.selected),
        }
    }

    fn target_list(&self, category: &str) -> Option<List> {
        self.organizer
            .as_ref()
            .unwrap()
            .destinations
            .get(category)
            .copied()
            .or_else(|| match (self.connection.live(), category) {
                (false, "Business") => Some(List::Page(4)),
                (false, "Entertainment") => Some(List::Page(5)),
                _ => None,
            })
    }

    fn cycle_target(&mut self, category: &str, forward: bool, cx: &mut Context<Self>) {
        let lists: Vec<_> = self
            .draft
            .layout()
            .keys()
            .copied()
            .filter(|&list| list != List::Dock)
            .collect();
        let current = lists
            .iter()
            .position(|&l| Some(l) == self.target_list(category));
        let next = if forward {
            current.map_or(0, |i| (i + 1) % lists.len())
        } else {
            (current.unwrap_or(0) + lists.len() - 1) % lists.len()
        };
        self.set_target(category, lists[next], cx);
    }

    fn set_target(&mut self, category: &str, list: List, cx: &mut Context<Self>) {
        self.organizer
            .as_mut()
            .unwrap()
            .destinations
            .insert(category.into(), list);
        cx.notify();
    }

    fn set_new_folders(&mut self, on: bool, cx: &mut Context<Self>) {
        let panel = self.organizer.as_mut().unwrap();
        panel.new_folders = on;
        panel.message.clear();
        cx.notify();
    }

    /// Groups for `Draft::create_folders`, checked on a copy of the draft.
    fn new_folders(&self) -> Result<Vec<(Vec<PlacementId>, String)>, String> {
        if self.organizer.as_ref().unwrap().choices.is_none() {
            return Err("Cannot read saved categories. Your file was kept.".into());
        }
        let scope = self.scope();
        let categories = organize::candidates(&self.draft, scope)
            .into_iter()
            .map(|id| (id, self.category(id).0))
            .filter(|(_, category)| !category.is_empty())
            .collect();
        let groups = organize::folder_groups(&self.draft, scope, &categories);
        if groups.is_empty() {
            return Err("No category has two apps here.".into());
        }
        // ponytail: clones the whole draft on every render; keep the result if drafts get large.
        let mut copy = self.draft.clone();
        copy.create_folders(&groups).map_err(|e| self.explain(e))?;
        Ok(groups)
    }

    // Name and Color sorts over pages can take the apps out of the folders there.
    fn can_unpack(&self) -> bool {
        let panel = self.organizer.as_ref().unwrap();
        panel.mode != Mode::Category
            && match panel.area {
                Area::All => true,
                Area::Page => matches!(self.active, List::Page(_)),
                Area::Selection => false,
            }
    }

    /// The draft a sort reads: this one, or a copy with the folders in scope emptied.
    fn source(&self) -> Result<Cow<'_, Draft>, String> {
        if !(self.organizer.as_ref().unwrap().unpack && self.can_unpack()) {
            return Ok(Cow::Borrowed(&self.draft));
        }
        // ponytail: clones the whole draft on every render; keep the result if drafts get large.
        organize::unpacked(&self.draft, self.scope())
            .map(Cow::Owned)
            .map_err(|e| self.refusal(e))
    }

    fn refusal(&self, error: Error) -> String {
        match error {
            Error::Fixed(id) => {
                format!("Would shift {}. Choose another destination.", self.name(id))
            }
            Error::Overflow(list) => format!("{} is full.", self.title(list)),
            _ => self.explain(error),
        }
    }

    fn organized(&self) -> Result<Layout, String> {
        self.organized_from(&*self.source()?)
    }

    /// The sorted or grouped layout of `draft`, which is this draft or its unpacked copy.
    fn organized_from(&self, draft: &Draft) -> Result<Layout, String> {
        let panel = self.organizer.as_ref().unwrap();
        let scope = self.scope();
        let mut targets = BTreeMap::new();
        let order = match panel.mode {
            Mode::Name => Order::Name,
            Mode::Color if panel.decoding.is_some() => {
                return Err("Reading icon colors…".into());
            }
            Mode::Color => Order::Color(&panel.colors),
            Mode::Category => {
                if panel.choices.is_none() {
                    return Err("Cannot read saved categories. Your file was kept.".into());
                }
                for id in organize::candidates(draft, scope) {
                    let (category, _) = self.category(id);
                    if !category.is_empty() {
                        let list = self
                            .target_list(category)
                            .ok_or_else(|| format!("Choose a destination for {category}"))?;
                        targets.insert(id, list);
                    }
                }
                Order::Category(&targets)
            }
        };
        organize::propose(draft, scope, order).map_err(|e| self.refusal(e))
    }

    fn commit_organization(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        if self.organizer.as_ref().unwrap().editing.is_some() {
            return;
        }
        let panel = self.organizer.as_ref().unwrap();
        if panel.mode == Mode::Category && panel.new_folders {
            let Ok(groups) = self.new_folders() else {
                return;
            };
            if let Err(error) = self.draft.create_folders(&groups) {
                self.organizer.as_mut().unwrap().message = self.explain(error);
                cx.notify();
                return;
            }
            self.clear(w, cx);
            self.sync_slots(cx);
            self.jump(self.active, w, cx);
            self.status = match groups.len() {
                1 => "1 new folder · ⌘Z to undo".into(),
                n => format!("{n} new folders · ⌘Z to undo"),
            };
            return;
        }
        let Ok(next) = self.organized() else { return };
        // Organized pages come back without gaps, so compare after the draft settles them.
        let revision = self.draft.revision();
        if let Err(error) = self.draft.replace_layout(next) {
            self.organizer.as_mut().unwrap().message = self.explain(error);
            cx.notify();
            return;
        }
        if self.draft.revision() == revision {
            return;
        }
        self.clear(w, cx);
        self.sync_slots(cx);
        self.jump(self.active, w, cx);
        self.status = "Organized · ⌘Z to undo".into();
    }

    pub(super) fn organizer_panel(&self, cx: &mut Context<Self>) -> Div {
        let panel = self.organizer.as_ref().unwrap();
        let source = self.source();
        let mut apps = organize::candidates(source.as_deref().unwrap_or(&self.draft), self.scope());
        let category_mode = panel.mode == Mode::Category;
        let mut controls = row().w_full().gap_1().flex_none().flex_wrap();
        for (area, label) in [
            (Area::All, "All pages"),
            (Area::Page, "This page"),
            (Area::Selection, "Selection"),
        ] {
            if area == Area::Selection && self.selected.is_empty() {
                continue;
            }
            controls = controls.child(
                button(format!("scope-{label}"), label)
                    .when(panel.area == area, accent)
                    .aria_selected(panel.area == area)
                    .on_click(cx.listener(move |editor, _, _, cx| {
                        let panel = editor.organizer.as_mut().unwrap();
                        panel.area = area;
                        panel.editing = None;
                        panel.message.clear();
                        cx.notify();
                    })),
            );
        }
        if self.can_unpack() {
            controls = controls.child(
                button("unpack-folders", "Unpack folders")
                    .ml_2()
                    .when(panel.unpack, accent)
                    .aria_selected(panel.unpack)
                    .on_click(cx.listener(|editor, _, _, cx| {
                        let panel = editor.organizer.as_mut().unwrap();
                        panel.unpack = !panel.unpack;
                        panel.message.clear();
                        cx.notify();
                    })),
            );
        }
        // The orders stay together. In a narrow window they take a second line.
        let mut orders = row().gap_1().flex_none().ml_auto();
        for (mode, label) in [
            (Mode::Category, "Category"),
            (Mode::Name, "Name"),
            (Mode::Color, "Color"),
        ] {
            orders = orders.child(
                button(format!("order-{label}"), label)
                    .when(panel.mode == mode, accent)
                    .aria_selected(panel.mode == mode)
                    .on_click(cx.listener(move |editor, _, _, cx| editor.set_mode(mode, cx))),
            );
        }
        controls = controls.child(orders);

        let new_folders = category_mode && panel.new_folders;
        let groups = if new_folders {
            self.new_folders()
        } else {
            Ok(Vec::new())
        };
        // Apps that would go into a new folder, by its name.
        let folder_of: BTreeMap<_, _> = groups
            .iter()
            .flatten()
            .flat_map(|(ids, name)| ids.iter().map(move |&id| (id, name.as_str())))
            .collect();
        let preview = if new_folders {
            groups.clone().map(|_| Vec::new())
        } else {
            source
                .as_deref()
                .map_err(String::clone)
                .and_then(|draft| self.organized_from(draft))
                .and_then(|next| {
                    self.draft
                        .preview_layout(&next)
                        .map_err(|e| self.explain(e))
                })
        };
        let changes: BTreeMap<_, _> = preview
            .as_deref()
            .unwrap_or_default()
            .iter()
            .map(|c| (c.id, c))
            .collect();
        let mut list = div()
            .id("organizer-apps")
            .w_full()
            .flex_1()
            .min_h_0()
            .overflow_y_scroll();
        if category_mode {
            let mut choice = row()
                .w_full()
                .min_h(px(42.))
                .gap_1()
                .flex_wrap()
                .child("Into");
            for (on, label) in [(false, "Pages"), (true, "New folders")] {
                choice = choice.child(
                    button(format!("destination-{label}"), label)
                        .when(new_folders == on, accent)
                        .aria_selected(new_folders == on)
                        .on_click(
                            cx.listener(move |editor, _, _, cx| editor.set_new_folders(on, cx)),
                        ),
                );
            }
            let asked = self.lookup_ids().len();
            if asked > 0 {
                let label = if panel.lookup.is_some() {
                    "Asking the App Store…"
                } else {
                    "Get App Store categories"
                };
                // The count is never cut off: in a narrow window the pair takes its own line.
                let lookup = row()
                    .gap_2()
                    .flex_none()
                    .ml_auto()
                    .child(
                        button("lookup-categories", label)
                            .on_click(cx.listener(|editor, _, _, cx| editor.lookup_categories(cx))),
                    )
                    .child(div().text_size(px(11.)).child(format!(
                        "Sends {asked} app identifier{} to Apple",
                        if asked == 1 { "" } else { "s" }
                    )));
                choice = choice.child(lookup);
            }
            list = list.child(choice);
            let mut groups = BTreeMap::new();
            for &id in &apps {
                let (category, _) = self.category(id);
                if !category.is_empty() {
                    *groups.entry(category).or_insert(0) += 1;
                }
            }
            for (i, (category, count)) in groups.into_iter().enumerate() {
                let to = self.target_list(category);
                let destination = match (new_folders, count) {
                    (true, 1) => "Stays where it is".into(),
                    (true, n) => format!("New folder with {n} apps"),
                    (false, _) => {
                        to.map_or_else(|| "Choose a destination".into(), |l| self.title(l))
                    }
                };
                let mut group = row()
                    .w_full()
                    .h(px(42.))
                    .gap_2()
                    .child(
                        div()
                            .min_w_0()
                            .flex_1()
                            .truncate()
                            .font_weight(FontWeight::SEMIBOLD)
                            .child(format!("{category} · {count}")),
                    )
                    .child(
                        div()
                            .min_w_0()
                            .max_w(px(210.))
                            .truncate()
                            .child(destination),
                    );
                if new_folders {
                    list = list.child(group);
                    continue;
                }
                let mut matching = self.draft.layout().keys().copied().filter(
                    |list| matches!(*list, List::Folder(id, 0) if self.name(id) == category),
                );
                if let Some(folder) = matching.next()
                    && matching.next().is_none()
                    && to != Some(folder)
                {
                    let name = category.to_owned();
                    group = group.child(
                        button(format!("group-{i}-folder"), "Use folder")
                            .aria_label(format!("Move group to the {category} folder"))
                            .on_click(cx.listener(move |editor, _, _, cx| {
                                editor.set_target(&name, folder, cx)
                            })),
                    );
                }
                for (forward, label) in [(false, "Previous"), (true, "Next")] {
                    let group_name = category.to_owned();
                    group = group.child(
                        button(format!("group-{i}-{label}"), label)
                            .aria_label(format!("{label} destination for {category}"))
                            .on_click(cx.listener(move |editor, _, _, cx| {
                                editor.cycle_target(&group_name, forward, cx)
                            })),
                    );
                }
                list = list.child(group);
            }
            apps.sort_by_key(|&id| self.category(id).0.is_empty());
        }
        let summary = if !panel.message.is_empty() {
            panel.message.clone()
        } else if let Some((id, input)) = &panel.editing {
            format!("{} · {input}│   ↩ saves · Esc cancels", self.name(*id))
        } else if let Err(message) = &preview {
            message.clone()
        } else if new_folders {
            let made = groups.as_ref().map_or(0, Vec::len);
            format!(
                "{made} new folder{} · {} apps",
                if made == 1 { "" } else { "s" },
                folder_of.len()
            )
        } else if changes.is_empty() {
            "Nothing to move".into()
        } else {
            let moving = apps.iter().filter(|id| changes.contains_key(id)).count();
            format!("{moving} of {} apps move", apps.len())
        };
        for (i, id) in apps.into_iter().enumerate() {
            let name = self.name(id);
            let route = if let Some(folder) = folder_of.get(&id) {
                format!(
                    "{} → New folder {folder}",
                    self.location(locate(&self.draft, id))
                )
            } else if let Some(change) = changes.get(&id) {
                format!(
                    "{} → {}",
                    self.location(change.from),
                    self.location(change.to)
                )
            } else {
                self.location(locate(&self.draft, id))
            };
            let mut item = row()
                .w_full()
                .h(px(50.))
                .gap_2()
                .border_t_1()
                .border_color(rgba(crate::board::LINE))
                .child(picture(name, self.icons.get(&id), 32.))
                .child(
                    div()
                        .w(px(145.))
                        .truncate()
                        .font_weight(FontWeight::SEMIBOLD)
                        .child(name.to_owned()),
                )
                .child(div().flex_1().min_w_0().truncate().child(route));
            if category_mode {
                let (category, source) = self.category(id);
                let label = if category.is_empty() {
                    "Uncategorized"
                } else {
                    category
                };
                item = item.child(
                    div()
                        .w(px(154.))
                        .flex()
                        .flex_col()
                        .items_end()
                        .overflow_hidden()
                        .child(
                            button(format!("category-{i}"), label)
                                .aria_label(format!("Edit {name}, {label}, {source}"))
                                .when(panel.choices.is_some(), |b| {
                                    b.on_click(cx.listener(move |editor, _, w, cx| {
                                        let panel = editor.organizer.as_mut().unwrap();
                                        panel.editing = Some((id, String::new()));
                                        panel.message.clear();
                                        w.focus(&editor.review_focus, cx);
                                        cx.notify();
                                    }))
                                }),
                        )
                        .when(source != label, |el| {
                            el.child(div().text_size(px(11.)).child(source))
                        }),
                );
            } else if panel.mode == Mode::Color && !panel.colors.contains_key(&id) {
                item = item.child("No artwork");
            }
            list = list.child(item);
        }
        div()
            .w_full()
            .max_w(px(920.))
            .min_h_0()
            .flex_1()
            .flex()
            .flex_col()
            .p_4()
            .gap_2()
            .child(controls)
            .child(list)
            .child(
                row()
                    .w_full()
                    .gap_2()
                    .flex_none()
                    .min_h(px(46.))
                    .child(div().flex_1().min_w_0().child(summary))
                    .when(
                        (!changes.is_empty() || !folder_of.is_empty()) && panel.editing.is_none(),
                        |el| {
                            el.child(
                                accent(button("organize-commit", "Add to draft  ⌘↩")).on_click(
                                    cx.listener(|editor, _, w, cx| {
                                        editor.commit_organization(w, cx)
                                    }),
                                ),
                            )
                        },
                    ),
            )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use gpui::TestAppContext;

    #[test]
    fn color_preview_uses_loaded_pixels_and_stays_fixed_as_art_arrives() {
        let mut app = TestAppContext::single();
        let (editor, cx) = app.add_window_view(Editor::new);
        cx.simulate_keystrokes("8 cmd-o");
        let page = List::Page(7);
        let before = editor.read_with(cx, |e, _| e.draft.layout()[&page].clone());
        editor.update(cx, |e, cx| {
            e.organizer.as_mut().unwrap().area = Area::Page;
            for (id, fill) in [(before[0], "blue"), (before[2], "red")] {
                e.icons.insert(id, art::svg(&format!(
                    r#"<svg xmlns="http://www.w3.org/2000/svg" width="8" height="8"><rect width="8" height="8" fill="{fill}"/></svg>"#
                )));
            }
            e.set_mode(Mode::Color, cx);
        });
        cx.run_until_parked();
        let mut expected = before.clone();
        expected.swap(0, 2);
        editor.update(cx, |e, _| {
            e.icons.insert(before[1], art::icon("Music"));
            let sorted = &e.organized().unwrap()[&page];
            assert!(
                sorted
                    .iter()
                    .filter(|id| !id.is_gap())
                    .eq(expected.iter().filter(|id| !id.is_gap()))
            );
            assert!(e.draft.preview().is_empty());
        });
        cx.simulate_keystrokes("cmd-enter");
        editor.read_with(cx, |e, _| assert_eq!(e.draft.layout()[&page], expected));
        cx.simulate_keystrokes("cmd-z");
        editor.read_with(cx, |e, _| assert_eq!(e.draft.layout()[&page], before));
    }

    #[test]
    fn hue_order_ignores_transparency_and_places_neutrals_last() {
        let keys = [
            [0, 0, 255, 255],
            [0, 255, 0, 255],
            [255, 0, 0, 255],
            [90, 90, 90, 255],
        ]
        .map(|pixel| color_key(&pixel).unwrap());
        assert!(keys.windows(2).all(|pair| pair[0] < pair[1]));
        assert_eq!(color_key(&[255, 0, 0, 0]), None);
    }

    #[cfg(debug_assertions)]
    #[test]
    fn grouping_previews_full_pages_and_keeps_corrections_separate_from_undo() {
        let mut app = TestAppContext::single();
        let (editor, cx) = app.add_window_view(Editor::new);
        cx.simulate_resize(size(px(610.), px(650.)));
        let click = |cx: &mut gpui::VisualTestContext, id: &'static str| {
            cx.run_until_parked();
            cx.update(|w, app| w.draw(app).clear(app));
            let bounds = cx
                .debug_bounds(id)
                .unwrap_or_else(|| panic!("missing {id}"));
            cx.simulate_click(bounds.center(), Default::default());
        };
        click(cx, "organize");
        click(cx, "group-0-Previous");
        editor.read_with(cx, |e, _| {
            assert!(e.organized().unwrap_err().contains("Page 4 is full"));
            assert!(e.draft.preview().is_empty());
        });
        click(cx, "group-0-Next");
        click(cx, "group-0-folder");
        editor.read_with(cx, |e, _| {
            let folder = e.target_list("Business").unwrap();
            assert!(matches!(folder, List::Folder(..)));
            assert_eq!(e.organized().unwrap()[&folder].len(), 5);
        });
        click(cx, "category-0");
        cx.simulate_input("Personal");
        cx.simulate_keystrokes("enter escape cmd-o");
        editor.read_with(cx, |e, _| {
            let photos = e.draft.layout()[&List::Page(0)][9];
            assert_eq!(e.category(photos), ("Personal", "Your choice"));
            assert!(e.organized().unwrap_err().contains("Personal"));
        });
        click(cx, "group-2-Next");
        click(cx, "group-2-Next");
        click(cx, "organize-commit");
        editor.read_with(cx, |e, _| {
            assert!(e.organizer.is_none());
            assert_eq!(e.draft.preview().len(), 6);
        });
        cx.simulate_keystrokes("cmd-z cmd-o");
        editor.read_with(cx, |e, _| {
            assert!(e.draft.preview().is_empty());
            assert_eq!(
                e.category(e.draft.layout()[&List::Page(0)][9]).1,
                "Your choice"
            );
        });
    }

    #[cfg(debug_assertions)]
    #[test]
    fn new_folders_preview_counts_then_commit_as_one_undo() {
        let mut app = TestAppContext::single();
        let (editor, cx) = app.add_window_view(Editor::new);
        let original = editor.read_with(cx, |e, _| e.draft.layout().clone());
        cx.simulate_keystrokes("cmd-o");
        cx.run_until_parked();
        cx.update(|w, app| w.draw(app).clear(app));
        let bounds = cx.debug_bounds("destination-New folders").unwrap();
        cx.simulate_click(bounds.center(), Default::default());
        editor.read_with(cx, |e, _| {
            let groups = e.new_folders().unwrap();
            let summary: Vec<_> = groups
                .iter()
                .map(|(ids, n)| (n.as_str(), ids.len()))
                .collect();
            assert_eq!(summary, [("Business", 3), ("Entertainment", 3)]);
            assert!(e.draft.folder_edits().is_empty());
        });
        cx.simulate_keystrokes("cmd-enter");
        editor.read_with(cx, |e, _| {
            assert!(e.organizer.is_none());
            assert_eq!(e.status, "2 new folders · ⌘Z to undo");
            assert_eq!(
                e.folder_lines(),
                [
                    "New folder Business with 3 apps",
                    "New folder Entertainment with 3 apps"
                ]
            );
        });
        cx.simulate_keystrokes("cmd-z");
        editor.read_with(cx, |e, _| {
            assert_eq!(e.draft.layout(), &original);
            assert!(e.draft.folder_edits().is_empty());
        });
    }

    #[cfg(debug_assertions)]
    #[test]
    fn unpack_toggle_shows_for_page_sorts_and_commits_as_one_undo() {
        let mut app = TestAppContext::single();
        let (editor, cx) = app.add_window_view(Editor::new);
        let original = editor.read_with(cx, |e, _| e.draft.layout().clone());
        let toggle = |cx: &mut gpui::VisualTestContext| {
            cx.run_until_parked();
            cx.update(|w, app| w.draw(app).clear(app));
            cx.debug_bounds("unpack-folders")
        };
        editor.update(cx, |e, _| e.selected.push(original[&List::Page(7)][0]));
        cx.simulate_keystrokes("cmd-o");
        assert!(toggle(cx).is_none());
        editor.update(cx, |e, cx| e.set_mode(Mode::Name, cx));
        assert!(toggle(cx).is_none());
        editor.update(cx, |e, cx| {
            e.organizer.as_mut().unwrap().area = Area::All;
            cx.notify();
        });
        let bounds = toggle(cx).unwrap();
        editor.update(cx, |e, cx| e.set_mode(Mode::Category, cx));
        assert!(toggle(cx).is_none());
        editor.update(cx, |e, cx| e.set_mode(Mode::Name, cx));
        let packed = editor.read_with(cx, |e, _| e.organized().unwrap());
        cx.simulate_click(bounds.center(), Default::default());
        editor.read_with(cx, |e, _| {
            assert!(e.organizer.as_ref().unwrap().unpack);
            assert_ne!(e.organized().unwrap(), packed);
            assert_eq!(e.draft.layout(), &original);
        });
        cx.simulate_keystrokes("cmd-enter");
        editor.read_with(cx, |e, _| {
            assert!(e.organizer.is_none());
            assert_eq!(
                e.folder_lines(),
                [
                    "Removed folder Design",
                    "Removed folder Business",
                    "Removed folder Entertainment"
                ]
            );
            assert_eq!(e.status, "Organized · ⌘Z to undo");
        });
        cx.simulate_keystrokes("cmd-z");
        editor.read_with(cx, |e, _| {
            assert_eq!(e.draft.layout(), &original);
            assert!(e.draft.folder_edits().is_empty());
        });
        cx.simulate_keystrokes("cmd-z");
        editor.read_with(cx, |e, _| assert_eq!(e.status, "Nothing to undo"));

        // This page: the Design folder leaves page 3 only.
        cx.simulate_keystrokes("3 cmd-o");
        editor.update(cx, |e, cx| {
            e.organizer.as_mut().unwrap().area = Area::Page;
            e.set_mode(Mode::Name, cx);
        });
        let bounds = toggle(cx).unwrap();
        cx.simulate_click(bounds.center(), Default::default());
        cx.simulate_keystrokes("cmd-enter");
        editor.read_with(cx, |e, _| {
            assert_eq!(e.folder_lines(), ["Removed folder Design"]);
        });

        // A full page has no cell for a folder's second app.
        cx.simulate_keystrokes("4");
        editor.update(cx, |e, cx| {
            let full = List::Page(3);
            let apps = [e.draft.layout()[&full][0], e.draft.layout()[&full][1]];
            e.draft.create_folder(&apps, "Hikes").unwrap();
            let lantern = e.draft.layout()[&List::Page(7)][0];
            let second = Position {
                list: full,
                index: 1,
            };
            e.draft.move_item(lantern, second).unwrap();
            e.sync_slots(cx);
        });
        cx.simulate_keystrokes("cmd-o");
        editor.update(cx, |e, cx| {
            e.organizer.as_mut().unwrap().area = Area::Page;
            e.set_mode(Mode::Name, cx);
        });
        let bounds = toggle(cx).unwrap();
        assert!(cx.debug_bounds("organize-commit").is_some());
        cx.simulate_click(bounds.center(), Default::default());
        assert!(toggle(cx).is_some());
        assert!(cx.debug_bounds("organize-commit").is_none());
        let revision = editor.read_with(cx, |e, _| {
            assert_eq!(e.organized().unwrap_err(), "Page 4 is full.");
            e.draft.revision()
        });
        cx.simulate_keystrokes("cmd-enter");
        editor.read_with(cx, |e, _| {
            assert!(e.organizer.is_some());
            assert_eq!(e.draft.revision(), revision);
        });
    }

    #[cfg(debug_assertions)]
    #[test]
    fn app_store_categories_rank_below_choices_and_the_button_counts_what_it_would_send() {
        let mut app = TestAppContext::single();
        let (editor, cx) = app.add_window_view(Editor::new);
        let button = |cx: &mut gpui::VisualTestContext| {
            cx.run_until_parked();
            cx.update(|w, app| w.draw(app).clear(app));
            cx.debug_bounds("lookup-categories")
        };
        let write = |e: &Editor, file: &str, entries: &[(&str, &str)]| {
            let entries = entries
                .iter()
                .map(|&(id, text)| (id.to_owned(), Value::from(text)));
            let path = e.data_dir().join(file);
            crate::storage::save(&path, &Value::Dictionary(entries.collect()), true).unwrap();
        };
        let named = |e: &Editor, label: &str| {
            let mut ids = e.draft.layout().values().flatten().copied();
            ids.find(|&id| e.name(id) == label).unwrap()
        };

        // The demo never asks. A cached answer still ranks between a choice and an example.
        editor.update(cx, |e, _| {
            let genres = [
                ("example.files", "Productivity"),
                ("example.messages", "Social Networking"),
                ("example.mail", "Productivity"),
                ("example.focus", ""),
            ];
            write(e, "genres.plist", &genres);
            let choices = [("example.messages", "Family"), ("example.mail", "")];
            write(e, "categories.plist", &choices);
        });
        cx.simulate_keystrokes("cmd-o");
        assert!(button(cx).is_none());
        editor.read_with(cx, |e, _| {
            let category = |label| e.category(named(e, label));
            assert_eq!(category("Files"), ("Productivity", "App Store"));
            assert_eq!(category("Messages"), ("Family", "Your choice"));
            assert_eq!(category("Mail"), ("", "Your choice"));
            assert_eq!(category("Focus"), ("Business", "Example"));
            assert_eq!(category("Books"), ("Entertainment", "Example"));
            assert_eq!(category("Studio"), ("", "Uncategorized"));
            assert!(e.lookup_ids().is_empty());
            // The demo has destinations, so it starts on pages.
            assert!(!e.organizer.as_ref().unwrap().new_folders);
        });

        // A phone has no examples, and its own files. It has no destinations either, so it
        // starts on new folders.
        cx.simulate_keystrokes("escape 8");
        editor.update(cx, |e, _| e.connection.connect_fixture());
        cx.simulate_keystrokes("cmd-o");
        editor.read_with(cx, |e, _| {
            assert!(e.organizer.as_ref().unwrap().new_folders)
        });
        editor.update(cx, |e, cx| {
            e.organizer.as_mut().unwrap().area = Area::Page;
            cx.notify();
        });
        assert!(button(cx).is_some());
        editor.update(cx, |e, cx| {
            assert_eq!(e.category(named(e, "Files")), ("", "Uncategorized"));
            let ids = e.lookup_ids();
            assert_eq!(ids.len(), 8);
            assert!(ids.is_sorted());
            assert!(ids.contains(&"example.orbit".to_owned()));
            e.set_mode(Mode::Name, cx);
        });
        assert!(button(cx).is_none());

        // The same app in the dock and on a page is asked once.
        cx.simulate_keystrokes("escape");
        editor.update(cx, |e, _| {
            e.selected = vec![
                e.draft.layout()[&List::Dock][1],
                e.draft.layout()[&List::Page(0)][2],
            ];
        });
        cx.simulate_keystrokes("cmd-o");
        editor.read_with(cx, |e, _| assert_eq!(e.lookup_ids(), ["example.maps"]));

        // A choice or a cached answer, even an empty one, is not asked again.
        cx.simulate_keystrokes("escape");
        editor.update(cx, |e, _| {
            e.selected.clear();
            write(e, "categories.plist", &[("example.orbit", "")]);
            let genres = [("example.stars", "Reference"), ("example.moon", "")];
            write(e, "genres.plist", &genres);
        });
        cx.simulate_keystrokes("cmd-o");
        editor.update(cx, |e, cx| {
            e.organizer.as_mut().unwrap().area = Area::Page;
            cx.notify();
        });
        assert!(button(cx).is_some());
        editor.read_with(cx, |e, _| {
            assert_eq!(e.lookup_ids().len(), 5);
            assert_eq!(e.category(named(e, "Stars")), ("Reference", "App Store"));
            assert_eq!(e.category(named(e, "Moon")), ("", "Uncategorized"));
        });
        cx.simulate_keystrokes("escape");
        editor.update(cx, |e, _| {
            let rest = ["constellations", "telescope", "solar", "sky", "lantern"];
            let genres: Vec<_> = rest.map(|app| format!("example.{app}")).into();
            let mut genres: Vec<_> = genres.iter().map(|id| (id.as_str(), "")).collect();
            genres.push(("example.stars", "Reference"));
            genres.push(("example.moon", ""));
            write(e, "genres.plist", &genres);
        });
        cx.simulate_keystrokes("cmd-o");
        editor.update(cx, |e, cx| {
            e.organizer.as_mut().unwrap().area = Area::Page;
            cx.notify();
        });
        assert!(button(cx).is_none());
        editor.read_with(cx, |e, _| assert!(e.lookup_ids().is_empty()));
    }

    #[test]
    fn an_unreadable_genre_cache_is_empty_and_never_fails_the_sheet() {
        let mut app = TestAppContext::single();
        let (editor, cx) = app.add_window_view(Editor::new);
        editor.update(cx, |e, _| {
            std::fs::create_dir_all(e.data_dir()).unwrap();
            std::fs::write(e.data_dir().join("genres.plist"), "not a plist").unwrap();
        });
        cx.simulate_keystrokes("cmd-o");
        editor.read_with(cx, |e, _| {
            let files = e.draft.layout()[&List::Page(1)][8];
            assert_eq!(e.category(files), ("Business", "Example"));
            assert!(e.organized().is_ok());
        });
    }

    #[test]
    fn demo_groups_can_be_saved_and_a_single_undo_restores_the_original() {
        let mut app = TestAppContext::single();
        let (editor, cx) = app.add_window_view(Editor::new);
        cx.simulate_keystrokes("cmd-o");
        editor.read_with(cx, |e, _| {
            let files = e.draft.layout()[&List::Page(1)][8];
            assert_eq!(e.category(files), ("Business", "Example"));
        });
        cx.simulate_keystrokes("cmd-enter");
        editor.read_with(cx, |e, _| {
            assert_eq!(e.draft.preview().len(), 6);
            assert!(e.organizer.is_none());
            assert_eq!(e.status, "Organized · ⌘Z to undo");
        });
        cx.simulate_keystrokes("cmd-p cmd-s");
        cx.simulate_input("Work");
        cx.simulate_keystrokes("enter escape cmd-z");
        editor.read_with(cx, |e, _| {
            assert!(e.draft.preview().is_empty());
            assert!(e.data_dir().join("profiles/Work.plist").is_file());
        });
    }
}
