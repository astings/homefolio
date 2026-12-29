# Streamlined Flow (UX1) Implementation Plan

> **For agentic workers:** Follow the owner's light process: one implementer per task, in order, then one whole-branch review. Each implementer writes the failing tests first, then the code, then runs the workspace checks and commits. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Take an edit to the iPhone in two actions and one sentence, with backups automatic and out of the way.

**Architecture:** The Mac editor (`mac/`, GPUI 0.3.0) keeps its one `Editor` entity and its sheets. The Review sheet becomes the Apply sheet. The device panel keeps its states and loses the Apply confirmation. Decisions that tests must cover without a phone are pure functions.

**Tech Stack:** Rust 2024, GPUI 0.3.0, the `homefolio` model crate at the repository root.

**Spec:** [2026-12-29-streamlined-flow-design.md](../specs/2026-12-29-streamlined-flow-design.md). Every string, id and state in a task comes from the spec. Read the spec section named in the task before starting.

## Global Constraints

- Work only in `.claude/worktrees/ux-flow` on `ux/streamlined-flow`. Do not push, merge or touch `main`.
- No test may start a USB read or a device job. Never press ⌘R, **Apply**, **Back Up Now**, **Restore**, **Load iPhone Layout** or **Check Again** on an editor whose connection is ready, except where a task shows the path that stops before USB. Set state directly instead.
- No phone. Do not run the ignored USB test. Keep it compiling.
- The device checks do not change: `Pending::new`, `Pending::check`, `usb::apply_test`, `usb::recovery_read` and `Review` keep their logic. Only who calls them and what the screens say changes.
- No new dependency. No change under `src/` except `DeviceKey::fixture()` in Task 1.
- Fixtures are invented. No device IDs, real layouts or personal data in code, tests or commits.
- Checks before each commit, from the worktree root:
  `cargo fmt --all --check`
  `cargo clippy --locked --offline --workspace --all-targets -- -D warnings`
  `cargo test --locked --offline --workspace`
- Element ids are also `debug_selector` names where tests need them, as the existing code does.
- Mark a deliberate shortcut with a `ponytail:` comment that names its ceiling.

## Files

| File | Responsibility after this plan |
| --- | --- |
| `src/usb.rs` | Gains `DeviceKey::fixture()`. |
| `mac/src/connection.rs` | Session state (`ready`), subtitle text, the read rule, Compare. |
| `mac/src/main.rs` | Menus, key handling, `reset`, `can_apply`. |
| `mac/src/board.rs` | Toolbar, the Apply sheet, the dialog, the sheet frame. |
| `mac/src/device.rs` | Apply in one step, result screens, Backups, age text. |
| `mac/src/recovery.rs` | The simulation only. The Review footer is deleted. |
| `mac/src/profiles.rs` | Open on click. |
| `mac/src/tests.rs`, `mac/src/profiles/tests.rs` | Editor tests. |

---

### Task 1: Session state, toolbar and menus

Spec sections 1 and 6, and the Compare and Simulate lines of section 4.

**Files:** `src/usb.rs`, `mac/src/connection.rs`, `mac/src/main.rs`, `mac/src/board.rs`, `mac/src/recovery.rs`, `mac/src/sharing.rs`, `mac/src/tests.rs`.

**Produces:**
- `homefolio::usb::DeviceKey::fixture() -> DeviceKey`, `#[doc(hidden)] pub`, holding the string `"fixture"`. Doc comment: no phone has this key, so every USB call with it stops at the device check.
- `Connection::ready(&self) -> bool`: a phone has been read and the session has not ended. New field `pub(super) ended: bool` (editor tests set it), set when a read fails or the watch loop ends, cleared when a read starts.
- `Connection::connect_fixture(&mut self)`, `#[cfg(test)] pub(crate)`: sets the device to `(DeviceKey::fixture(), "Test iPhone".into())`, `ended = false`, and the connected subtitle.
- `Editor::can_apply(&self) -> bool`: `cfg!(debug_assertions) && self.connection.ready() && !self.connection.busy()`.
- Actions `Backups`, `CompareIphone`, `Simulate` beside `ChooseWallpaper` in the `commands!` macro, with handlers `Editor::open_backups(w, cx)`, `Editor::compare_iphone(w, cx)`, `Editor::open_simulation(w, cx)`.

