# Session log and handoffs

## Now

| State | Details |
| --- | --- |
| Last completed | [S04](#2026-12-25--s04) · read-only USB editor and eight-page offline demo |
| Partial | [S02](#2026-12-25--s02) · spoken VoiceOver feedback deferred by owner. [S07](#2026-12-25--s07-category-research) · category research only. |
| Next | [S05 — Apply one change and recover](superpowers/plans/2026-12-25-homefolio.md#s05--apply-one-change-and-recover) · start with a fake phone |
| Parallel option | [S05 simulations, S06 local profiles and S07 organizers](#2026-12-25--session-close) can use fixtures independently. |
| Active owner | Unclaimed |
| Open input | No write or restore authorization. The tested phone remains read-only. No remote is configured for hosted CI. |

**Starter prompt for the next session**

> Read AGENTS.md and docs/LOG.md. Take S05 only. Test review, durable backup, Apply and Restore against a fake phone first. Follow the product safeguards. Stop on uncertainty. Live writes and restores need explicit authorization for the test device and a reviewed change. Record unverified cases, update the log and leave the deferred S02 listening check open.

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
