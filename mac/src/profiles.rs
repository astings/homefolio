mod files;
#[cfg(test)]
mod tests;

use super::*;
use board::{accent, button, picture, row};
use gpui::{Div, FontWeight, Role, div, rgb};
use homefolio::{Folders, Layout};
use std::fs;

struct Profile {
    name: String,
    // The saved layout and the folders it creates or renames.
    layout: Result<(Layout, Folders), String>,
}

#[derive(Clone, Copy)]
enum Action {
    Save,
    Rename(usize),
    Duplicate(usize),
    Open(usize),
}

pub(super) struct Profiles {
    entries: Vec<Profile>,
    submit: FocusHandle,
    action: Option<Action>,
    input: String,
    notice: String,
}

impl Editor {
    pub(super) fn open_profiles(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        let (entries, notice) = match files::load(&self.data_dir(), &self.draft) {
            Ok(entries) => (entries, String::new()),
            Err(error) => (Vec::new(), error),
        };
        self.profiles = Some(Profiles {
            entries,
            submit: cx.focus_handle().tab_stop(true),
            action: None,
            input: String::new(),
            notice,
        });
        w.focus(&self.review_focus, cx);
        cx.notify();
    }

    fn edit_profile(&mut self, action: Option<Action>, w: &mut Window, cx: &mut Context<Self>) {
        let panel = self.profiles.as_mut().unwrap();
        panel.action = action;
        panel.input = match action {
            Some(Action::Rename(i)) => panel.entries[i].name.clone(),
            Some(Action::Duplicate(i)) => format!("{} copy", panel.entries[i].name),
            _ => String::new(),
        };
        panel.notice.clear();
        w.focus(
            if action.is_some() {
                &panel.submit
            } else {
                &self.review_focus
            },
            cx,
        );
        cx.notify();
    }

    fn submit_profile(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        let dir = self.data_dir();
        let panel = self.profiles.as_mut().unwrap();
        let Some(action) = panel.action else { return };
        let name = panel.input.trim().to_owned();
        let result = match action {
            Action::Open(i) => {
                let entry = &panel.entries[i];
                let (layout, folders) = entry.layout.as_ref().unwrap();
                if self.draft.restore_folders(layout.clone(), folders).is_ok() {
                    let status = format!("Opened {} as a draft on this Mac", entry.name);
                    self.start(w, cx);
                    self.status = status;
                    return;
                }
                Err("Profile no longer matches this draft".into())
            }
            Action::Save => {
                let folders = self.draft.folders();
                files::save(
                    &dir,
                    &self.draft,
                    self.draft.layout(),
                    &folders,
                    &name,
                    None,
                )
            }
            Action::Rename(i) | Action::Duplicate(i) => {
                let entry = &panel.entries[i];
                let old = matches!(action, Action::Rename(_)).then_some(entry.name.as_str());
                let (layout, folders) = entry.layout.as_ref().unwrap();
                files::save(&dir, &self.draft, layout, folders, &name, old)
            }
        };
        match result {
            Ok(()) => {
                self.open_profiles(w, cx);
                let panel = self.profiles.as_mut().unwrap();
                if panel.notice.is_empty() {
                    panel.notice = format!("Saved {name} on this Mac");
                }
            }
            Err(error) => panel.notice = error,
        }
        cx.notify();
    }

    pub(super) fn profile_key(
        &mut self,
        event: &KeyDownEvent,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let key = &event.keystroke;
        let panel = self.profiles.as_mut().unwrap();
        match key.key.as_str() {
            "escape" if panel.action.is_some() => self.edit_profile(None, w, cx),
            "escape" => self.close_panel(w, cx),
            "tab" if key.modifiers.shift => w.focus_prev(cx),
            "tab" => w.focus_next(cx),
            "s" if key.modifiers.platform && panel.action.is_none() => {
                self.edit_profile(Some(Action::Save), w, cx)
            }
            "enter" if panel.submit.is_focused(w) => {
                if !event.is_held {
                    self.submit_profile(w, cx);
                }
            }
            _ if matches!(
                panel.action,
                Some(Action::Save | Action::Duplicate(_) | Action::Rename(_))
            ) =>
            {
                match key.key.as_str() {
                    "v" if key.modifiers.platform => {
                        if let Some(text) = cx.read_from_clipboard().and_then(|item| item.text()) {
                            panel.input = text;
                        }
                    }
                    "backspace" if key.modifiers.platform => panel.input.clear(),
                    _ if key.modifiers.platform || key.modifiers.control => return,
                    "backspace" => {
                        panel.input.pop();
                    }
                    "space" => panel.input.push(' '),
                    _ => {
                        let Some(text) = &key.key_char else { return };
                        panel.input.push_str(text);
                    }
                }
                panel.notice.clear();
                cx.notify();
            }
            _ => return,
        };
        w.prevent_default();
        cx.stop_propagation();
    }