- [ ] **Step 1: Write the failing tests** in `mac/src/tests.rs`:
  - `the_toolbar_offers_one_primary_action_per_connection_state`: a new editor has `review` and `read` and no `sharing` or `profiles` toolbar element. After `connect_fixture()` it has `review` and no `read`, and in a debug build the `review` element's text is "Apply to iPhone". After setting `ended`, `read` is back. Assert labels through a small `Editor` method that returns the label (for example `primary_label(edits)`), not through pixels.
  - `menu_commands_open_backups_and_the_simulation`: dispatching `Simulate` opens the simulation (`confirm-apply` exists). Dispatching `Backups` on a new editor leaves no sheet and sets the status "Read an iPhone to see its backups". After `connect_fixture()` it opens the device panel in its `Copies` state.
  - `comparing_reports_in_the_status_pill`: `compare_iphone` on a new editor sets the status "Read an iPhone to compare". With `connect_fixture()` and an item on the shelf it sets "Move everything off the shelf to compare". Do not call it with a ready connection and an empty shelf.
- [ ] **Step 2: Run them and see them fail.** `cargo test --locked --offline -p homefolio-mac the_toolbar_offers menu_commands comparing_reports`
- [ ] **Step 3: Implement.**
  - `usb.rs`: add `fixture()`.
  - `connection.rs`: `ended`, `ready()`, `connect_fixture()`. Subtitle text from the spec table: "Reading iPhone…", "Connected · Loading icons", "Connected" in a debug build and "Connected · Read only" otherwise, "Disconnected · Your changes are kept". `button()` returns "Reading…" while busy and "Read iPhone" otherwise ("Comparing…" stays). The Compare result goes to `editor.status`: remove `Connection::comparison`, its field and `clear_comparison`, keep `comparing`. While comparing the status reads "Comparing with the iPhone…". The match text becomes "Same icon order as the iPhone. Spacing, hidden pages and widget settings can't be checked." Update `comparing_a_hand_edit_never_replaces_the_draft_or_overstates_a_match`: it asserts `contains("Verify")`, so assert `contains("can't be checked")`.
  - `board.rs` `toolbar()`: `wide = width >= 820.`. Remove the `sharing` and `profiles` tools. The `review` button label: "Back to layout" while the sheet is open, else "Apply to iPhone" when `can_apply()`, else "Review", with " · N" when N > 0. Accent only when `can_apply()` and N > 0. Show the `read` button only when `!ready() || busy()`, accent when not busy.
  - `main.rs`: the three actions and handlers. `open_backups` calls `open_device(false, ..)` when `connection.live()`, else sets the status. `open_simulation` does what the `try-recovery` click did. Insert the File menu items in the spec's order. `Simulate` is added to the menu only when `cfg!(debug_assertions)`.
  - `recovery.rs` `device_actions()`: delete the `compare-iphone`, `recovery-iphone` and `try-recovery` buttons and the `#comparison` element. Keep the message and `apply-iphone` (Task 3 replaces the rest). Use `can_apply()` in place of `live() && cfg!(debug_assertions)`.
  - Existing tests: `recovery_requires_separate_confirmations_and_keeps_the_editors_draft` opens the simulation through `Simulate` instead of `try-recovery`. `mcp_opens_a_separate_unshared_sample_during_a_phone_read` (`connection.rs`) and the `click(cx, "sharing")` in `sharing.rs` use ⌘K instead of the toolbar button. The ignored USB test replaces `click(cx, "recovery-iphone")` with a call to `open_backups`.
- [ ] **Step 4: Run the three checks.** All pass.
- [ ] **Step 5: Commit.** `git commit -m "Give the toolbar one primary action and move Backups, Compare and the simulation to the File menu"`

---

### Task 2: Undo instead of asking

Spec section 5.

**Files:** `mac/src/connection.rs`, `mac/src/main.rs`, `mac/src/board.rs`, `mac/src/profiles.rs`, `mac/src/tests.rs`, `mac/src/profiles/tests.rs`.

**Consumes:** `Connection::ready`, `connect_fixture`, the `ended` field.

