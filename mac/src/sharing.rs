//! The MCP sheet. Only a development build has a draft to share: the sample.
use super::*;
use board::{accent, button, row};
use gpui::{ClickEvent, Div, FontWeight, Role, div};

impl Editor {
    // The sheets only a development build has: the rehearsal and MCP sharing.
    pub(super) fn development_sheet(
        &mut self,
        cx: &mut Context<Self>,
    ) -> Option<(&'static str, Div)> {
        if let Some(trial) = &self.rehearsal {
            Some(("Apply and Restore · Simulation", trial.panel(cx)))
        } else if self.sharing {
            Some(("MCP server", self.sharing_panel(cx)))
        } else {
            None
        }
    }

    pub(super) fn sharing_label(&self) -> &'static str {
        match &self.share {
            None => "MCP server",
            Some(_) if self.pending.is_some() => "MCP review",
            Some(share) if share.last_read.is_some() => "MCP shared",
            Some(_) => "MCP ready",
        }
    }

    pub(super) fn open_sharing(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        if self.profiles.is_some() || self.organizer.is_some() || cx.has_active_drag() {
            return;
        }
        self.clear(w, cx);
        self.sharing = true;
        w.focus(&self.review_focus, cx);
    }

    fn test_server(&mut self, cx: &mut Context<Self>) {
        const TESTING: &str = "Testing the local MCP server…";
        if self.status == TESTING {
            return;
        }
        self.status = TESTING.into();
        cx.notify();
        cx.spawn(async move |this, cx| {
            let result = cx.background_executor().spawn(async { mcp::check_server() }).await;
            let _ = this.update(cx, |editor, cx| {
                if editor.sharing && editor.status == TESTING {
                    editor.status = match result {
                        Ok(true) => "Test passed · The server started and listed read_draft and propose_moves.",
                        Ok(false) => "Test failed · The server did not return both Homefolio tools.",
                        Err(_) => "Test failed · Could not run the bundled MCP server. Rebuild and reopen Homefolio.",
                    }.into();
                    cx.notify();
                }
            });
        }).detach();
    }

    pub(super) fn sharing_key(
        &mut self,
        event: &KeyDownEvent,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let key = &event.keystroke;
        match key.key.as_str() {
            "escape" => self.close_panel(w, cx),
            "tab" if key.modifiers.shift => w.focus_prev(cx),
            "tab" => w.focus_next(cx),
            "enter" if key.modifiers.platform && !event.is_held => self.accept_proposal(w, cx),
            "up" | "down" => self.scroll_review(key.key == "down", cx),
            _ => return,
        }
        w.prevent_default();
        cx.stop_propagation();
        cx.notify();
    }

    pub(super) fn sharing_panel(&mut self, cx: &mut Context<Self>) -> Div {
        let body = div()
            .w_full()
            .max_w(px(840.))
            .flex()
            .flex_col()
            .flex_1()
            .min_h_0()
            .p_5()
            .gap_3()
            .when(!self.status.is_empty(), |el| {
                el.child(
                    div()
                        .id("share-status")
                        .role(Role::Status)
                        .aria_label(self.status.clone())
                        .child(self.status.clone()),
                )
            });
        let heading = div().text_size(px(17.)).font_weight(FontWeight::SEMIBOLD);
        let test = button("test-server", "Test server")
            .on_click(cx.listener(|this, _, _, cx| this.test_server(cx)));
        if self.connection.busy() || self.connection.live() {
            return body
                .child(heading.child("Your iPhone layout stays private"))
                .child("Only the offline sample can be shared. Open it in a separate window, then choose Share sample draft. Your current draft stays open.")
                .child("Test server checks the connection without sharing a draft.")
                .child(row().gap_2().child(
                    accent(button("open-sample", "Open offline sample")).on_click(
                        cx.listener(|_, event: &ClickEvent, _, cx| {
                            if event.click_count() <= 1 {
                                open_editor(cx, Editor::open_sharing);
                            }
                        }),
                    ),
                ).child(test));
        }
        let Some(share) = &self.share else {
            return body
                .child(heading.child("Sharing is off"))
                .child("Your MCP client starts the server on demand. Choose Test server to check both tools without sharing your draft.")
                .child("While sharing is on, any local client under your Mac account can read this sample draft’s app and folder names, placement IDs and positions, including later edits.")
                .child("A client may forward the shared data to a model provider.")
                .child("You decide which proposals to accept. Clients cannot change the draft or write to an iPhone.")
                .child(row().gap_2().child(
                    accent(button("share-start", "Share sample draft")).on_click(
                        cx.listener(|this, event: &ClickEvent, w, cx| {
                            if event.click_count() <= 1 {
                                this.start_sharing(cx);
                                w.focus(&this.review_focus, cx);
                                cx.notify();
                            }
                        }),
                    ),
                ).child(test));
        };
        let body = body.child(
            row()
                .justify_between()
                .child(heading.child("Sharing is on"))
                .child(
                    button("share-revoke", "Revoke access").on_click(cx.listener(
                        |this, _, w, cx| {
                            this.revoke();
                            this.review = false;
                            this.status = "Access revoked. Your draft is unchanged.".into();
                            w.focus(&this.review_focus, cx);
                            cx.notify();
                        },
                    )),
                ),
        );
        let Some(pending) = &self.pending else {
            let activity = match share.last_read {
                Some(rev) => format!("Last client read · Draft revision {rev}"),
                None => "Ready · Waiting for a client to call read_draft".into(),
            };
            return body
                .child(div().id("mcp-activity").role(Role::Status).aria_label(activity.clone()).child(activity))
                .child("Sharing stays on when you return to the layout. Press ⌘K to review a proposal or revoke access.")
                .child(row().child(test));
        };
        let changes = pending.changes().to_vec();
        // ponytail: targets are read against the current draft, exact unless the proposal moves a widget. Task 6 moves MCP to cell numbers.
        let layout = self.draft.layout().clone();
        body.child("Review all proposed changes, including items shifted by other moves.")
            .child(self.details(&changes, &layout, &layout, cx))
            .child(
                row()
                    .gap_2()
                    .child(
                        div()
                            .flex_1()
                            .child("Sharing stays on. ⌘Z undoes the edit."),
                    )
                    .child(button("share-dismiss", "Dismiss").on_click(cx.listener(
                        |this, _, w, cx| {
                            this.pending = None;
                            this.review = false;
                            this.status = "Proposal dismissed. Your draft is unchanged.".into();
                            w.focus(&this.review_focus, cx);
                            cx.notify();
                        },
                    )))
                    .child(
                        accent(button("share-accept", "Accept into draft  ⌘↩"))
                            .aria_keyshortcuts("Meta+Enter")
                            .on_click(cx.listener(|this, _, w, cx| this.accept_proposal(w, cx))),
                    ),
            )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use gpui::{KeyUpEvent, Keystroke, PlatformInput, TestAppContext, VisualTestContext};

    fn draw(cx: &mut VisualTestContext) {
        cx.run_until_parked();
        cx.update(|window, app| window.draw(app).clear(app));
    }

    #[test]
    fn keyboard_opt_in_and_review_leave_draft_unchanged_until_acceptance() {
        let mut app = TestAppContext::single();
        let (editor, cx) = app.add_window_view(Editor::new);
        cx.simulate_keystrokes("cmd-k cmd-enter");
        draw(cx);
        editor.read_with(cx, |e, _| {
            assert!(e.sharing && e.share.is_none());
            assert_eq!(e.sharing_label(), "MCP server");
        });
        cx.simulate_keystrokes("tab");
        draw(cx);
        // GPUI activates focused buttons on key up. simulate_keystrokes sends key down.
        cx.simulate_keystrokes("enter");
        cx.update(|w, app| {
            w.dispatch_event(
                PlatformInput::KeyUp(KeyUpEvent {
                    keystroke: Keystroke::parse("enter").unwrap(),
                }),
                app,
            );
        });
        cx.simulate_keystrokes("escape");
        editor.update(cx, |e, cx| {
            assert!(!e.sharing && e.share.is_some());
            e.demo_proposal(cx);
            assert_eq!(e.sharing_label(), "MCP review");
        });
        cx.simulate_keystrokes("cmd-k");
        draw(cx);
        let changes = editor.read_with(cx, |e, _| {
            assert!(e.draft.preview().is_empty());
            let changes = e.pending.as_ref().unwrap().changes();
            assert_eq!(changes.len(), 6);
            changes.to_vec()
        });
        // A short window makes even the small demo proposal scroll.
        cx.simulate_resize(size(px(610.), px(500.)));
        draw(cx);
        cx.simulate_keystrokes("down");
        draw(cx);
        assert!(editor.read_with(cx, |e, _| e.review && e.review_scroll.offset().y < px(0.)));
        cx.simulate_keystrokes("up");
        draw(cx);
        assert!(editor.read_with(cx, |e, _| e.review_scroll.offset().y == px(0.)));
        cx.simulate_keystrokes("cmd-enter");
        editor.read_with(cx, |e, _| {
            assert!(!e.sharing && e.pending.is_none());
            assert_eq!(e.draft.preview(), changes);
        });
        cx.simulate_keystrokes("cmd-z");
        assert!(editor.read_with(cx, |e, _| e.draft.preview().is_empty()));
    }

    #[cfg(debug_assertions)]
    #[test]
    fn inspect_dismiss_and_revoke_at_minimum_size() {
        let mut app = TestAppContext::single();
        let (editor, cx) = app.add_window_view(Editor::new);
        cx.simulate_resize(size(px(610.), px(650.)));
        let click = |cx: &mut VisualTestContext, id: &'static str| {
            draw(cx);
            let target = cx
                .debug_bounds(id)
                .unwrap_or_else(|| panic!("missing {id}"));
            assert!(
                target.right() <= px(610.) && target.bottom() <= px(650.),
                "{id}"
            );
            cx.simulate_click(target.center(), Default::default());
        };
        // The toolbar shows sharing only while it is on.
        draw(cx);
        assert!(cx.debug_bounds("sharing").is_none());
        cx.simulate_keystrokes("cmd-k");
        draw(cx);
        assert!(cx.debug_bounds("test-server").is_some());
        click(cx, "share-start");
        // Its tool fits the smallest window and reopens this sheet.
        cx.simulate_keystrokes("escape");
        draw(cx);
        assert!(cx.debug_bounds("shelf").unwrap().right() <= px(610.));
        click(cx, "sharing");
        assert!(editor.read_with(cx, |e, _| e.sharing));
        editor.update(cx, |e, cx| e.demo_proposal(cx));
        draw(cx);
        assert!(cx.debug_bounds("change-5").is_some());
        let list = cx.debug_bounds("changes").unwrap();
        assert!(list.bottom() <= cx.debug_bounds("share-accept").unwrap().top());
        click(cx, "share-dismiss");
        editor.update(cx, |e, cx| {
            assert!(e.share.is_some() && e.pending.is_none());
            assert!(e.draft.preview().is_empty());
            e.demo_proposal(cx);
        });
        click(cx, "share-revoke");
        draw(cx);
        assert!(cx.debug_bounds("sharing").is_none());
        cx.simulate_keystrokes("cmd-enter");
        editor.read_with(cx, |e, _| {
            assert!(e.share.is_none() && e.pending.is_none());
            assert!(e.draft.preview().is_empty());
        });
    }
}
