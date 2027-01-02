# Homefolio roadmap

**Goal** — From a Mac, read an iPhone Home Screen, edit it comfortably, switch between saved arrangements and verify the result on the phone.

**Direction** — Rust owns the layout and its validation. GPUI gets the first trial, with Tauri as the fallback. The UI, profiles, organizers and MCP all work on drafts. Only the Mac app can apply a reviewed draft over USB.

Each checkbox covers one working session. Use [the log](../../LOG.md) for active work and handoffs. Plan implementation details when the preceding evidence is available. If a check fails, record the result and resume that ID. Do not silently drop the check.

**Next work** — The [v1 implementation plan](#v1-implementation-plan) continues S01–S10. It keeps the original acceptance checks open until the corresponding evidence exists.

| Milestone | What someone can demonstrate |
| --- | --- |
| S01–S03 | Explain device limitations, show the chosen Mac interface and test layout changes offline. |
| S04–S05 | Use the smallest complete editor to move an icon, apply the change and restore the old arrangement. |
| S06–S08 | Switch between profiles and prepare a Business / Entertainment layout by hand, by category or through an assistant. |
| S09–S10 | Install a notarized build on a clean Mac and receive a verified update from CI. |
| S11–S13 | Integrate the current editor and updater, protect drafts and establish which layouts could safely be written. |
| S14–S15 | Verify Apply and Restore on an authorized test phone and extend organizing and MCP to real drafts. |
| S16–S17 | Rehearse the signed upgrade, document supported configurations and obtain launch approval. |

## S01 — Find out what USB can read

- [x] **Deliver a compatibility report and a repeatable read-only probe.** See the [S01 results](../../RESEARCH.md#s01-results), [run instructions](../../../README.md#run-the-probe) and [synthetic layout](../../../tests/fixtures/phone.plist).

**Pass when** two independent reads on a named model and OS build have been compared with the visible phone. Record stable fields, omissions, trust failures and changes after reconnecting in the research notes. Recommend the smallest layout that could safely be tested in S05. Zero writes.

**If hardware is unavailable**, record what remains unknown, produce an invented multi-page example and let S02 and S03 proceed. Keep live compatibility open.

## S02 — Choose the Mac interface

- [ ] **Deliver one framework decision and a runnable interaction sample.** Use the S01 example. Try GPUI first with several pages of icons, delayed images, a folder and the dock. Check the cost of packaging a Mac app, bundling MCP and integrating signed updates. Record the choice in [research notes](../../RESEARCH.md).

**Trial status** — [GPUI retained](../../RESEARCH.md#s02-results). The [offline sample](../../../README.md#try-the-mac-prototype) launched and passed the interaction checks. Leave this session unchecked until spoken destination feedback is confirmed. The owner deferred that check.

**Pass when** an icon can move across pages by mouse and keyboard while images load, VoiceOver announces the destination, and a packaged app launches on the test Mac. Record observed responsiveness and any blockers. If GPUI requires disproportionate custom work for these basics, try the same exercise in Tauri and document the tradeoff. Keep only the selected approach.

## S03 — Make layout changes testable offline

- [x] **Deliver the Rust draft model, change preview and fixture tests.** Use S01 observations and invented data. Distinguish the phone snapshot from editable state and preserve unknown fields. Cover moves, folder membership, dock limits, undo and redo. Set up phone-free CI checks for formatting, lint, tests and a Mac build on the selected host.

**Result** — [Offline checks](../../LOG.md#2026-12-25--s03) passed on the development Mac. The [GitHub Actions workflow](../../../.github/workflows/ci.yml) is configured. Its first hosted run is pending a repository remote.

**Pass when** an untouched layout has an empty diff, moving and undoing restores the original, and tests catch loss, unintended duplication, invalid placement, overflow and unrepresentable state. Include two icons with identical labels, two widgets from one app and an app absent from all pages. No signing credentials in ordinary CI.

## S04 — Edit a live layout without writing

- [x] **Deliver the first usable editor.** Connect S01–S03. Implement the [connect, recognize, arrange and review flow](../../PRODUCT.md#a-first-session-on-the-mac), including real icon loading, placeholders, search, folder and dock moves, multi-selection and visible changes. Keep an offline example for demos and UI checks.

**Result** — [Read-only USB checks](../../RESEARCH.md#s04-results) on one authorized phone and [offline GPUI tests](../../../mac/src/tests.rs) passed. See the [walkthrough](../../../README.md#try-the-mac-prototype) and [handoff](../../LOG.md#2026-12-25--s04).

**Pass when** a person can locate a particular app across many pages, move it into a folder, change the dock and undo both changes. Repeat with the keyboard. Check cold and warm icon loads, resize, disconnect, locked phone and reconnect. Verify the draft survives and no device write occurs.

## S05 — Apply one change and recover

- [ ] **Deliver reviewed Apply and Restore for a verified subset.** Requires S01 hardware evidence and S03–S04. Follow the [device safeguards](../../PRODUCT.md#applying-a-draft). Build and check recovery before attempting a live change. Start with a fake phone and an explicitly authorized test layout.

**Partial** — The [Mac rehearsal](../../RESEARCH.md#s14-mac-rehearsal-and-usb-comparison) passed separate Apply and Restore confirmations on an invented layout. The [first owner Apply](../../RESEARCH.md#s14-first-owner-apply) produced the requested order and an extra page. The [correction](../../RESEARCH.md#s14-extra-page-recovery) passed offline. Physical Restore remains untested.

**Pass when** tests block stale or wrong devices, invalid drafts and failed backups, and demonstrate safe behavior after a timeout, disconnect or unexpected read-back. On the authorized test phone, move one icon, verify the whole layout visually and by rereading, then restore and check both ways again. Record exactly which configurations passed. Leave unverified cases read-only.

**If evidence or authorization is missing**, leave S05 open. Continue S06–S08 with drafts and fixtures. Do not publish write support on that evidence.

## S06 — Save and switch profiles

- [x] **Deliver a local profile picker with named previews.** Builds on S03–S04. Save, rename, duplicate and reopen profiles for the selected phone. Keep a versioned local format and separate automatic recovery snapshots. Compare saved arrangements with current inventory before preparing a switch.

**Result** — [Work and Weekend](../../../README.md#try-work-and-weekend-offline) survived a relaunch and switched as undoable drafts. [Compatibility tests](../../../mac/src/profiles/tests.rs) passed. Version 1 requires an exact source match. Hardware switching awaits S05.

**Pass when** Work and Weekend survive relaunch and switching back restores the intended draft. Check new and missing apps, changed grid, wrong phone, damaged profile and unsaved edits. Selecting a profile never writes. Verify switching on hardware through S05 when available.

## S07 — Organize by category, name and color

- [x] **Deliver scoped, reversible bulk edits.** Requires S03–S04. Investigate iOS category access, assess a labeled fallback and support user corrections. Offer page or folder grouping, alphabetical sorting and local icon-color sorting. Preview overflow and preserve excluded items.

**Result** — The [offline example](../../../README.md#choose-what-to-organize) passed with both page and folder destinations. [Category sources](../../RESEARCH.md#s07-category-sources) distinguish demo suggestions and local choices. Grouping uses existing destinations.

**Pass when** the [Business and Entertainment example](../../PRODUCT.md#three-ways-to-prepare-another-layout) works with an ambiguous app, unavailable artwork, a full page and no network. Repeating a sort is stable. A single undo restores the input. Verify the source of each category is understandable and no identifiers leave the Mac without consent.

## S08 — Let an MCP client propose a layout

- [x] **Deliver an opt-in local MCP server, setup instructions and a demo.** Use S03–S04 and S07. Share a selected draft, its revision and minimal app metadata. Let a client propose structured moves, inspect validation errors and review the same diff in the editor. Use S06 to save an accepted proposal.

**Result** — The [packaged MCP entry point](../../MCP.md) and a Python MCP client passed the [offline walkthrough](../../RESEARCH.md#s08-results). The editor reviewed the same six changes, saved Work and restored the original with one undo. Sharing is limited to the offline sample.

**Pass when** a compatible client handles the sample request end to end on invented data. Check malformed proposals, a simultaneous manual edit, a fabricated app, an app name that looks like an instruction and a request to apply directly. No client tool can write to the phone. A rejected proposal leaves the current draft intact.

## S09 — Automate signing and notarization

- [ ] **Deliver a protected CI release rehearsal and operator notes.** Build on S02–S03 with the bundled app and MCP entry point from S08. Confirm distribution targets, bundle identity, release host and Apple account roles. Automate versioning, release notes, build, Developer ID signing with hardened runtime, packaging, notarization, stapling and verification. Stage the results privately for S10.

**Partial** — The [operator guide](../../RELEASE.md) targets Apple silicon, macOS 26+ and `com.homefolio.app`. [Hosted signing and notarization passed for build 6.2](../../LOG.md#2026-12-26--s09-verified-draft). Its unpublished draft ZIP passed Gatekeeper and MCP after download on the development Mac. Clean installation and authorized device checks remain open.

**Pass when** a clean Mac accepts a downloaded candidate through Gatekeeper and the installed app can read an authorized phone and start MCP. Demonstrate that failed checks or missing signing credentials halt publication. Keep the one-time account setup separate from repeatable CI tasks. Document only credential names and purpose.

## S10 — Ship automatic updates and rehearse release

- [ ] **Deliver the updater, publication workflow and recovery runbook.** Use the S02 choice and S09 artifacts. Automate update signing, feed generation, artifact checks and publication from a trusted release trigger. Make automatic checks and installation preferences clear. Defer restarts while editing or writing.

**Partial** — [Sparkle and private staging](../../UPDATES.md) are opt-in. A [disposable app](../../RESEARCH.md#s10-update-rehearsal) updated over loopback after two failed downloads. CI stops at a draft. Promotion to a private HTTPS directory is a separate operator action. Two notarized Homefolio builds, clean Mac verification, the preceding open checks and launch authorization are still required.

**Pass when** a clean Mac installs candidate A and updates to B through a staging feed. Profiles and recovery data survive. A tampered update, interrupted download or failed notarization leaves the last good version usable. Rehearse withdrawing a bad release. Confirm all preceding product checks, publish supported configurations and limitations, and obtain release authorization before the first public launch.

## V1 implementation plan

**2026-12-27 · Proposed release scope.** Keep the [merged editor](../../LOG.md#2026-12-26--ui2-icon1-and-ui3-merged-into-main) as the design baseline. The largest uncertainty is whether iOS preserves what the editor shows. Prioritize a verified round trip for one documented layout. A private read-only beta can proceed while that work is open. Reserve public v1 for a build that can apply and restore a proven subset safely.

### Starting order and ownership

S11, S12 and the offline portion of S14 can proceed independently. Take one session by default. If the owner requests parallel execution, use separate branches, worktrees and Cargo target directories. Record ownership in [the log](../../LOG.md) first.

| Priority | Session | Starting point and dependency |
| --- | --- | --- |
| P0 | S13 | Complete offline. See the [preservation matrix](../../RESEARCH.md#s13-preservation-matrix) before S14. |
| P1 | S11 | Integrate the existing S10 branch with current main. Own packaging, updater and shared integration checks. |
| P1 | S12 | Protect unsaved edits and reopen compatible profiles. Agree with S11 on how to detect pending edits across windows. |
| P0 | S14 | Verify the revised write format, off-page apps and widget selection after owner review. Physical Restore still needs separate confirmation. |
| P2 | S15 | Extend S07 and S08 independently of live writes. |
| P1 | S16 | Rehearse an integrated candidate after S11 and S12. Repeat with the actual release scope before launch. |
| Release | S17 | Review S14–S16 results, document limitations and obtain explicit public release approval. |

### S11 — Integrate signed updates with the current editor

- [ ] Integrate `s10/updates` at `793d6b1` with the UI2, ICON1 and UI3 changes on main. Read `git show s10/updates:docs/UPDATES.md` before merging. Preserve both handoff histories and the unconditional icon copy in [packaging](../../../mac/package.sh). Keep update checks opt-in and installation user-confirmed.

**Pass when** the [workspace checks](../../../README.md#check-the-workspace) and S10 local rehearsal pass together. Verify the icon, menus and bundled MCP in both build modes. Exercise two windows and a delayed download. A drag, an uncommitted folder name, a rename without any move, a changed draft, active sharing or a busy device must postpone restart. Repeat after resolving the edits. Leave signed distribution checks for S16.

**Merged in V1 (2027-01-01).** `s10/updates` is merged into `v1/release` with both histories. `Editor::holds_work` in [`main.rs`](../../../mac/src/main.rs) carries the restart rule, and seven tests cover the six conditions, the all-clear case and two windows. Both build modes pass the workspace checks and the S10 local rehearsal. Not exercised in a running app: the menus, the settings dialog, the postponed alert and a delayed download. They move to S16, so this checkbox stays open.

### S12 — Protect drafts and reopen compatible profiles

- [x] Cover Close Window, the window close button and Quit across all windows. Offer save, discard and cancel for unsaved work. Reuse the same edit detection for S11. Extend [profile loading](../../../mac/src/profiles/files.rs) beyond exact source equality on the same phone. Preview new, missing, offloaded or ambiguous apps and grid differences. Keep the saved profile and current draft intact when identity or placement is uncertain.

**Pass when** cancellation and a failed save preserve work in every affected window. Test profile versions 1–3, folder names, gaps, changed inventory, incompatible grids and a different phone. An unambiguous change such as an unrelated installation can be reviewed and opened as one undoable edit. A rejected switch changes nothing. No phone writes.

**Built in V1 (2027-01-01), with a different first half.** There is no save, discard and cancel dialog, because the owner asked for fewer confirmations. A phone's draft is written to `draft.plist` after every edit, and the first read after a launch brings it back as one undoable edit ([`kept.rs`](../../../mac/src/kept.rs)). A profile opens in a layout of the same phone that changed since it was saved: apps match by bundle identifier, folders by name, and the row shows counts of new and missing apps ([`files.rs`](../../../mac/src/profiles/files.rs)). Tests cover versions 1–3, folder names, gaps, a changed inventory, another grid, another phone, moved widgets and duplicate identities. A refused profile changes nothing. The cancellation case of the check below no longer exists. Limits are in the [log](../../LOG.md#2027-01-01--v1-preparation-for-10).

### S13 — Define what the editor can safely send

- [x] Resume [S05's fake-phone rehearsal](../../RESEARCH.md#s05-recovery-simulation) using the [current serializer](../../../src/snapshot.rs) and [recovery tests](../../../tests/recovery.rs). Compare the editor's draft, serialized layout and reconstructed layout. Record what can be read, preserved and intentionally changed for each case in the [device matrix](../../RESEARCH.md#the-first-experiment). The serializer currently omits gap markers. A successful local round trip cannot establish physical placement.

**Result** — The [preservation matrix](../../RESEARCH.md#s13-preservation-matrix) covers the reversible synthetic swap and rejected layouts. The [connected phone](../../RESEARCH.md#s13-read-only-usb-comparison) remained read-only. Use the [physical checklist](../../RESEARCH.md#s14-physical-checklist) for S14.

Start with `cargo test --locked --offline -p homefolio --test recovery`. Extend the [invented layout](../../../tests/fixtures/recovery.plist) with one uncertain feature at a time. Compare all pages, the dock, untouched records and the set of apps kept off the Home Screen after both the move and its reversal.

**Pass when** invented fixtures demonstrate a reversible two-app swap on one visible page with the dock and off-page inventory intact. Reject a nonempty shelf, stale review, ambiguous identities and any unproven preservation of gaps, empty or hidden pages, folder changes, widgets, stacks, web clips or unknown records. Hand S14 the precise eligible layout, rejection reasons and physical comparison checklist. Zero device writes.

### S14 — Apply one reviewed change and restore it

- [ ] Implement the [Apply and Restore safeguards](../../PRODUCT.md#applying-a-draft) for the S13 subset. Bind approval to the phone, fresh source and exact draft. Show Home Screen removals explicitly. Skip unchanged drafts. Require Mac confirmation and a durable, validated recovery copy before sending once. Retain prior backups through Restore. Treat a timeout or disconnect as an unknown outcome and offer a fresh read without automatic retry or rollback.

**Partial** — The [first owner Apply](../../RESEARCH.md#s14-first-owner-apply) changed the intended order. The owner confirmed the extra page of 12 icons. Three reads also showed a missing widget field. [Extra page recovery](../../RESEARCH.md#s14-extra-page-recovery) kept the intended edit in memory. The revised write format and Restore still need physical verification. Keep release builds read-only.

**Owner decision (2027-01-01).** Release builds apply and restore with the development build's checks, on the [owner's report](../../RESEARCH.md#s14-owner-report) of repeated runs on their iPhone. This replaces "Keep release builds read-only" above. The recorded comparison, device model and OS build that the check below asks for were not made, so this checkbox and S05 stay open as unrecorded, not as failed.

**Pass when** fake-device tests cover conflicts, backup failure and uncertain results. On an explicitly authorized disposable test layout, perform the reviewed swap, compare the whole phone visually and by rereading, then review and restore through the same safeguards. Verify again, including untouched pages, dock and App Library. Record the device model, OS build and limits without personal data. Close S05 only on that evidence. Otherwise keep live support unavailable.

### S15 — Extend categorization and MCP to real drafts

- [ ] Investigate [category sources](../../RESEARCH.md#s07-category-sources) for installed apps. Prefer local corrections. Evaluate an optional, locally cached App Store lookup with consent before sending identifiers. Label genres accurately and leave unresolved apps in place. Extend [MCP sharing](../../MCP.md) to one explicitly chosen real draft, with a privacy warning, minimal metadata, revocation and human review in the editor.

**Pass when** the [Work example](../../MCP.md#try-the-work-example) works with an authorized draft. Declining lookup sends nothing. Check ambiguous apps, offline use, stale proposals, edits during review, switching drafts and revocation. A client cannot apply or restore, access other windows, or retrieve raw device IDs, backups, wallpaper or icons.

**Started in UX2 (2026-12-30).** The lookup is built on `ux/streamlined-flow`: a button, a per-phone cache and the **App Store** label, see the [log](../../LOG.md#2026-12-30--ux2-organize-and-cleanup) and the [research note](../../RESEARCH.md#s07-category-sources). Still open here: the first live press on a phone, ambiguous apps, offline use and every MCP item.

### S16 — Rehearse the release candidate on a clean Mac

- [ ] Preserve the unpublished [6.2 draft](../../LOG.md#2026-12-26--s09-verified-draft) for the outstanding [S09 checklist](../../RELEASE.md#check-the-downloaded-candidate). It predates the new editor and updater. Confirm private HTTPS hosting and signing key custody with the owner. Follow the integrated S10 runbook to produce two fresh, notarized, update-enabled Homefolio builds from reviewed commits.

**Pass when** a clean Apple silicon Mac at the macOS 26 target accepts A through Gatekeeper and upgrades to B from the private feed. Verify Work and Weekend, older profiles and recovery data survive. Test a modified feed and ZIP, an interrupted download, failed notarization and withdrawal of B. Check the installed icon, menus, folder drawer, pinch zoom, wallpaper, authorized USB read and MCP. Listen for the moved icon and destination with VoiceOver to close S02. Record separate results for S02, S09 and S10. Keep any unverified check open.

**Candidates built in R1 (2027-01-02).** Drafts 7.1 and 8.1 are signed and notarized from `2d9531d`, see the [log](../../LOG.md#2027-01-02--r1-10-candidates). 8.1 carries the updater for [the 1.0 channel](../../UPDATES.md#the-10-channel), which the owner chose in place of private hosting. Its downloaded files pass the signature, notarization and feed checks on the development Mac. Still open: every check on a clean Mac, the upgrade, which needs two published builds, and the items above.

### S17 — Document support and authorize launch

- [ ] Prepare the verified macOS, iOS and device support matrix for publication with the release, distinguishing read-only layouts from those eligible for Apply and Restore. Explain local storage, privacy, optional lookups, MCP sharing, backups and recovery. Review dependency licenses and notices, release notes, production feed, key custody and withdrawal steps.

**Pass when** the release record identifies the exact candidate, test evidence, supported subset and known limitations. Resolve the preceding open product checks, including S05 and the remaining S10 launch conditions. Obtain explicit owner authorization for the public launch before publishing any build or feed. Until then keep release assets private.

**Started in V1 (2027-01-01).** [Support and privacy](../../SUPPORT.md) holds what was checked, what stays on the Mac and what leaves it. Third-party notices ship inside the app. Still open: the production feed, key custody, withdrawal steps, a license for the repository itself and the owner's explicit authorization of the public launch.

**Feed and key decided in R1 (2027-01-02).** [The 1.0 channel](../../UPDATES.md#the-10-channel) records the feed address, the key's custody and how to withdraw a build. Still open: a license for the repository and the owner's explicit authorization of the public launch.

**Published in R2 (2027-01-02).** The owner asked to publish 8.1, and it is the [latest release](../../LOG.md#2027-01-02--r2-100-published). This checkbox stays open: the clean Mac checks, the upgrade, S05 and the license file are not done.

**Deferred beyond v1** — Wi-Fi, iPad, cloud sync, cross-device profile migration, widget creation or configuration, changing the iPhone wallpaper and further major redesigns. Existing out-of-scope items still require preservation checks before a write.