**Produces:**
- `enum Load { Keep, Replace, Ask }` in `connection.rs` and
  `fn replace_draft(draft: &Draft, source: &Value, same_phone: bool, sample: bool, confirmed: u64, force: bool) -> Result<Load, &'static str>`, rules in this order:
  1. `same_phone && draft.snapshot().source() == source` → `Keep`
  2. `draft.revision() != confirmed && draft.has_history()` → `Err("Edited during the read · Read again to load the iPhone")`
  3. `force || sample || !draft.has_history() || *source == draft.materialize()` → `Replace`
  4. otherwise `Ask`
- `Editor::read_usb(&mut self, force: bool, window, cx)`. It no longer asks first. Every caller passes `false` except the dialog's Load button.
- `Editor::confirm_read` now means "the dialog is open". `Editor::confirm_reset` is deleted.
- `Connection::after: Option<&'static str>`: a status to show once the next read has installed or kept the draft. Task 3 sets it.

- [ ] **Step 1: Write the failing tests.**
  - `connection.rs`: replace `a_read_keeps_the_same_layout_and_replaces_another_only_as_confirmed` with `a_read_keeps_loads_or_asks_by_what_would_be_lost`. Cover each row of the spec's table: same layout keeps; an unedited draft loads; an edited draft against a different layout asks; the same against `draft.materialize()` loads; `sample = true` loads; `force = true` loads; an edit after `confirmed` errors; undone edits still ask.
  - `tests.rs`: replace `reading_the_iphone_over_edits_asks_first_and_esc_keeps_editing` with `the_layout_changed_dialog_keeps_the_draft_on_esc_and_on_keep_draft`. Make one edit, set `e.confirm_read = true`, draw: `keep-draft` and `load-iphone-layout` exist and the dialog text names "1 unsaved change". Esc clears the flag and keeps the edit. Set the flag again, click `keep-draft`: cleared, edit kept. Never press Return or click `load-iphone-layout`.
  - `tests.rs`: `discard_is_one_edit_that_undo_brings_back`. Make a move, create and name a folder, open the sheet with ⌘I, click `reset` once: `preview()` and `folder_edits()` are empty, the sheet is closed and the status is "Changes discarded · ⌘Z brings them back". ⌘Z restores both edits.
  - `profiles/tests.rs`: update the tests that click `profile-open-N` then `profile-submit`: one click on `profile-open-N` opens the profile, closes the sheet and sets "Opened NAME · ⌘Z to undo".
- [ ] **Step 2: Run them and see them fail.**
- [ ] **Step 3: Implement.**
  - `read_usb`: delete the up-front question. In `read_and_watch`, pass `sample = !editor.connection.live()` and `force`. On `Ask`, set `editor.confirm_read = true` and end the read with "The iPhone's layout changed · Draft kept" (the session ends, so `ended` is set). After the draft is installed or kept, move `connection.after` into `editor.status`.
  - The dialog: in `board.rs` `render`, when `confirm_read` is set, show a modal sheet that is not full height and at most 460 points wide, titled "The iPhone's layout has changed", with no Done button. Body: "Loading it replaces N unsaved change(s)." or, with no changes, "Loading it clears this draft's undo history." Buttons `keep-draft` "Keep Draft" and `load-iphone-layout` "Load iPhone Layout" (accent). Delete `read_warning()` and the `confirm_read` branch of `feedback()`.
  - Keys in `main.rs`: while the dialog is open, Esc keeps, Return (not held) loads with `read_usb(true, ..)`, and every other key is swallowed.
  - `reset()`: one step. `self.draft.restore_folders(self.draft.snapshot().original().clone(), &homefolio::Folders::default())`, then refresh as `history()` does (`clear`, `sync_slots`, `jump`) and set the status. Delete `confirm_reset`, its `feedback()` branch and every assignment. The button keeps the id `reset` and reads "Discard Changes".
  - `profiles.rs`: a click on `profile-open-{i}` restores at once. On success call `start` and set the status. On failure set the panel notice "This profile no longer matches the layout". Delete `Action::Open` and its confirmation. Show "Offloaded or placeholders · …" once under the list when there are any. `profile-save` reads "Save as Profile…  ⌘S".
- [ ] **Step 4: Run the three checks.** All pass.
- [ ] **Step 5: Commit.** `git commit -m "Replace the discard, profile and read confirmations with undo and one dialog"`

---

### Task 3: One sheet to review and apply, and its results

Spec sections 2 and 3.

**Files:** `mac/src/board.rs`, `mac/src/device.rs`, `mac/src/recovery.rs`, `mac/src/main.rs`, `mac/src/connection.rs`, `mac/src/tests.rs`.

