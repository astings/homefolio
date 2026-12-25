# Session log and handoffs

## Now

| State | Details |
| --- | --- |
| Last completed | [S06 and S07](#2026-12-25--s05s07) · local profiles and reversible organizers |
| Partial | [S02](#2026-12-25--s02) · spoken VoiceOver feedback deferred by owner. [S05](#2026-12-25--s05s07) · fake-phone rehearsal passed. Live Apply and Restore remain unavailable. |
| Next | [S08 — Let an MCP client propose a layout](superpowers/plans/2026-12-25-homefolio.md#s08--let-an-mcp-client-propose-a-layout) · use the offline demo and draft only |
| Follow-up | [S04 offline recheck](#2026-12-25--s04-offline-recheck) · three fixes remain on separate branches for review. |
| Active owner | Unclaimed |
| Open input | No write or restore authorization. The tested phone remains read-only. No remote is configured for hosted CI. |

**Starter prompt for the next session**

> Read AGENTS.md and docs/LOG.md. Take S08 only. Use the offline Business and Entertainment example to test an opt-in MCP client against a selected draft. Preview and validate with the same Rust APIs as the editor. Keep the client away from USB, backups, icon files and private identifiers. Leave S02 listening and S05 hardware verification open.

## How to hand off

Update **Now** and its starter prompt in place. Keep the history below in date order. Append an entry for each session or partial attempt using these fields. Answer any message addressed to your session, or carry it forward with the reason it is still open.

| Field | What the next agent needs |
| --- | --- |
| Date, session ID, agent, status | Use complete, partial or blocked. Include the branch or commit if useful. |
| Result | What changed, why, and links to the relevant files or evidence. |
| Checks | Exact commands, outcomes, hardware versus simulation, and checks left unrun. |
| Decision or blocker | What remains uncertain, who can resolve it and which work can proceed independently. |
| Message to Sxx | One specific action or question for the receiving session. Reference this entry when answering. |

## History

### 2026-12-25 — Foundation

**Codex · complete · main**

Initialized the local repository, compared the [three references](RESEARCH.md#what-to-borrow), and split the [product brief](PRODUCT.md) into [ten sessions](superpowers/plans/2026-12-25-homefolio.md). The user wants Rust, prefers GPUI, accepts Tauri as a fallback and has an Apple developer account. No credentials were requested or configured.

**Checks** — Reviewed pinned source documents. Verified internal links, section anchors, ten session IDs and their completion checks. Ran `git diff --cached --check` and `git check-ignore` on sample capture and key paths. No iPhone was accessed. The app, release workflow and remote repository remain unconfigured.

**For S01** — Hand S02 and S03 a small synthetic example with a folder, a dock, an app kept off the pages and at least one uncertain layout feature. Identify what was actually observed and what was invented.

**For S05** — The references disagree about preserving widget settings and gaps. Read the [test matrix](RESEARCH.md#the-first-experiment) before designing the first write. Include a physical comparison on the test phone even if the returned layout matches.

**For S09** — The owner has an Apple developer account. Confirm signing access and the release destination at that point. No distribution or repository visibility decision has been made.

### 2026-12-25 — S01

**Codex · complete · main**

Delivered the [read-only Rust probe](../src/bin/probe/main.rs), [compatibility report](RESEARCH.md#s01-results) and [synthetic example](../tests/fixtures/phone.plist) requested in the foundation handoff. The owner authorized reads, supplied four screenshots and confirmed a physical reconnect. No writes. No personal captures were saved in the project.

**Hardware** — Built with `cargo build --locked --offline --bin probe`. Ran `target/debug/probe --usb` with local socket access. Two fresh reads matched within each run. Counts matched the four screenshots and stayed stable after reconnecting. No locked or unpaired test. See the report for remaining limits.

**Offline checks** — `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test` (four passing), `cargo run --locked --offline --bin probe`, `plutil -lint tests/fixtures/phone.plist` and Git whitespace checks passed.

**For S02** — The fixture has a dock, two pages, a folder with two pages and missing artwork. Use the sample as offline data. The six display-only matches on hardware all had inventory flags for placeholders or demoted apps. One still returned icon art.

**For S03 and S05** — Keep placement identity separate from bundle identity. Preserve unknown data and display-only records. The inventory includes many hidden entries. S01 established no safe reconstruction of the App Library and no write compatibility.

**For S07** — The tested category attribute was empty. Investigate other local sources before considering an opt-in lookup.

### 2026-12-25 — S02

**Codex · partial · main**

Kept GPUI 0.3.0 after the [Mac trial](RESEARCH.md#s02-results). Built the [offline sample](../README.md#try-the-mac-prototype) from S01's fixture with delayed synthetic artwork. The [Mac package](../mac/Cargo.toml) and the existing probe share a Cargo workspace. No phone access.

**Checks** — `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace` (six passing), `./mac/package.sh`, `codesign --verify --strict target/Homefolio.app` and `open target/Homefolio.app` passed. A temporary GPUI test build using `VisualTestAppContext` verified offscreen Metal rendering, keyboard and drag moves during loading, focus, cancellation, dock movement and reset. The persistent unit tests cover placement and swaps. See the trial report for reproduction and limits.

**For S02** — The owner chose to leave VoiceOver verification open. The only remaining acceptance check is to listen for the moved icon and its destination when the owner revisits this. No VoiceOver setting was changed.

**For S03** — Use the original fixture, including the two Maps placements. The [sample](../mac/src/sample.rs) stages the cells of a single fixture and has no general placement rules. Keep domain logic independent of GPUI and use the workspace checks in AGENTS.md.

**For S08–S10** — See [packaging implications](RESEARCH.md#packaging-implications). The local identifier and ad hoc signature are for development only.

### 2026-12-25 — Session close

**Codex · handoff complete · main** — S01 is complete at `e447827`. S02 is partial at `b9556a8`. The owner deferred the VoiceOver listening check. S03 is unclaimed. No parallel work has started.

**For S03–S10** — Suggested split if the owner requests parallel work. The [roadmap](superpowers/plans/2026-12-25-homefolio.md) still defines completion for each slice.

| When | Work that can run together |
| --- | --- |
| Next session | One agent owns the S03 Rust model and fixture tests. A second can implement S03 phone-free CI against the workspace. A third can research S07 category sources using invented data and record findings in RESEARCH.md. |
| Once S03 has stable placement IDs, draft operations and a change preview | S04 can split the read-only device adapter and icon loading from the GPUI editor. Both use the same draft model. |
| After S03 and S04 | Run S05 Apply and Restore against a fake phone, S06 local profiles and S07 organizers in parallel. S06–S08 can use fixtures while S05 hardware verification is pending. |
| After S06 and S07 | Integrate S08 MCP with the editor. Its bundled entry point feeds the S09 signing rehearsal, which produces the candidates for S10 updates. |

**Coordination** — Record each owner and file scope under **Now** before starting. Use separate branches for concurrent edits. One integrator merges shared UI, Cargo and log changes and runs the workspace checks. Keep hardware tests with one owner. S01 consent covers reads only. Any live write or restore needs an explicitly authorized test device and a reviewed change.

**Checks** — Reviewed dependencies against the roadmap, checked local Markdown links and ran `git diff --check`. Documentation only. No app or device checks repeated.

### 2026-12-25 — S07 category research

**Codex categories · partial · s07/categories · `344212e`**

Following the [parallel handoff](#2026-12-25--session-close), compared [category sources](RESEARCH.md#s07-category-sources) with the S01 observations. Folder names suggested a label for three of five invented apps, including both apps named Tickets. They gave no hint for Maps outside the dock. Prefer confirmed local corrections and keep unresolved apps in place. No organizer was built.

**Checks** — `cargo run --locked --offline --bin probe`, Python `plistlib` assertions on the fixture counts and distinct IDs, Markdown links and Git whitespace checks passed. No device or live app lookup. Agreement with actual App Library groups remains unknown.

**For S07** — After S04, exercise the [offline grouping example](PRODUCT.md#three-ways-to-prepare-another-layout) with a full page, missing artwork and ambiguous apps. Keep Travel and the dock fixed and verify one undo restores the input.

### 2026-12-25 — S03

**Codex integrator, model and CI · complete · main · model `bb23fcd` · CI `7a592e8`**

Following the [parallel handoff](#2026-12-25--session-close), the model and CI agents worked on separate branches alongside [S07 research](#2026-12-25--s07-category-research). The [draft](../src/lib.rs) uses placement IDs within one immutable [snapshot](../src/snapshot.rs). A move targets a final index in the dock, a page or a folder page. Review shows every net change, including displaced items. The [fixture tests](../tests/draft.rs) retain both Maps placements, two Tickets labels, two widgets from one app, unknown records and inventory-only entries.

**Checks** — `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace` (16 passed, including 10 draft tests) and the [locked CI commands](../README.md#check-the-workspace) passed on the development Mac. A temporary test tried each fixture placement at every list index through the end plus `usize::MAX`. All 40 changes round-tripped through undo and redo. The 212 rejections and 12 no-ops left the layout intact. Ruby YAML checks, relative links, `git diff --check` and `git diff --cached --check` passed.

**CI** — The [workflow](../.github/workflows/ci.yml) uses a [GitHub-hosted Apple silicon Mac](https://github.com/actions/runner-images/blob/main/images/macos/macos-26-arm64-Readme.md) for pull requests and pushes to `main`. No signing credentials. No remote is configured, so the hosted job has yet to run.

**Limits** — Widgets, clips, display-only and opaque records keep their list and index. Simulated widget packing checks capacity. It cannot establish physical coordinates, gaps or hidden pages. There was no phone access, signing or S04 integration. S02's spoken destination check remains deferred.

**For S04** — Connect the [Mac sample](../mac/src/sample.rs) and a read-only adapter to the same draft. Use placement IDs for selection and artwork within a snapshot. Reconcile a fresh read before reusing a placement. Start with the fixture, label approximate positions and keep unrepresentable layouts read-only.

### 2026-12-25 — S04

**Codex integrator, USB and editor · complete · main · integration `baca29a`**

Following [S03](#2026-12-25--s03), the [reader](../src/usb.rs) (`888cc25`) and [GPUI editor](../mac/src/main.rs) (`18c616b`) were developed in parallel. The [connection](../mac/src/connection.rs) loads a snapshot before its icons, keeps an editable draft across disconnects and compares device, layout, metrics and inventory on recheck. The shared [draft](../src/lib.rs) supplies geometry, previews and one-step undo for multi-selection. See the [walkthrough](../README.md#try-the-mac-prototype).

**Hardware** — The owner authorized read-only USB checks and handled unplug, lock, reconnect and unlock. Ran `target/debug/probe --usb` for the baseline, then temporary read-only checks of the adapter, GPUI connection and integrated offscreen editor. The trusted phone permitted a locked read. All 207 app images were available. Pending edits survived the reconnect and a fresh read, and undo restored the original decoded layout. See [measurements and limits](RESEARCH.md#s04-results). No writes, restores or personal captures.

**Offline checks** — `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace` (28 passed), the [locked CI commands](../README.md#check-the-workspace), `./mac/package.sh`, `codesign --verify --strict target/Homefolio.app`, local Markdown links, `git diff --check` and `git diff --cached --check` passed. Offscreen tests exposed a duplicate hover style that crashed rendering and a drag payload mismatch that ignored drops. Both were fixed. GPUI's test-only support now runs [keyboard, mouse and resize regressions](../mac/src/tests.rs) without a phone.

**For S05** — Start with the [fake phone and preservation checks](RESEARCH.md#the-first-experiment). Prove the recovery copy is usable before sending a change. The editor's recheck and approximate grid cannot establish write safety. No test device has been authorized for writes.

**For S06 and S07** — Use the [offline demo](../mac/src/sample.rs) for integration. It includes a full fourth page, a missing image on page eight, duplicate names, folders and a repeated placement. Placement IDs belong to one snapshot.

### 2026-12-25 — S04 offline recheck

**Codex integrator, USB, editor and connection · partial** — The requested S04 was already merged. The owner clarified the next scope as S05–S07 during verification. The three isolated S04 branches remain separate. Simulations identified missing-attachment and missing-icon errors, vertical navigation beside widgets, and stale OS information after rechecking a matching source.

**Checks** — `cargo test --workspace --locked --offline` passed 28 tests. A temporary `cargo test --locked --offline -p homefolio --test s04_recheck -- --nocapture` tried every ordered pair of fixture placements at every insertion index through the end and at `usize::MAX`. All 183 changes matched the preview and passed undo and redo. All 2,978 rejections and seven no-ops left the draft intact. No hardware access.

**For S04** — Review `s04/check-usb` (`c5090a7`), `s04/check-editor` (`8144c62`) and `s04/check-connection` (`088c1eb`) before bringing these fixes into a later editor pass. Their targeted offline checks passed. They were not merged or tested together.

### 2026-12-25 — S05–S07

**Codex integrator and three parallel agents · S05 partial, S06 and S07 complete locally · main · integration `b6a9c24`** — The owner selected the [three-way split](#2026-12-25--session-close). All checks used invented data. No phone access.

- **S05 · USB agent · `s05/simulation` · `be765fa`** — The [tests](../tests/recovery.rs) rehearse the [smallest inspected layout](RESEARCH.md#s05-recovery-simulation), including separate recovery files and a reverse-draft check before sending. Only the fake receives changes. No real confirmation flow, transport or hardware verification.
- **S06 · editor agent · `s06/profiles` · `5b4a770`** — The [picker](../mac/src/profiles.rs) saves named local profiles, displays previews, renames, duplicates and confirms opening as an undoable draft. Version 1 binds saved slots to the exact original source and phone. [Tests](../mac/src/profiles/tests.rs) cover changed inventory and grid, wrong phone, damaged files and unsaved edits.
- **S07 · connection agent · `s07/organizers` · `13dd3be`** — The [organizers](../mac/src/organize.rs) group by category into existing destinations or sort by name and local icon color. The [GPUI panel](../mac/src/organizer_panel.rs) previews overflow and retains category corrections separately from layout undo. See [sources and limits](RESEARCH.md#s07-category-sources).

**Integration** — The [draft](../src/lib.rs) validates both previews and complete replacements. Manual moves use the same path. The already locked `ring` crate derives a stable directory name without the raw device ID. `tempfile` provides private atomic profile and category saves and isolates recovery tests. Profile files contain local layout and inventory data. See the [walkthrough](../README.md#try-work-and-weekend-offline).

**Checks** — `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace` (49 passed), the [locked CI commands](../README.md#check-the-workspace), `./mac/package.sh`, `codesign --verify --strict target/Homefolio.app`, `plutil -lint tests/fixtures/phone.plist tests/fixtures/recovery.plist`, relative Markdown links and anchors, `git diff --check` and `git diff --cached --check` passed. A temporary offscreen Metal harness used a private test directory at 610 × 650. One process saved Weekend and Work. A second opened Work, Weekend and Work with six, zero and six changed positions respectively. The hosted workflow remains unrun.

**For S05** — Keep hardware read-only. Before any live attempt, obtain explicit authorization for a disposable test device and a reviewed change. Revisit the [physical checks](RESEARCH.md#the-first-experiment), use a Mac confirmation flow and prove recovery first. Recheck profile switching on hardware when available.

**For S08** — Accept only the selected draft revision and its placement identities. Reuse `Draft::preview_layout` and `Draft::replace_layout` for the six-move example. Keep the persisted profile source and storage key private.
