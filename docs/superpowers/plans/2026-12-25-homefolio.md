# Homefolio roadmap

**Goal** — From a Mac, read an iPhone Home Screen, edit it comfortably, switch between saved arrangements and verify the result on the phone.

**Direction** — Rust owns the layout and its validation. GPUI gets the first trial, with Tauri as the fallback. The UI, profiles, organizers and MCP all work on drafts. Only the Mac app can apply a reviewed draft over USB.

Each checkbox covers one working session. Use [the log](../../LOG.md) for active work and handoffs. Plan implementation details when the preceding evidence is available. If a check fails, record the result and resume that ID. Do not silently drop the check.

| Milestone | What someone can demonstrate |
| --- | --- |
| S01–S03 | Explain device limitations, show the chosen Mac interface and test layout changes offline. |
| S04–S05 | Use the smallest complete editor to move an icon, apply the change and restore the old arrangement. |
| S06–S08 | Switch between profiles and prepare a Business / Entertainment layout by hand, by category or through an assistant. |
| S09–S10 | Install a notarized build on a clean Mac and receive a verified update from CI. |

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

**Partial** — The [fake-phone rehearsal](../../RESEARCH.md#s05-recovery-simulation) passed. There is no live write path. An authorized disposable layout, reviewed change, Mac confirmation and physical verification are still required.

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