**Consumes:** `can_apply`, `connect_fixture`, `read_usb(force, ..)`, `Connection::after`, `open_backups`.

**Produces:**
- `Editor::full_layout: bool`, the disclosure state, cleared whenever a sheet opens.
- `fn headline(changes: usize, lists: &[String]) -> String` in `board.rs`.
- `Editor::apply_now(&mut self, w, cx)` in `device.rs`, `#[cfg(debug_assertions)]`.
- `Panel::Working(&'static str)` and `Panel::title(&self) -> &'static str`.
- `enum Outcome { Finished, Unsaved, Different(String), Unknown(String) }` and `fn outcome(report: &Report) -> Outcome` in `device.rs`.
- `Editor::finish_device(&mut self, result: Check<Panel>, done: &'static str, w, cx)`.

- [ ] **Step 1: Write the failing tests.**
  - `board.rs` or `tests.rs`: `the_headline_counts_changes_and_names_up_to_three_lists`: "1 change on Dock", "3 changes on Dock, Page 8 and Travel", "9 changes on Dock, Page 1 and 4 more".
  - `device.rs`: `a_report_finishes_only_when_verified_and_saved`: build `Report` values from `homefolio::recovery::fixture()` readings. `Verified` without a recording error → `Finished`; with one → `Unsaved`; `Different("widget selection")` → `Different` naming widgets; `Different("iconState")` without an extra page → "iOS arranged some icons differently."; `Unknown(reason)` → `Unknown` carrying the reason.
  - `tests.rs`: `the_sheet_offers_apply_only_when_the_phone_is_ready`. Offline with one edit: `close-review` exists, `apply-iphone` does not, and `apply-note` reads the sample sentence. After `connect_fixture()` (debug build): `apply-iphone` and `cancel-review` exist, `close-review` does not, the note reads the backup sentence. Park an item on the shelf: `apply-iphone` is gone and the note reads the shelf sentence. `show-layout` toggles `layout-reference`.
  - `tests.rs`: `return_alone_never_applies`: with the sheet open on a ready connection, pressing Return leaves `device_panel` as `None`.
  - `tests.rs`: `a_change_that_only_moves_empty_space_stops_before_usb`: with `connect_fixture()`, move the last icon of a page to a later empty cell so `preview()` is non-empty and `materialize()` equals the source, then click `apply-iphone`. The panel is `Stopped`, `close-stopped` exists and the text says nothing was sent. This path returns before any USB call.
  - `tests.rs`: `result_screens_name_one_next_step`: set `e.device_panel` to a `Result` built with a `Different` report: `load-iphone` and `view-backups` exist and `check-iphone-again` does not. With `Unknown`: `check-iphone-again` exists. Esc closes it. Do not click the buttons.
- [ ] **Step 2: Run them and see them fail.**
- [ ] **Step 3: Implement.**
  - `details()` becomes the sheet body in the spec's order: headline, folder lines, rows, `show-layout` with `device::contents`, `apply-note`, footer. Delete the scope line, `EMPTY_CELLS`, `folder::UNTESTED` and their selectors; update the tests that asserted `empty-cells` and `folder-untested` to assert the note text instead. Delete `device_actions()`.
  - The sheet header: "Apply to iPhone?" when Apply is offered, else "Changes". Show "Experimental" after the phone name when Apply is offered. No Done button for this sheet.
  - Apply is offered when `can_apply()`, the shelf is empty and there is at least one change. `apply-iphone` reads "Apply  ⌘↩". ⌘Return in the key handler calls `apply_now` under the same condition. Ignore held keys and clicks with `click_count() > 1`.
  - `apply_now`: `Pending::new(id, self.draft.clone())`, then `pending.check(&id, &self.draft)`, then `run_device("Applying to iPhone…", ..)` with the job that `confirm_device` runs today. An error from the first two becomes `Panel::Stopped`. Close the review sheet when the job starts.
  - `run_device(label, done, job)`: `Panel::Working(label)`; finish through `finish_device` with `update_in`, so it has the window. Labels: "Applying to iPhone…", "Restoring…", "Saving backup…", "Checking iPhone…". `done` is "iPhone updated" or "iPhone restored".
  - `finish_device`: for `Ok(Panel::Result(report, None))` with `outcome == Finished`: clear `device_panel`, close the review, set `connection.after = Some(done)` and call `read_usb(false, ..)`. Anything else is shown.
  - Result and Stopped screens exactly as the spec's table, with ids `load-iphone`, `view-backups`, `check-iphone-again`, `close-stopped`. `load-iphone` closes the sheets and calls `read_usb(false, ..)`. **Check Again** keeps its fresh read; a match goes through `finish_device` as `Finished`, a difference shows "The iPhone differs from what was sent." and `load-iphone`.
  - `reason()`: "Move everything off the shelf first.", "The connected iPhone or its iOS version changed.", "The iPhone changed since it was read.", and for the no-change error "These changes only move empty space, which iOS doesn't keep." The Stopped screen shows **Read iPhone** (`load-iphone`) first when the reason is that the phone changed.
  - Sheet frame: the title comes from `Panel::title()` ("Backups" for `Copies`, "Restore from backup" for `Pending`, "iPhone" otherwise). Done appears only for `Copies` among device states.
  - `Panel::Pending` for a plain Apply is no longer shown. Keep the variant for Restore. Rewrite the ignored USB test to build the pending change through the new entry points without pressing Apply.