    pub(super) fn profile_panel(&self, cx: &mut Context<Self>) -> Div {
        let panel = self.profiles.as_ref().unwrap();
        let mut body = div()
            .flex()
            .flex_col()
            .flex_1()
            .min_h_0()
            .w_full()
            .max_w(px(840.))
            .p_5()
            .gap_3();
        if !panel.notice.is_empty() {
            body = body.child(
                div()
                    .id("profile-status")
                    .role(Role::Status)
                    .child(panel.notice.clone()),
            );
        }
        if let Some(action) = panel.action {
            let label = match action {
                Action::Open(i) => {
                    let entry = &panel.entries[i];
                    let (layout, folders) = entry.layout.as_ref().unwrap();
                    let count = self.draft.preview_folders(layout, folders).unwrap().len();
                    body = body.child(format!(
                        "Open {} as a draft? {count} positions will change.",
                        entry.name
                    ));
                    if count > 0 && !self.draft.preview().is_empty() {
                        body = body.child("This replaces your edits. Undo will bring them back.");
                    }
                    if let Some(inventory) = files::inventory(self.draft.snapshot().source()) {
                        let offloaded: Vec<_> = inventory
                            .into_iter()
                            .filter_map(|(id, flag)| flag.then_some(id))
                            .collect();
                        if !offloaded.is_empty() {
                            body = body.child(
                                div()
                                    .id("profile-offloaded")
                                    .overflow_y_scroll()
                                    .child(format!(
                                        "Offloaded or placeholders · {}",
                                        offloaded.join(", ")
                                    )),
                            );
                        }
                    }
                    "Open draft"
                }
                Action::Save => {
                    body = body
                        .child("This saves the original layout, app list and draft on this Mac.");
                    "Save profile"
                }
                Action::Duplicate(_) => "Duplicate",
                Action::Rename(_) => "Rename",
            };
            if !matches!(action, Action::Open(_)) {
                body = body.child(
                    div()
                        .id("profile-name")
                        .role(Role::TextInput)
                        .aria_label("Profile name")
                        .aria_value(panel.input.clone())
                        .rounded_md()
                        .border_1()
                        .border_color(rgb(crate::board::ACCENT))
                        .p_3()
                        .truncate()
                        .child(if panel.input.is_empty() {
                            "Type a name…".into()
                        } else {
                            format!("{}│", panel.input)
                        }),
                );
            }
            return body.child(
                row()
                    .gap_2()
                    .child(
                        accent(button("profile-submit", label))
                            .track_focus(&panel.submit)
                            .on_click(cx.listener(|this, _, w, cx| this.submit_profile(w, cx))),
                    )
                    .child(
                        button("profile-cancel", "Cancel")
                            .on_click(cx.listener(|this, _, w, cx| this.edit_profile(None, w, cx))),
                    ),
            );
        }
        body = body.child(
            row()
                .justify_between()
                .child("Choose a local profile. Previews show page 1 and the dock.")
                .child(accent(button("profile-save", "Save draft…  ⌘S")).on_click(
                    cx.listener(|this, _, w, cx| this.edit_profile(Some(Action::Save), w, cx)),
                )),
        );
        if panel.entries.is_empty() {
            return body.child("No profiles yet. Save your current layout to get started.");
        }
        body.child(
            div()
                .id("profile-list")
                .flex()
                .flex_col()
                .flex_1()
                .min_h_0()
                .gap_2()
                .overflow_y_scroll()
                .children(panel.entries.iter().enumerate().map(|(i, entry)| {
                    let line = row().gap_2().flex_none();
                    let layout = match &entry.layout {
                        Ok((layout, _)) => layout,
                        Err(issue) => return line.child(format!("{} · {issue}", entry.name)),
                    };
                    let thumbnail =
                        div()
                            .flex()
                            .flex_col()
                            .gap_1()
                            .children([List::Page(0), List::Dock].map(|list| {
                                row().gap_1().children(
                                    layout[&list]
                                        .iter()
                                        .filter(|id| !id.is_gap())
                                        .take(4)
                                        .map(|id| picture(self.name(*id), self.icons.get(id), 20.)),
                                )
                            }));
                    line.child(
                        button(format!("profile-open-{i}"), "")
                            .aria_label(format!("Open {}", entry.name))
                            .flex_1()
                            .min_w_0()
                            .h(px(64.))
                            .justify_start()
                            .gap_3()
                            .child(thumbnail)
                            .child(
                                div()
                                    .truncate()
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .child(entry.name.clone()),
                            )
                            .on_click(cx.listener(move |this, _, w, cx| {
                                this.edit_profile(Some(Action::Open(i)), w, cx)
                            })),
                    )
                    .child(
                        button(format!("profile-rename-{i}"), "Rename…").on_click(cx.listener(
                            move |this, _, w, cx| this.edit_profile(Some(Action::Rename(i)), w, cx),
                        )),
                    )
                    .child(
                        button(format!("profile-duplicate-{i}"), "Duplicate…").on_click(
                            cx.listener(move |this, _, w, cx| {
                                this.edit_profile(Some(Action::Duplicate(i)), w, cx)
                            }),
                        ),
                    )
                })),
        )
    }
}