- [ ] **Step 4: Run the three checks.** All pass.
- [ ] **Step 5: Commit.** `git commit -m "Review and apply in one sheet and finish a verified Apply by reloading the iPhone"`

---

### Task 4: Backups

Spec section 4.

**Files:** `mac/src/device.rs`, `mac/src/tests.rs` only if an editor test needs it.

**Consumes:** `open_backups`, `connect_fixture`, `Editor::full_layout`, `run_device(label, done, job)`, `Panel::title`.

**Produces:**
- `fn age(now: SystemTime, then: SystemTime) -> String`.
- `struct Backup { path: PathBuf, modified: Option<SystemTime>, before_change: bool }`; `Panel::Copies.paths` becomes `Vec<Backup>`.

- [ ] **Step 1: Write the failing tests** in `device.rs`:
  - `ages_read_like_a_person_says_them`: under a minute "Just now"; "1 minute ago", "5 minutes ago"; "1 hour ago", "3 hours ago"; 24 to 48 hours "Yesterday"; "12 days ago"; 60 days and more "2 months ago"; a time in the future "Just now".
  - `backups_list_newest_first_with_their_kind`: in a temporary Recovery folder (see `recovery_is_private_exclusive_and_reopens_only_originals_after_relaunch` for how to create one) save two backups for the fixture device id, one with an `approved.plist` beside it. `copies()` returns two rows, newest first, with `before_change` set on the right one.
  - `the_backups_window_selects_a_row_and_discloses_its_layout`: an editor with `connect_fixture()` and two backups stored under its data folder. `open_backups`: `backup-0` and `backup-1` exist, `review-iphone-restore` exists in a debug build, `layout-reference` does not. Click `backup-1`: it is selected. Click `show-layout`: `layout-reference` exists. With an empty folder the empty sentence shows and `review-iphone-restore` does not. Do not click `backup-iphone` or `review-iphone-restore`.
- [ ] **Step 2: Run them and see them fail.**
- [ ] **Step 3: Implement.** The Backups body and the restore confirmation exactly as the spec's section 4, with ids `backup-iphone`, `backup-{i}`, `review-iphone-restore`, `show-layout`, `review-extra-page`, `cancel-send`, `send-test`. Delete the Newer and Older buttons and the "Copy N of M" line. The selected row has the accent border. "Experimental" follows the phone name in the header. `age` gets a `ponytail:` comment: relative ages only, absolute local dates need a time-zone crate.
- [ ] **Step 4: Run the three checks.** All pass.
- [ ] **Step 5: Commit.** `git commit -m "List backups by age in their own window"`

---

### Task 5: Documents and screenshots

Done by the session owner, not an implementer.

- [ ] Update `docs/PRODUCT.md` (step 2 and Development testing), `README.md` (Compare, Apply and restore, Practice, profiles, the controls table) and `docs/LOG.md` (the UX1 entry, **Now**, the note for S14).
- [ ] Render the changed screens with the temporary offscreen harness, review them, and remove the harness before committing.
- [ ] Run the three checks, check relative links and `git diff --check`.
- [ ] One whole-branch review by a fresh reviewer, then fix what it finds.
