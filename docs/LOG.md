# Session log and handoffs

## Now

| State | Details |
| --- | --- |
| Last completed | [R3](#2027-01-02--r3-101-published) · **Homefolio 1.0.1 (9.2) is published** as the latest release, on the owner's go. [G1](#2027-01-02--g1-gaps-on-the-phone) · Apply sends the cells that keep a page's gaps before an app. Not yet tried on a phone. [R2](#2027-01-02--r2-100-published) · **Homefolio 1.0.0 (8.1) is published** as the latest release, on the owner's go. [R1](#2027-01-02--r1-10-candidates) · `main` pushed. Two signed and notarized 1.0.0 builds: 7.1 without the updater, still a draft, and 8.1 with it. [V1](#2027-01-01--v1-preparation-for-10) · version 1.0.0 prepared on `main`: the updater merged, Apply and Restore in release builds, no sample in release builds, profiles that open after the phone changed, a draft kept across Quit, license notices and [support notes](SUPPORT.md). [UX2](#2026-12-30--ux2-organize-and-cleanup) and [UX1](#2026-12-29--ux1-streamlined-flow) · streamlined flow and Organize cleanup, [merged into `main`](#2026-12-31--ux1-and-ux2-merged-into-main). [UI3 follow-up](#2026-12-29--ui3-swap-or-group-two-apps) · Icon-only drag cues for swapping and grouping apps. [S13](#2026-12-27--s13) · reversible swap verified offline. |
| Partial | [S14 and S05](superpowers/plans/2026-12-25-homefolio.md#s14--apply-one-reviewed-change-and-restore-it) · Release builds write on the [owner's report](RESEARCH.md#s14-owner-report). The recorded comparison is still missing. [S11](superpowers/plans/2026-12-25-homefolio.md#s11--integrate-signed-updates-with-the-current-editor) · merged and tested offline. The menus, the settings dialog and a delayed download were never exercised in a running app. [S15](superpowers/plans/2026-12-25-homefolio.md#s15--extend-categorization-and-mcp-to-real-drafts) · the lookup is built, its first press on a phone and MCP on a real draft are open. [S02](#2026-12-25--s02) · VoiceOver listening deferred. [S09](#2026-12-26--s09-verified-draft) · clean Mac check open, now for the published 8.1. Draft 6.2 predates 1.0. [S10](#2026-12-26--s10-private-updates) · Only a disposable app completed an upgrade. 8.1 is the first notarized Homefolio build with the updater. An upgrade needs a second published build. |
| Next | [S16](superpowers/plans/2026-12-25-homefolio.md#s16--rehearse-the-release-candidate-on-a-clean-mac) · Ask the owner whether their installed 8.1 offered and installed 1.0.1 (9.2), and whether a gap before an app held on the phone. Record both. Check 9.2 on a clean Mac with the [download checklist](RELEASE.md#check-the-downloaded-candidate). Then [S17](superpowers/plans/2026-12-25-homefolio.md#s17--document-support-and-authorize-launch) · a license for the repository and the launch authorization. |
| Active owner | None. [R3](#2027-01-02--r3-101-published), [G1](#2027-01-02--g1-gaps-on-the-phone), [R2](#2027-01-02--r2-100-published) and [R1](#2027-01-02--r1-10-candidates) are complete. [V1](#2027-01-01--v1-preparation-for-10) is complete and merged into `main`. The worktree `.claude/worktrees/ux-flow` holds nothing that is not on `main`. The finished worktrees `v1-profiles`, `v1-drafts`, `v1-pack` and `ui-grid` were removed at the owner's request. `.claude/worktrees/s10` is kept: its branch is merged, and its `target/` still holds the S10 rehearsal scripts. |
| Open input | On 2027-01-01 the owner decided that release builds apply and restore, on their own test runs. The owner chooses and confirms the exact change in the Mac app. The owner approved a manual workflow in the public repository with downloads kept in a draft. Private repository signing stays disabled. On 2027-01-02 the owner chose [the 1.0 channel](UPDATES.md#the-10-channel): the feed is a file of the newest published GitHub release, and the signing key is in their login Keychain. The owner reported a backup of the key. On 2027-01-02 the owner asked to publish 8.1, and later to release the gap fix once it was reviewed. Each further release still needs the owner's explicit go, and every published release is offered to installed copies. On 2027-01-02 the owner chose the MIT license. |
| UI checks to carry forward | The owner used the development build with a phone. Confirm the release start screen, the [wallpaper](#2026-12-26--ui2-owner-round-3), Dock and Finder [icon](#2026-12-26--icon1-app-icon-in-the-bundle), folder drawer and pinch zoom in the signed candidate. |

**Starter prompt for the next session**

> Read AGENTS.md, docs/LOG.md, docs/PRODUCT.md, docs/RESEARCH.md, docs/SUPPORT.md and the relevant plan in docs/superpowers/plans/2026-12-25-homefolio.md. Homefolio 1.0.1 (9.2) is published on GitHub with the updater, after 1.0.0 (8.1). It sends fixed cells to keep gaps, which no phone has confirmed yet. Release builds apply and restore on the owner's report; no agent has observed a write. Start with S16: read docs/RELEASE.md, docs/UPDATES.md and the G1 note in docs/RESEARCH.md, then ask the owner what the update from 8.1 and the first Apply with a gap showed. Never write to a phone yourself: the owner chooses and confirms each change in the Mac app. Never retry a write automatically. Publish nothing without the owner's explicit go.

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

**Codex · handoff complete · main** — S01 is complete at `7cfe6e3`. S02 is partial at `aa61b76`. The owner deferred the VoiceOver listening check. S03 is unclaimed. No parallel work has started.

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

**Codex categories · partial · s07/categories · `e14461d`**

Following the [parallel handoff](#2026-12-25--session-close), compared [category sources](RESEARCH.md#s07-category-sources) with the S01 observations. Folder names suggested a label for three of five invented apps, including both apps named Tickets. They gave no hint for Maps outside the dock. Prefer confirmed local corrections and keep unresolved apps in place. No organizer was built.

**Checks** — `cargo run --locked --offline --bin probe`, Python `plistlib` assertions on the fixture counts and distinct IDs, Markdown links and Git whitespace checks passed. No device or live app lookup. Agreement with actual App Library groups remains unknown.

**For S07** — After S04, exercise the [offline grouping example](PRODUCT.md#three-ways-to-prepare-another-layout) with a full page, missing artwork and ambiguous apps. Keep Travel and the dock fixed and verify one undo restores the input.

### 2026-12-25 — S03

**Codex integrator, model and CI · complete · main · model `481f269` · CI `2de8385`**

Following the [parallel handoff](#2026-12-25--session-close), the model and CI agents worked on separate branches alongside [S07 research](#2026-12-25--s07-category-research). The [draft](../src/lib.rs) uses placement IDs within one immutable [snapshot](../src/snapshot.rs). A move targets a final index in the dock, a page or a folder page. Review shows every net change, including displaced items. The [fixture tests](../tests/draft.rs) retain both Maps placements, two Tickets labels, two widgets from one app, unknown records and inventory-only entries.

**Checks** — `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace` (16 passed, including 10 draft tests) and the [locked CI commands](../README.md#check-the-workspace) passed on the development Mac. A temporary test tried each fixture placement at every list index through the end plus `usize::MAX`. All 40 changes round-tripped through undo and redo. The 212 rejections and 12 no-ops left the layout intact. Ruby YAML checks, relative links, `git diff --check` and `git diff --cached --check` passed.

**CI** — The [workflow](../.github/workflows/ci.yml) uses a [GitHub-hosted Apple silicon Mac](https://github.com/actions/runner-images/blob/main/images/macos/macos-26-arm64-Readme.md) for pull requests and pushes to `main`. No signing credentials. No remote is configured, so the hosted job has yet to run.

**Limits** — Widgets, clips, display-only and opaque records keep their list and index. Simulated widget packing checks capacity. It cannot establish physical coordinates, gaps or hidden pages. There was no phone access, signing or S04 integration. S02's spoken destination check remains deferred.

**For S04** — Connect the [Mac sample](../mac/src/sample.rs) and a read-only adapter to the same draft. Use placement IDs for selection and artwork within a snapshot. Reconcile a fresh read before reusing a placement. Start with the fixture, label approximate positions and keep unrepresentable layouts read-only.

### 2026-12-25 — S04

**Codex integrator, USB and editor · complete · main · integration `284c961`**

Following [S03](#2026-12-25--s03), the [reader](../src/usb.rs) (`9398926`) and [GPUI editor](../mac/src/main.rs) (`af87a30`) were developed in parallel. The [connection](../mac/src/connection.rs) loads a snapshot before its icons, keeps an editable draft across disconnects and compares device, layout, metrics and inventory on recheck. The shared [draft](../src/lib.rs) supplies geometry, previews and one-step undo for multi-selection. See the [walkthrough](../README.md#try-the-mac-prototype).

**Hardware** — The owner authorized read-only USB checks and handled unplug, lock, reconnect and unlock. Ran `target/debug/probe --usb` for the baseline, then temporary read-only checks of the adapter, GPUI connection and integrated offscreen editor. The trusted phone permitted a locked read. All 207 app images were available. Pending edits survived the reconnect and a fresh read, and undo restored the original decoded layout. See [measurements and limits](RESEARCH.md#s04-results). No writes, restores or personal captures.

**Offline checks** — `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace` (28 passed), the [locked CI commands](../README.md#check-the-workspace), `./mac/package.sh`, `codesign --verify --strict target/Homefolio.app`, local Markdown links, `git diff --check` and `git diff --cached --check` passed. Offscreen tests exposed a duplicate hover style that crashed rendering and a drag payload mismatch that ignored drops. Both were fixed. GPUI's test-only support now runs [keyboard, mouse and resize regressions](../mac/src/tests.rs) without a phone.

**For S05** — Start with the [fake phone and preservation checks](RESEARCH.md#the-first-experiment). Prove the recovery copy is usable before sending a change. The editor's recheck and approximate grid cannot establish write safety. No test device has been authorized for writes.

**For S06 and S07** — Use the [offline demo](../mac/src/sample.rs) for integration. It includes a full fourth page, a missing image on page eight, duplicate names, folders and a repeated placement. Placement IDs belong to one snapshot.

### 2026-12-25 — S04 offline recheck

**Codex integrator, USB, editor and connection · partial** — The requested S04 was already merged. The owner clarified the next scope as S05–S07 during verification. The three isolated S04 branches remain separate. Simulations identified missing-attachment and missing-icon errors, vertical navigation beside widgets, and stale OS information after rechecking a matching source.

**Checks** — `cargo test --workspace --locked --offline` passed 28 tests. A temporary `cargo test --locked --offline -p homefolio --test s04_recheck -- --nocapture` tried every ordered pair of fixture placements at every insertion index through the end and at `usize::MAX`. All 183 changes matched the preview and passed undo and redo. All 2,978 rejections and seven no-ops left the draft intact. No hardware access.

**For S04** — Review `s04/check-usb` (`e043842`), `s04/check-editor` (`1c5de1b`) and `s04/check-connection` (`bd45bf8`) before bringing these fixes into a later editor pass. Their targeted offline checks passed. They were not merged or tested together.

### 2026-12-25 — S05–S07

**Codex integrator and three parallel agents · S05 partial, S06 and S07 complete locally · main · integration `41be81f`** — The owner selected the [three-way split](#2026-12-25--session-close). All checks used invented data. No phone access.

- **S05 · USB agent · `s05/simulation` · `aedf876`** — The [tests](../tests/recovery.rs) rehearse the [smallest inspected layout](RESEARCH.md#s05-recovery-simulation), including separate recovery files and a reverse-draft check before sending. Only the fake receives changes. No real confirmation flow, transport or hardware verification.
- **S06 · editor agent · `s06/profiles` · `232d7e3`** — The [picker](../mac/src/profiles.rs) saves named local profiles, displays previews, renames, duplicates and confirms opening as an undoable draft. Version 1 binds saved slots to the exact original source and phone. [Tests](../mac/src/profiles/tests.rs) cover changed inventory and grid, wrong phone, damaged files and unsaved edits.
- **S07 · connection agent · `s07/organizers` · `84d6536`** — The [organizers](../mac/src/organize.rs) group by category into existing destinations or sort by name and local icon color. The [GPUI panel](../mac/src/organizer_panel.rs) previews overflow and retains category corrections separately from layout undo. See [sources and limits](RESEARCH.md#s07-category-sources).

**Integration** — The [draft](../src/lib.rs) validates both previews and complete replacements. Manual moves use the same path. The already locked `ring` crate derives a stable directory name without the raw device ID. `tempfile` provides private atomic profile and category saves and isolates recovery tests. Profile files contain local layout and inventory data. See the [walkthrough](../README.md#try-work-and-weekend-offline).

**Checks** — `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace` (49 passed), the [locked CI commands](../README.md#check-the-workspace), `./mac/package.sh`, `codesign --verify --strict target/Homefolio.app`, `plutil -lint tests/fixtures/phone.plist tests/fixtures/recovery.plist`, relative Markdown links and anchors, `git diff --check` and `git diff --cached --check` passed. A temporary offscreen Metal harness used a private test directory at 610 × 650. One process saved Weekend and Work. A second opened Work, Weekend and Work with six, zero and six changed positions respectively. The hosted workflow remains unrun.

**For S05** — Keep hardware read-only. Before any live attempt, obtain explicit authorization for a disposable test device and a reviewed change. Revisit the [physical checks](RESEARCH.md#the-first-experiment), use a Mac confirmation flow and prove recovery first. Recheck profile switching on hardware when available.

**For S08** — Accept only the selected draft revision and its placement identities. Reuse `Draft::preview_layout` and `Draft::replace_layout` for the six-move example. Keep the persisted profile source and storage key private.

### 2026-12-25 — S08 planning

**Codex · planning complete · main at `2189860` · S08 unstarted** — The owner tried the packaged app, reported it working well and quit. [S06 and S07](#2026-12-25--s05s07) are merged. S08 can proceed offline while S05 remains open.

**For S08** — First agree on one example request and response for the [six moves](../README.md#try-work-and-weekend-offline). Define how the running editor shares one draft with the [local subprocess](RESEARCH.md#packaging-implications), including a share identifier, revision, placement IDs, minimal labels and locations, proposed moves, validation errors and preview. Then use three separate branches and worktrees.

| Proposed owner | Scope and independent check |
| --- | --- |
| Rust proposals · `s08/proposals` | Own proposal handling under `src/` and fixture tests. Reuse [draft validation and preview](../src/lib.rs). Reject stale revisions, invented placements and invalid moves without changing the draft. |
| MCP server · `s08/server` | Own the stdio module, client setup instructions and protocol tests. Use a fake editor until integration. Test malformed requests, instruction-like labels and refusals of direct Apply. Exclude USB, identifiers for the phone, profile files, backups and artwork. |
| Mac editor · `s08/editor` | Own a GPUI sharing and review panel and its interaction tests. Use a sample proposal. Start with sharing off, explain possible forwarding to a model provider, support revocation and let the user accept or dismiss the preview. |

**Integrator** — Own shared entry points, Cargo files, the connection between processes, packaging and the log. Use separate Cargo target directories for concurrent builds to avoid reusing another worktree’s test binary. Recheck the share and revision at acceptance, including after manual edits, undo, profile switches or revocation. Run the [S08 completion checks](superpowers/plans/2026-12-25-homefolio.md#s08--let-an-mcp-client-propose-a-layout) with a compatible client. Compare the client and editor previews, preserve the dock and Travel, save the accepted draft as Work and verify one undo. Run the workspace and packaging checks on the merged result.

**Later** — Keep the [S04 fixes](#2026-12-25--s04-offline-recheck) separate from S08. The keyboard branch touches the editor entry point. [S09](superpowers/plans/2026-12-25-homefolio.md#s09--automate-signing-and-notarization) needs the bundled S08 entry point, release destination and signing access. S10 needs signed candidates from S09.

**Checks** — Compared the roadmap, handoff and product brief with `git status --short --branch`, `git log -8 --oneline`, `git branch --no-merged main` and `git remote`. Only the three S04 follow-ups are unmerged. Checked relative Markdown links and anchors and ran `git diff --check` and `git diff --cached --check`. Documentation only. No app, hardware or Rust checks repeated.

### 2026-12-25 — S08

**Codex integrator and three parallel agents · complete offline · main · integration `2848998`** — Following [S08 planning](#2026-12-25--s08-planning), the team agreed on the share, revision, placements and six final positions at `d9878c1`. Each branch used its own worktree and Cargo target. The [setup guide](MCP.md) includes the example request and client configuration.

- **Proposals · `s08/proposals` · `c40e453`** — The [Rust proposal code](../src/proposals.rs) filters labels and positions, builds one validated layout and previews displaced items. It checks the share and revision again before one undoable replacement.
- **Server · `s08/server` · `1d5ef9b`** — The [stdio server](../mac/src/mcp.rs) exposes only `read_draft` and `propose_moves`. The app executable handles `--mcp` before starting GPUI.
- **Editor · `s08/editor` · `953f200`** — The [panel](../mac/src/sharing.rs) starts with sharing off. It explains forwarding, shows the same changes and lets the reviewer accept, dismiss or revoke. The [local socket](../mac/src/bridge.rs) serves only the shared offline draft. Serde and serde_json handle the payloads and ring generates a fresh share ID. All were already locked.

**Client check** — A temporary `cargo test --locked --offline -p homefolio-mac packaged_python_mcp -- --nocapture` harness paired the packaged executable with Python MCP SDK 1.29.0 and a GPUI test window. The [recorded results](RESEARCH.md#s08-results) cover malformed requests, a fabricated item, instruction-like text, a simultaneous manual edit, direct Apply refusal, revocation, the six changes, saving Work and one undo. The [retained tests](../mac/src/bridge/tests.rs) exercise the local socket and reopening Work without Python. Run `cargo test --locked --offline -p homefolio-mac bridge::` with local Unix socket access. The sandbox blocked binding. The first socket test also waited for the full response before reading and stopped at 8 KiB. Running the client concurrently resolved that failure.

**Checks** — `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace` (62 passed), the [locked CI commands](../README.md#check-the-workspace), `./mac/package.sh`, `codesign --verify --strict target/Homefolio.app`, `plutil -lint tests/fixtures/phone.plist tests/fixtures/recovery.plist`, relative Markdown links and anchors, `git diff --check` and `git diff --cached --check` passed. No phone, model provider, release credentials or hosted CI. S02 and S05 remain open.

**For S09** — Confirm the release destination, identity and signing access. Repeat the [Work example](MCP.md#try-the-work-example) on the installed signed candidate, including its `Contents/MacOS/Homefolio --mcp` invocation, on a clean Mac. The current signature is ad hoc.

### 2026-12-25 — S08 startup feedback

**Codex · complete · main** — The owner reported no visible startup confirmation. The bundled server answered initialization and listed both tools, but the editor hid the MCP control during a phone read or with a phone layout loaded. The [toolbar](../mac/src/board.rs) now keeps **MCP server** and **⌘K** available. The [panel](../mac/src/sharing.rs) can check server startup and tool discovery with sharing off. It shows the last requested revision when a client reads the sample. Phone drafts remain private.

**Checks** — Reproduced the missing button, unchanged activity label and silent Terminal startup. Ran `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace` (64 passed with local socket access) and `cargo build --locked --offline -p homefolio-mac`. Staged an ad hoc signed bundle and replaced just the executable to preserve the open editor. `codesign --verify --strict target/Homefolio.app` passed. A temporary `cargo test --locked --offline -p homefolio-mac packaged_status_check -- --nocapture` used the built app path in place of the test runner and clicked Test server at 610 × 650. Both tools appeared with no draft access. A pseudo-terminal received the startup message on stderr. Piped JSON-RPC got clean stdout and no stderr. Opened the updated build with `open -n target/Homefolio.app`. Markdown links and Git whitespace checks passed. No phone or model provider was used.

**For S09** — Include [Test server](MCP.md#check-the-server) in the installed app check before testing with a separate client.

### 2026-12-25 — S08 sample access

**Codex · complete locally · main** — The owner could run Test server but could not find Share sample draft. The phone view only offered the test. [Open offline sample](MCP.md#check-the-server) now opens a separate [editor window](../mac/src/main.rs) on the sample's sharing panel. Sharing still requires explicit opt-in. Closing the sample leaves the original editor running.

**Checks** — The [GPUI regression test](../mac/src/connection.rs) reproduced the missing action during a simulated read at 610 × 650. After the fix, the sample started unshared, could be shared separately and closed without losing the source window’s two changed positions. `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace` (64 passed with local socket access), `cargo build --locked --offline -p homefolio-mac`, relative Markdown links and Git whitespace checks passed. Staged and verified the ad hoc bundle, replaced only the executable and ran `codesign --verify --strict target/Homefolio.app`. No phone access. Codex discovered both tools. Test server alone leaves sharing off.

**For S09** — In the installed app, check that closing the sample revokes its share and leaves the other window's edits intact.

### 2026-12-26 — S04 follow-ups

**Codex · complete · main · integration `f7574d8`** — Reviewed and merged all three branches from the [offline recheck](#2026-12-25--s04-offline-recheck). A lost USB attachment reports a disconnect. Missing icons leave placeholders and the next image still loads. Vertical arrows use the displayed cells beside widgets. A matching recheck refreshes the OS label while retaining the draft.

**Checks** — `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace` (66 passed with local socket access), `cargo build --locked -p homefolio-mac` and `cargo run --locked --offline --bin probe` passed. The sandbox initially denied socket binding in six MCP tests. A temporary `cargo test --locked --offline -p homefolio-mac label_across_rechecks` substituted two reads of the same fixture with different OS labels. The second label appeared, both changed dock positions survived and undo restored the layout. Rebuilt and checked the test list after removing the temporary harness from the build. No phone access.

**For S09** — Use the [S08 checks](#2026-12-25--s08-sample-access) on the installed candidate. The USB fixes were tested with invented responses only.

### 2026-12-26 — S09

**Codex · partial · main** — The owner selected Apple silicon, macOS 26+, `com.homefolio.app`, [public source](https://github.com/astings/homefolio) and private Actions artifacts in a separate copy. Reattributed the local history to the owner's personal GitHub profile before the initial push. All prior file trees matched. The original history stays in a local Git bundle. Only main was pushed.

**Rehearsal** — The [operator guide](RELEASE.md) separates Apple and GitHub setup from [repeatable CI](../.github/workflows/rehearsal.yml). A protected private main runs checks and builds without credentials. A fresh runner imports one Developer ID Application identity, signs, submits, checks the notary log and staples the app. A separate step verifies a fresh extraction, tests the bundled MCP server and stages the ZIP, notes and checksum. Public CI checks the development bundle without signing secrets.

**Local checks** — macOS 27.2.1, Xcode 27.3. Ran `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace` (66 passed with local socket access), the [locked CI commands](../README.md#check-the-workspace) and [local rehearsal](RELEASE.md#check-packaging-locally). Verified arm64, macOS 26.0 minimum, hardened runtime and both MCP tools on the ad hoc build and its extracted ZIP. An empty environment failed before signing. With Launch Services access, `xcrun stapler validate` rejected the unstapled app with exit 65. No candidate reached `dist/`. Bash syntax, Ruby YAML assertions, relative links, local commit references and Git whitespace checks passed.

**Simulation** — A temporary shell harness used fake keychain, signing, Apple service and policy responses alongside real packaging, signature and MCP checks. Each missing secret, a different team, changed plist, rejected submission, warning or policy failure stopped the affected check. Simulated success produced notes and a ZIP that passed `shasum -a 256 -c SHA256SUMS`. No real Developer ID signature, Apple submission, private CI run, clean Mac or phone access.

**For S09** — The [S08 installation checks](#2026-12-25--s08-sample-access) remain open. The owner requested preparation only for the private copy. Confirm the Apple team and account role, arrange the protected environment with the owner, then follow the [download checklist](RELEASE.md#check-the-downloaded-candidate). S10 still needs a verified signed candidate.

### 2026-12-26 — S09 local signing

**Codex · partial · main** — Following [S09](#2026-12-26--s09), the owner authorized creation of a private staging copy at `39c3238`. Its Mac CI passed. The `macos-rehearsal` environment allows only the main branch. GitHub returned 403 when enabling branch protection. Confirmed main remained unprotected, disabled signing in the private copy and confirmed public signing stayed disabled. No secrets uploaded. The owner chose [local signing and notarization](RELEASE.md#sign-and-notarize-on-this-mac) and deferred private CI.

**Local checks** — Ran `MACOSX_DEPLOYMENT_TARGET=26.0 cargo build --locked --offline --release -p homefolio-mac`, `./mac/package.sh --candidate 1.1`, `./mac/sign.sh --local`, `codesign --verify --strict target/candidate/Homefolio.app` and `./mac/check-mcp.sh target/candidate/Homefolio.app`. The owner approved the Keychain prompt. Verified Developer ID Application, timestamp, hardened runtime and both MCP tools. The signed executable was built from `39c3238`. No exported certificate or password was needed.

**Simulation** — The Terminal script uses Apple's native Keychain prompt and requires confirmation before submission. An Expect harness with invented responses checked the new profile and existing profile paths, cancellation, acceptance and checksum. The CI simulation also covered missing credentials, a mismatched team, rejection, warning, duplicate submission and policy failure. Bash syntax, workflow assertions, relative links and Git whitespace checks passed.

**For S09** — The [Terminal helper](../mac/notarize.command) was opened for the owner. The signed app passed its local checks. Apple acceptance and staging remain unverified. Check for an existing submission before running the helper. Keep private CI disabled until branch protection is available. The [clean Mac check](RELEASE.md#check-the-downloaded-candidate) and authorized phone read are still outstanding.

### 2026-12-26 — S09 local notarization

**Codex · partial · main** — The owner completed the [local signing follow-up](#2026-12-26--s09-local-signing). Apple's result and log both reported **Accepted** with zero issues. The submission ID and submitted archive digest matched the log. The private output in `dist/` contains `Homefolio-0.1.0-1.1-arm64.zip`, `SHA256SUMS` and `NOTES.md` for `39c3238`. No new submission or publication.

**Checks** — On the development Mac running macOS 27.2.1, ran `shasum -a 256 -c SHA256SUMS` in `dist/` and extracted the final ZIP into a fresh temporary directory with `ditto -x -k`. Verified arm64, macOS 26.0 minimum, bundle ID, version, executable match, Developer ID Application signature, timestamp and hardened runtime. On that copy, `codesign --verify --strict`, `xcrun stapler validate`, `syspolicy_check distribution`, `spctl --assess --type execute --verbose=4` and `./mac/check-mcp.sh` all passed. Gatekeeper reported Notarized Developer ID. The server returned the expected version and both tools. No phone access.

**For S09** — Keep the existing ZIP intact and follow the [clean Mac checklist](RELEASE.md#check-the-downloaded-candidate) using a private download. Installed USB and MCP verification and a protected private CI rehearsal remain open.

### 2026-12-26 — S09 private CI

**Codex · partial · main** — The owner opened the [build 1.1 ZIP](#2026-12-26--s09-local-notarization) and confirmed the app worked. The clean Mac, installed MCP and authorized USB checks are still open. GitHub returned 403 for private branch protection. The private repo has one writer, its owner. Public signing remains disabled.

**Build** — At `b9240e1`, [manual CI](../.github/workflows/ci.yml) on private main runs workspace checks, builds the release executable and tests the packaged MCP server without Apple credentials. The [local helper](../mac/finish-ci.sh) checks the source commit and artifact digest before signing in an isolated checkout. The first local build number `1.1` is reserved.

**Simulation** — With a temporary Git repository, synthetic artifact and stubbed GitHub CLI, a wrong source, branch, trigger, workflow, commit, run result or digest stopped the helper. A valid run reached the simulated Apple step once. Repeating the same attempt stopped before signing. Bash syntax, workflow assertions, relative links and Git whitespace checks passed.

**Real run** — Private run `51988096491` passed formatting, Clippy, workspace tests, development and release packaging and MCP. Verified the artifact's SHA-256, arm64 architecture and minimum macOS 26.0. Ran `./mac/finish-ci.sh 51988096491` on the Mac. Apple accepted build **4.1** with zero issues. The submission ID and submitted archive digest matched the log. The local Keychain held the credentials throughout. No signed ZIP was uploaded to GitHub.

**Verification** — Independently extracted the final ZIP with `ditto -x -k` and checked the executable against the signed app, version, bundle ID, Developer ID signature, hardened runtime and timestamp. Ran `codesign --verify --strict`, `xcrun stapler validate`, `syspolicy_check distribution`, `spctl --assess --type execute --verbose=4` and `./mac/check-mcp.sh`. All passed on the development Mac. Preserved the ZIP, notes and checksum outside Cargo's target directory in `dist/ci-51988096491-1/`. Ran `shasum -a 256 -c SHA256SUMS` there and in the original `dist/`. Both passed.

**For S09** — Use the [download checklist](RELEASE.md#check-the-downloaded-candidate) with build 4.1. No phone was accessed. The [private CI and Keychain path](RELEASE.md#optional-private-build-with-local-signing) is verified. Hosted signing remained disabled in both repositories during this run. No signing secrets were uploaded.

### 2026-12-26 — S09 GitHub draft release

**Codex · partial · main** — The owner chose one public repository with manual signing and an unpublished draft. This supersedes the earlier requirement to keep public signing disabled. Private staging remains unchanged. The owner is the only writer. Configured the `macos-signing` environment for the main branch only and enabled [Mac draft release](../.github/workflows/rehearsal.yml) at `fb0e01d`. See the [operator guide](RELEASE.md).

**Simulation** — The [Terminal helper](../mac/setup-signing.command) was exercised with a synthetic certificate, hidden inputs and a stub GitHub CLI. Checked cancellation, all five secret destinations and rejection of missing branch restrictions. The system Bash continued past a failed standalone conditional under `set -e`, so signing guards now exit explicitly. Tested the [draft helper](../mac/draft.sh) with fake release responses. A different actor, ref, event, repository, commit, damaged download or published release stopped the affected operation. The simulated success removed the temporary file and verified all three final assets.

**Hosted checks** — Confirmed the five expected secret names in the main-only environment and zero repository secrets. Dispatched [run 51989910987](https://github.com/astings/homefolio/actions/runs/51989910987) against `fb0e01d`. Both this build and ordinary CI were queued for Mac runners at handoff. Bash syntax, workflow assertions, missing-credential failure, Markdown links and Git whitespace checks passed.

**For S09** — Main is available for UI1. Monitor the existing run at its original commit. Verify the three downloaded draft assets and anonymous access restrictions before the clean Mac checks. Keep the draft unpublished. No device access.

### 2026-12-26 — UI1 Phase 1 canvas

**Claude · committed as `4891954` · `ui/phase1-canvas` in `.claude/worktrees/ui-phase1`** — The owner asked for a design review, chose the continuous strip from three [prototypes](https://claude.ai/artifact/FpxaMKHNApg7BvwnpxCWQG) and asked for a zoom slider, the dock in every page and bare screens. The [board](../mac/src/board.rs) now draws every page as an iPhone-shaped screen in one horizontally scrolling strip, with page dots and zoom in a footer, a single toolbar in the title bar, shared colour tokens and a floating status message. The status bar, second navigation bar and page-group paging are gone. **Discard all…** moved into the review. A [local wallpaper](../README.md#try-the-mac-prototype) can be chosen or dropped. No model, USB, MCP or packaging change.

**Checks** — `cargo fmt --all --check`, `cargo clippy --locked --offline --workspace --all-targets -- -D warnings` and `cargo test --locked --offline --workspace` (66 passed with local socket access) passed. A temporary main-thread harness with `--features gpui/test-support,gpui_platform/test-support` rendered offscreen Metal screenshots at 1280 × 800, 1000 × 760, 900 × 700 and 620 × 650 in light and dark appearance, covering selection, an open folder, review, find and 50% zoom. The harness was removed. Not run: `./mac/package.sh`, the installed app, a real window with traffic lights, trackpad scrolling, the file picker, a dropped image and a phone.

**Limits** — Only the active page's dock copy takes keyboard focus. Edge scrolling during a drag advances only while the pointer moves. The status message can cover a page caption. Widgets, page order, a shelf and unplaced apps still need the model changes planned as Phase 2. Panels and the paged review are unchanged apart from colours.

**For S09** — This branch changes the window to a transparent title bar. Recheck the packaged window chrome after merging. The owner has not asked for a merge yet.

### 2026-12-26 — UI1 Phase 2 shelf, App Library, widgets and page order

**Claude · committed as `ef12843` · `ui/phase1-canvas` in `.claude/worktrees/ui-phase1`** — The owner asked for Phase 2 after Phase 1. The [model](../src/snapshot.rs) gained two lists that are not part of the phone layout: `Library` holds installed apps on no page and accepts apps only, and `Shelf` parks apps, folders and widgets. `materialize` leaves both out. Widgets now move between pages and the shelf. Fixed records keep their index and move only with a whole page. `Draft::move_page` reorders pages as one undoable edit. The [board](../mac/src/board.rs) shows the App Library on the left (**⌘L**) and the shelf on the right (**⇧⌘L**), and a page caption can be dragged onto another page (**⌥⌘←** and **⌥⌘→** from the keyboard). **Wallpaper** moved to the footer. The [USB read](../src/usb.rs) asks for display names and strips them from the compared inventory, so saved profiles still match. Profiles saved before this change still open. MCP does not share either new list and treats widgets as not movable.

**Checks** — `cargo fmt --all --check`, `cargo clippy --locked --offline --workspace --all-targets -- -D warnings`, `cargo test --locked --offline --workspace` (68 passed with local socket access) and `git diff --check` passed. A temporary main-thread harness rendered offscreen screenshots at 1280 × 800 and 700 × 800 with both panels open. The harness was removed. Not run: `./mac/package.sh`, a real window, a real drag of a page caption or onto a panel, and any phone. Everything about the App Library and names is simulated. See the [limits](RESEARCH.md#simulated-checks-and-limits).

**Limits** — With both panels open below about 760 points wide, the page is clipped at the right edge. Pages cannot be added or deleted. Widgets on the shelf draw as a single cell. Phase 3 (reflow animation, native menus, sheets, scrolling review) has not started.

**For S05** — Apply must stop while the shelf holds anything and must present App Library moves as removals from the Home Screen. Neither has been tried on a device. See [applying a draft](PRODUCT.md#applying-a-draft).

### 2026-12-26 — UI1 Phase 3 menus, sheets, search field and motion

**Claude · committed as `230e9d7` · `ui/phase1-canvas` in `.claude/worktrees/ui-phase1`** — The owner asked for Phase 3 after Phase 2. The [app](../mac/src/main.rs) now installs a native menu bar and key bindings. Each command replays the keystroke the key handler already accepts, so menus, bindings and keys share one rule set. Profiles, Organize and the MCP panel open as sheets over the dimmed pages. The review is a sheet under the live toolbar with one scrolling list in place of pages. The [board](../mac/src/board.rs) gained a search field with a caret, match count, clear and step buttons, a right-click menu on icons and page captions, and a 260 ms slide for icons that an edit moves within their list. Reordering inside the App Library or the shelf no longer counts as a [change](../src/lib.rs).

**Checks** — `cargo fmt --all --check`, `cargo clippy --locked --offline --workspace --all-targets -- -D warnings`, `cargo test --locked --offline --workspace` (69 passed with local socket access) and `git diff --check` passed. A temporary main-thread harness rendered the review, three panels, the search field and the icon menu offscreen at 1100 × 760 in light and dark appearance. The harness was removed. Not run: `./mac/package.sh`, a real window, the real menu bar, a real secondary click, the slide in motion and any phone.

**Limits** — Icons slide after an edit lands. They do not yet make room while a drag hovers. The search field is key-driven with the caret fixed at the end and no input method editor. An edit made during a slide starts the next slide from the resting cell. The menu bar has no Hide, Services or Window menu. Menu items are not disabled when a command cannot run.

**For S09** — The packaged app now has a menu bar. Recheck Quit, Close Window and the shortcuts in the signed bundle. The owner asked for a merge into main after Phase 3. Codex handed over main, and main was merged into this branch before the fast-forward. The packaged build, signing and the draft release were not rerun with the UI1 changes.

### 2026-12-26 — S09 hosted keychain

**Codex · partial · s09/hosted-keychain** — [Ordinary CI](https://github.com/astings/homefolio/actions/runs/51990301298) passed. The [first draft run](https://github.com/astings/homefolio/actions/runs/51989910987) timed out waiting for a runner. Attempt 2 at `fb0e01d` passed the build, draft transfer, checksum and removal of the temporary file. Anonymous draft access returned 404. Import succeeded but codesign could not find the identity. No Apple submission. Draft 5.2 is empty.

**Checks** — Based on the [runner setup](https://docs.github.com/en/actions/how-tos/deploy/deploy-to-third-party-platforms/sign-xcode-applications), [signing](../mac/sign.sh) now adds the temporary keychain to the disposable runner's search list. A simulation rejected a self-hosted runner and a mismatched team, reproduced the failed lookup and passed signing, mock notarization and cleanup with the new lookup. Bash syntax, workflow assertions, relative links and whitespace checks passed.

**For S09** — Use the next verified draft for the [clean Mac checklist](RELEASE.md#check-the-downloaded-candidate), including the UI1 menu checks above. Leave drafts unpublished.

### 2026-12-26 — S09 verified draft

**Codex · partial · main** — [Hosted run 51995056962](https://github.com/astings/homefolio/actions/runs/51995056962) at `d0fcbbf` includes the merged UI1 changes. The first attempt and both ordinary CI attempts on this commit were cancelled before a runner started. The second release attempt passed formatting, Clippy, workspace tests, release build, draft transfer, signing, Apple acceptance with a clean log, stapling and verification. [Ordinary CI on the UI1 merge](https://github.com/astings/homefolio/actions/runs/51991752124) also passed. No device access.

**Download** — Downloaded the ZIP, notes and checksum for **Homefolio 0.1.0 (6.2)** from [Releases](https://github.com/astings/homefolio/releases) to `dist/draft-6.2/`. Matched all three SHA-256 digests and the source commit. Ran `shasum -a 256 -c SHA256SUMS`, extracted the ZIP with `ditto` and verified arm64, macOS 26.0, bundle ID, version, Developer ID, timestamp and hardened runtime. On the development Mac, `codesign --verify --strict`, `xcrun stapler validate`, `syspolicy_check distribution`, `spctl --assess --type execute --verbose=4` and `./mac/check-mcp.sh` all passed.

**Privacy and tag** — The release run created zero Actions artifacts. GitHub returned 404 for anonymous API requests to the draft and each asset. The final draft edit initially cleared its proposed tag. Supplying the tag and commit explicitly retained `v0.1.0-build.6.2` and all verified digests on the unpublished draft. Applied the same edit to the [helper](../mac/draft.sh) and checked it with a simulated run. Removed the empty 5.2 draft. Only the verified draft remains.

**For S09** — Open the draft as the owner and follow the [installation checklist](RELEASE.md#check-the-downloaded-candidate) on a clean Mac. Check the UI1 shortcuts, Quit and Close Window in the installed app. Preserve the ZIP and keep the draft unpublished.

### 2026-12-26 — S10 private updates

**Codex integrator and three agents · partial · `s10/updates` in `.claude/worktrees/s10`** — Started from `b595bd6` while UI2 worked separately. The [Mac bridge](../mac/updates.m) and [restart checks](../mac/src/updates.rs) landed in `efa6104`. Merged packaging (`90be382`), feed (`b14ff2d`) and private promotion (`f3e22b5`) at `a9665cc`. [Manual CI](../.github/workflows/rehearsal.yml) and integration checks landed in `02cbdc8`. Daily checks require opt-in and users confirm installations. Default drafts omit Sparkle. The [runbook](UPDATES.md) keeps promotion to a private HTTPS directory separate from the owner-only CI draft.

**Checks** — `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo clippy --workspace --all-targets --locked --all-features -- -D warnings`, `cargo test --workspace` and `cargo test --workspace --locked --offline --all-features` passed (71 tests in each suite with local MCP sockets). Six baseline MCP tests required socket access. Linking Sparkle only for the app fixed loading the unbundled test runner. Ran the [local rehearsal](UPDATES.md#check-locally-without-release-credentials), `./mac/package.sh`, `./mac/check-mcp.sh target/Homefolio.app`, Bash syntax checks, Ruby workflow assertions, relative Markdown links and Git whitespace checks. Missing Apple credentials stopped signing. `./mac/stage.sh` rejected the unstapled candidate with exit 65 and no `dist/`.

**Evidence** — See [Sparkle observations](RESEARCH.md#s10-update-rehearsal). Verified a full ad hoc Homefolio ZIP with an ephemeral key. A temporary GitHub stub exercised both draft paths, wrong actor and damaged assets. A separate disposable test app on loopback preserved 7.1 after interrupted and tampered downloads and launched 8.1 after a valid update. The [withdrawal test](../tests/publish.sh) exercised A → B → A on disk with simulated policy checks. No clean Mac, installed Homefolio upgrade, existing profile or recovery data migration, hosted S10 run, real credentials, notarization submission, publication or phone access.

**For S09 and S10** — Keep the [verified 6.2 draft](#2026-12-26--s09-verified-draft) for S09. It lacks Sparkle. For S10, review the combined editor after UI2 integration, confirm the staging host and key with the owner, then rehearse two new signed candidates on a clean Mac. Repeat the failure, withdrawal and preservation checks. S02, S05, S09 and public release authorization remain open.

### 2026-12-26 — UI2 free placement, pages and the phone wallpaper

**Claude · complete, simulated only · `ui/free-grid` in `.claude/worktrees/ui-grid` · not merged** — The owner asked for apps placed anywhere with gaps and locked positions, movable widgets with a preview of the cells they land on, one row down made easy and widgets that look like more than a bundle name, a swap on drop, the iPhone's wallpaper if possible, and adding, removing and moving pages. The owner decided that a widget dropped on apps sends them to the cells it left and then the nearest empty cells, and that locked placement is the only rule, with **Close gaps on this page** on request. See the [approved design](superpowers/specs/2026-12-26-free-grid-design.md). The owner has not asked for a merge.

**Result** — Pages now store gap entries, so every empty cell is a drop target. One rule in the [model](../src/lib.rs) decides drag, keyboard and MCP moves: place on an empty cell, swap with an item, refuse an app dropped on a widget. A [grid module](../src/grid.rs) holds the cell arithmetic. The [board](../mac/src/board.rs) adds **⌘** arrows, **Close gaps on this page**, an outline of where a move lands, a dashed lock outline for a refusal, widget cards tinted from the owning app and a widget drag within its own tile. Pages can be added, deleted and dragged with an insertion bar. Deleting a page sends its items to the shelf. A page holding a protected record cannot be deleted. After a read, the app requests the phone's wallpaper once, keeps a copy for that phone and shows it unless a picture chosen on the Mac exists. Profiles store empty cells and page lists. Older profiles open packed. MCP page positions are entry indexes. See the [MCP guide](MCP.md#inspect-the-calls).

**Process** — One implementer subagent per task, one whole-branch review and one fix pass. The owner asked for this lighter process during Task 1. The review found four Important issues, all fixed: a wallpaper failure ended a working read, a protected record could be written at a different place when an item before it left the page (now refused), a widget could not be dragged one row down by mouse, and the organizer failed around a protected record.

**Checks** — `cargo fmt --all --check`, `cargo clippy --locked --offline --workspace --all-targets -- -D warnings`, `cargo test --locked --offline --workspace`, `git diff --check` and `git diff --cached --check` passed at the closing commit. Offscreen Metal screenshots from a temporary main-thread harness covered the widget outline, a refusal, the shelf and a drag within a widget's own tile. The harness was removed. The wallpaper tests use a fake SpringBoard stream. No phone was accessed in this session. Not run: `./mac/package.sh`, the packaged or signed app, a real window, a real mouse drag, the real menu bar, the wallpaper read on hardware and the reconnect after a wallpaper timeout. The wallpaper bound of 4096 px and 16 MiB is a guess to check at the first authorized read. See the [limits](RESEARCH.md#simulated-checks-and-limits).

**Behaviours to know** — Dragging onto a folder always puts the app inside it, and **Shift-Return** swaps with the folder. Adding or deleting a page lists every item on later pages as changed in the review, because their page numbers change. **Use iPhone wallpaper** removes the picture chosen on the Mac without asking. A widget now matches a search for its owning app's name. A protected record blocks edits that would change its written place.

**Decision or blocker** — Tidy item T2 is not done: folding the widget name fallback into `layout::name` needs a `Cow` return type across about 40 call sites. The owner can resolve three things: authorize a read-only USB check of the wallpaper, look at the app in a real window, and decide on a merge. Nothing else depends on them. S09 is unaffected and its next action stands.

**For S05** — Gaps and empty pages are editor-only. `materialize` writes page items in reading order without gaps and writes an empty page as an empty list. None of this has been tried on a device. Treat the layout the editor shows as a draft that may differ from what iOS keeps, and include empty cells and an empty page in the first physical comparison.

### 2026-12-26 — UI2 owner round 2

**Claude · complete, simulated only · `ui/free-grid` · not merged** — The owner ran the branch in a real window, read their own iPhone over USB (read only, their choice) and reported six problems: ghost icons in the phone wallpaper, no way to insert between apps, a tiny drag preview off the cursor for widgets, a recheck that could replace work without warning, icons appearing one by one, and a hard-to-find **Delete page**.

**Result** — Dropping on the left or right quarter of an app or folder now inserts before or after it and shifts the following items up to the first empty cell, skipping widgets and protected records (`Draft::proposed_insert` and `Draft::insert_items` in the [model](../src/lib.rs)); the middle still swaps, and **⌥Return** inserts. This revises the earlier "locked only" decision in the [design](superpowers/specs/2026-12-26-free-grid-design.md#2-drop-rules). The drag preview is the tile itself at its size on screen, kept at the grab offset, and a widget lands by its card's top-left cell. Each page caption has a **…** menu button, **⌘Delete** deletes the active page, and a page that cannot be deleted says why. Reading or rechecking over edits or undo history asks first. A new layout shows one loading indicator until its icons arrive or 8 seconds pass. The phone's wallpaper preview shows only as a heavy blur of its colours, behind **Use iPhone colours**.

**Hardware observation (owner, not an agent test)** — On 2026-12-26, iPhone17,1 with iOS 27.2.1: a read-only USB read worked in the real window and the wallpaper request returned an image that is a Home Screen preview with the icons drawn in. Recorded in [research](RESEARCH.md#simulated-checks-and-limits). No agent accessed a phone in this round.

**Checks** — `cargo fmt --all --check`, `cargo clippy --locked --offline --workspace --all-targets -- -D warnings`, `cargo test --locked --offline --workspace` and `git diff --check` passed. A temporary offscreen render harness checked the insert bar, the widget drag card, the page menu, the blurred wallpaper (from an invented picture), the loading state and the read prompt; it was removed. Not run: a real window, a real read, the packaged app.

**Next** — The owner tries the branch again in a real window and decides on a merge. S09 is unaffected.

### 2026-12-26 — UI2 owner round 3

**Claude · complete, simulated only · `ui/free-grid` · not merged** — The blurred Home Screen preview from round 2 showed colours only. With the owner's authorization, a temporary read-only probe asked their iPhone (iOS 27.2.1) for five wallpaper images over SpringBoard. It was not run by this agent, wrote nothing to the phone, and was deleted without being committed.

**Result of the probe** — Only the Lock Screen preview (`getWallpaperPreviewImage` with `lockscreen`) is the current wallpaper photo: sharp, no icons, with the status bar, date, clock and home indicator drawn in. The direct wallpaper data is a stale stock image, and `getLockScreenWallpaperPNGData` closed the connection. See the [table in research](RESEARCH.md#observed-on-hardware-2026-12-26-one-phone).

**Change** — `Phone::wallpaper` in the [USB module](../src/usb.rs) asks for the Lock Screen preview first and falls back to the Home Screen one, with the same timeout, bounds, error mapping and reconnect; a fresh request after a reconnect never reads the old stream. The [board](../mac/src/board.rs) keeps one preview per phone. A Lock Screen preview shows sharp, with the existing blur from [art](../mac/src/art.rs) over the top 26 % (fading out by 34 %) and the bottom 3 %, behind **Use iPhone wallpaper**. The Home Screen fallback stays fully blurred, behind **Use iPhone colours**. A phone with different Lock Screen and Home Screen wallpapers shows its Lock Screen one; the editor cannot tell.

**Checks** — `cargo fmt --all --check`, `cargo clippy --locked --offline --workspace --all-targets -- -D warnings`, `cargo test --locked --offline --workspace` and `git diff --check` passed. The fake SpringBoard test covers lock first, the fallback, timeouts and broken streams. A GPUI test checks an invented striped picture: no edge at 10 % of the height, full contrast at 60 %. A temporary test rendered an invented 1206 × 2622 picture with a bright clock block to check the look, and was removed. No agent accessed a phone. Not run: the new read on hardware, a real window.

**Next** — The owner reads their phone again in a real window, checks that the clock is hidden on their Lock Screen, and decides on a merge. S09 is unaffected.

### 2026-12-26 — ICON1 app icon in the bundle

**Claude · partial · `ui/free-grid` in `.claude/worktrees/ui-grid` · not merged** — The owner asked to include the approved icon in the build, following the handover note in [`mac/icon`](../mac/icon/HANDOVER.md). The assets were copied from the main checkout, where they were untracked, and are now tracked on this branch. [`Info.plist`](../mac/Info.plist) names `AppIcon`, and [`package.sh`](../mac/package.sh) copies `AppIcon.icns` into `Contents/Resources` before signing, for every build. The artwork and PNGs are unchanged.

**Checks** — Ran on the development Mac: `iconutil -c icns` rebuilt the file from the iconset and `iconutil -c iconset` read all ten sizes back. `./mac/package.sh`, the resource file test, `plutil -extract CFBundleIconFile raw`, `codesign --verify --strict target/Homefolio.app` and `./mac/check-mcp.sh target/Homefolio.app` passed, and `open target/Homefolio.app` started the app. No Rust changed since the round 3 checks. Not seen by the agent: the icon in the Dock, Finder icon and list views and Get Info, in light and dark appearance. Not run: `package.sh --candidate`, signing, notarization or any release step. The S09 draft, `dist/` and `target/candidate/` were not touched.

**Decision or blocker** — The owner needs to look at the Dock and Finder. A shrunken icon on a grey plate, cropping or a double border means macOS treats the file as non-conforming, and the Icon Composer route needs the owner's decision. The untracked copy of `mac/icon/` in the main checkout will block a merge of this branch until it is removed there.

**For S10** — `s10/updates` rewrites the same part of `package.sh`. The icon copy sits right after the executable is installed and outside any conditional. Keep it there when the two are merged.

### 2026-12-26 — UI3 folders

**Claude · complete, simulated only · `ui/free-grid` in `.claude/worktrees/ui-grid` · not merged** — The owner tried the UI2 build in a real window with their own phone, said "This is pretty good", and asked for more graceful folder handling. From five propositions the owner chose four: the open folder as a panel that leaves the pages and the rest of the screen visible, create, rename and dissolve, clearer folder tiles, and an organizer that can create folders. A folders tab in the side panel was not chosen. The owner has not asked for a merge. See the [design](superpowers/specs/2026-12-26-free-grid-design.md#6-folders).

**Result** — The [model](../src/lib.rs) creates, renames and dissolves folders, each as one undo step, and drops a folder when its last app leaves (`308bbe7`). The [editor](../mac/src/folder.rs) opens a folder as a floating panel beside its tile with the pages left usable, creates folders from a selection, **⌥⌘N** or an Option-drop, renames in the panel title, ungroups from the right-click menu, draws a count badge and a hover preview, opens the panel for a search match in a folder, and lists folder edits in the review (`2669de0`). Profiles are format version 3 and keep created, renamed and removed folders (`7ff2af1`). The [organizer](../mac/src/organize.rs) gained **New folders** in the category grouping: each category with at least two apps in scope becomes a folder at its first app's place, built through `Draft::create_folders` in one undo step (`0e9690c`). See the [controls](../README.md#try-the-mac-prototype).

**Decisions** — A plain drop of an app on an app still swaps, and an Option-drop creates a folder. An emptied folder disappears. Ungrouping sends the apps to the next empty cells, then to the shelf. A drop on a closed folder appends to its last page.

**Process** — Three implementer subagents in sequence (model, editor, organizer and documents), with no separate review. The editor part wrote its tests after the code. It found and fixed a bug where a drag released over the folder panel was cancelled.

**Checks** — `cargo fmt --all --check`, `cargo clippy --locked --offline --workspace --all-targets -- -D warnings`, `cargo test --locked --offline --workspace` (Mac crate 71 passed, model folder tests 12 passed) and `git diff --check` passed. Offscreen renders from a temporary harness covered the panel, the hover preview, the badge, a drag into the panel, a new folder being named and the review. The harness was removed. Everything in UI3 is simulated: tests and offscreen renders only. No phone was accessed for UI3. Not run: a real window, a real drag into or out of the panel, the hover preview and spring-loading with real timing, the panel opening to the left near the window edge, and the packaged app with these changes.

**Decision or blocker** — The owner can try folders in a real window and decide on a merge. The open items from [UI2 round 3](#2026-12-26--ui2-owner-round-3) and [ICON1](#2026-12-26--icon1-app-icon-in-the-bundle) stand. S09 is unaffected.

**For S05** — Created, renamed and removed folders are data the editor invents. `materialize` writes a created folder as a new record with only `displayName`, `listType` = `folder` and `iconLists`, a renamed one with a new `displayName`, and leaves out a removed one. Nothing is known about how iOS treats any of them over USB. Include a created, a renamed and a removed folder in the first physical comparison, and block Apply for them until that comparison passes.

### 2026-12-26 — UI3 folder drawer

**Claude · complete, simulated only · `ui/free-grid` in `.claude/worktrees/ui-grid` · not merged** — The owner tried the folder panel and said: "the folders hide the icons under it. We need a better UX". The owner chose a drawer beside the page: the pages slide apart and the folder's apps appear in a column in the gap, next to the page that holds the folder. See the [design](superpowers/specs/2026-12-26-free-grid-design.md#6-folders).

**Result** — The [editor](../mac/src/folder.rs) draws the open folder as a drawer in the page strip, right after its page, or after the page whose dock was clicked for a dock folder (`7005878`). It uses the pages' tile pitch, shows the rows in use plus one spare, and keeps the title, rename, close button, page dots, drop targets and labels of the panel. A line across the gap at the folder's row points to the drawer. The drawer sits at the top of the screen, and moves down only when the folder's row is lower, as in the dock. The pages slide apart and back over 200 ms, and the strip scrolls until the whole drawer shows. Dragging a page caption closes the drawer. The hover preview no longer shows while a menu is open or anything is dragged. The floating panel is gone. A crash was fixed: undoing a new folder while its tile had focus panicked.

**Checks** — `cargo fmt --all --check`, `cargo clippy --locked --offline --workspace --all-targets -- -D warnings`, `cargo test --locked --offline --workspace` (Mac crate 72 passed) and `git diff --check` passed. New tests check that no page or dock tile overlaps the drawer at 100% and 50% zoom and for a dock folder, that the next page starts right of the drawer, and that closing puts every tile back. Offscreen renders from a temporary harness, at 1280 × 800 in dark appearance, covered page 1, the last page in view, a dock folder, a drag out of the drawer, 50% zoom, mid-slide and the preview. The harness was removed. Everything is simulated. No phone was accessed. Not run: a real window, the slide at real frame rates, a real drag, and the packaged app with these changes.

**Decision or blocker** — The owner can try the drawer in a real window.

### 2026-12-26 — UI2, ICON1 and UI3 merged into main

**Claude · complete · main** — The owner asked for `ui/free-grid` to be merged into main after trying the folder drawer and pinch zoom in the packaged development build. Before the merge, two small editor changes landed on the branch: a trackpad pinch zooms the page strip, and the zoom keeps the point under the fingers in place (horizontal only). Main's two S09 commits were merged into the branch first. The only conflict was this log. The untracked copy of `mac/icon/` in the main checkout was moved out of the repository so the tracked copy could land.

**Checks** — After merging main into the branch: `cargo fmt --all --check`, `cargo clippy --locked --offline --workspace --all-targets -- -D warnings`, `cargo test --locked --offline --workspace` and `git diff --check` passed. The owner used the build in a real window with their own phone during UI2 and UI3. No agent test produced a real pinch. Not run: `package.sh --candidate`, signing, notarization, the hosted workflows. Nothing was pushed.

**For S09** — The 6.2 draft predates UI2, ICON1 and UI3. Its checklist still applies to that draft. A later build would carry the icon, the new editor and `CFBundleIconFile`.

**For S10** — Main now copies `AppIcon.icns` into `Contents/Resources` in `mac/package.sh` right after the executable is installed. `s10/updates` edits the same lines. Keep the icon copy outside any conditional when rebasing.

### 2026-12-27 — S11–S17 planning

**Codex · planning complete · main** — Added the [v1 implementation plan](superpowers/plans/2026-12-25-homefolio.md#v1-implementation-plan) to the roadmap and linked it from the README. Keep the current design as the baseline. The proposed private beta is read-only. Public v1 depends on verified Apply and Restore for a documented subset and explicit release approval. S11–S17 remain unstarted.

**Checks** — Reviewed main and the separate S10 handoff. Checked relative Markdown links and anchors, the seven session IDs and their completion checks, and `git diff --check`. Documentation only. No builds, hardware tests, signing or publication.

**For S11 and S12** — The latest editor stores folder names separately from placement order. Test a rename with no move and a name still being typed before allowing an update restart, Close or Quit. Read `git show s10/updates:docs/UPDATES.md` before integration. Keep the [merged icon and editor](#2026-12-26--ui2-icon1-and-ui3-merged-into-main) and both branches' log entries.

**For S13 and S14** — Start with the [S05 simulation](RESEARCH.md#s05-recovery-simulation). Record which layouts the serializer cannot preserve and which require physical verification. The current [device safeguards](PRODUCT.md#applying-a-draft) apply to both Apply and Restore.

**For S16** — Carry forward the [6.2 clean Mac checklist](RELEASE.md#check-the-downloaded-candidate). That draft predates UI2, ICON1, UI3 and Sparkle. Use two new notarized candidates for the staged upgrade.

### 2026-12-27 — S13

**Codex · complete · main** — Following the [planning handoff](#2026-12-27--s11s17-planning), added a [Rust check for the two-app swap](../src/swap.rs) and extended the [fake-phone rehearsal](../tests/recovery.rs). Apply and Restore match the expected source, binary plist and rebuilt cells in both directions. The original review missed gaps and shelf edits with identical serialized output, an appended empty page with no moves and an approval reused after undo and redo. All four regressions are covered. See the [matrix](RESEARCH.md#s13-preservation-matrix) for the other exclusions.

**Hardware** — Ran `cargo build --locked --offline --bin probe` and `target/debug/probe --usb` with local socket access. After the phone became available, two fresh reads matched. A temporary read-only Rust binary also checked the unedited layout in memory and reread it, then its source was removed. All 35 lists matched. The [four-page layout](RESEARCH.md#s13-read-only-usb-comparison) failed the one-page requirement. No personal captures saved, no writes or restores and no visual comparison.

**Checks** — `cargo test --locked --offline -p homefolio --test recovery` passed with seven tests before the change and 16 afterwards. `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings` and `cargo test --workspace` passed (148 tests). Six Mac sharing tests needed local socket access after the sandbox denied it. Checked relative Markdown links and anchors, `git diff --check` and `git diff --cached --check`.

**For S14** — Start with the fake and implement the [Mac safeguards](PRODUCT.md#applying-a-draft). The [physical checklist](RESEARCH.md#s14-physical-checklist) requires an independently inspected, authorized disposable layout. Hidden inventory entries alone can block the rehearsal even on a phone with a single visible page. Leave S05 open until a reviewed swap and a separately confirmed restore both pass on hardware.

### 2026-12-27 — S13 USB recheck

**Codex · complete · main** — After the owner confirmed connection, ran `cargo build --locked --offline --bin probe`, `target/debug/probe` on the fixture and `target/debug/probe --usb` with local socket access. Two fresh reads agreed on layout, metrics and inventory. The model, OS and aggregate counts matched the [earlier observation](RESEARCH.md#s13-read-only-usb-comparison). No captures, writes, restores or visual inspection. Checked relative links and Git whitespace. No Rust changes.

**For S14** — Keep this four-page layout read-only. Continue with the simulated Mac confirmation and recovery flow.

### 2026-12-27 — UI3 New Folder button

**Codex · complete · main** — Added a [New Folder toolbar button](../mac/src/board.rs) between Organize and Review. The folder with a plus sign gains a text label in wide windows. It uses the existing folder command on the selection and prompts for apps when nothing is selected. Updated the [controls](../README.md#try-the-mac-prototype).

**Checks** — The [GPUI test](../mac/src/tests.rs) clicked the compact button at 610 × 650, then grouped two selected apps, checked inline naming and undid the edit at 1280 × 800. `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace` (149 passed with local socket access), `./mac/package.sh`, `./mac/check-mcp.sh target/Homefolio.app`, relative links and Git whitespace checks passed. Launched the development build with `open -n target/Homefolio.app`. No visual inspection of the live window or phone access.

**For S14** — Continue with the fake phone. Folder changes remain outside the verified swap.

### 2026-12-27 — S14 and S05

**Codex · partial · main** — Following [S13](#2026-12-27--s13) and [UI3](#2026-12-27--ui3-new-folder-button), moved recovery checks into [shared Rust code](../src/recovery.rs). Added [separate Mac confirmations](../mac/src/recovery.rs), verified recovery files and a single framed request per simulated action. A changed or unreadable original blocks Restore even after review. Review explicitly labels removals from the Home Screen. See [Compare with iPhone](../README.md#compare-a-draft-with-your-iphone) and [the offline exercise](../README.md#practice-apply-and-restore).

**Hardware** — A temporary GPUI test ran with local USB access using `cargo test --locked --offline -p homefolio-mac temporary_read_only_comparison_on_attached_phone -- --nocapture`. Compare detected a Mac-only dock change and matched after undo. Fixed focus loss when the button disappeared during the read. Removed the temporary test. See [observations and limits](RESEARCH.md#s14-mac-rehearsal-and-usb-comparison). No personal capture, live write, restore or physical visual comparison.

**Checks** — `cargo test --locked --offline -p homefolio --test recovery` passed (17 tests). `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace` (153 passed with local socket access), `./mac/package.sh`, `./mac/check-mcp.sh target/Homefolio.app` and `codesign --verify --strict target/Homefolio.app` passed. Opened a separate development instance with `open -n target/Homefolio.app`. Checked relative Markdown links and anchors, `git diff --check` and `git diff --cached --check`.

**For S14** — The owner has only the four-page personal iPhone. USB remains read-only. The sample allowlist cannot qualify any physical phone. With a separately authorized disposable device, start with [independent inspection](RESEARCH.md#s14-physical-checklist) and reconcile the raw inventory before considering a device-specific implementation. Require a reviewed swap and a separately reviewed restore, checking both visually and by rereading. S05 stays open until both pass.

### 2026-12-27 — S14 development Apply and Recovery

**Codex · partial · main** — Following [S14 and S05](#2026-12-27--s14-and-s05), the owner explicitly authorized testing on the current iPhone. Added [Mac Apply and Recovery](../mac/src/device.rs), [device and build binding](../src/usb.rs) and [verified recovery files](../src/recovery.rs). Debug builds can send a reviewed, inspected S13 test swap. Release builds exclude the USB setter for a physical device. See [instructions and limits](../README.md#apply-and-restore-an-iphone-layout).

**Hardware** — Ran `cargo build --locked --offline --bin probe`, `target/debug/probe` and `target/debug/probe --usb`. After the update, two reads agreed on iOS 27.3.1 (24C101). Ran `cargo test --locked --offline -p homefolio-mac usb_recovery_reference_and_blocked_apply_are_read_only -- --ignored` with local USB access. It passed, including after the permissions fix. Apply blocked multiple pages, a temporary reference reopened, Restore skipped an exact match and Undo survived. See [observations](RESEARCH.md#s14-development-build-after-the-ios-update). No retained personal capture, physical send, restore or visual comparison.

**Checks** — `cargo test --locked --offline -p homefolio --test recovery` passed (21 tests). The new directory permissions check caught a broadly readable subdirectory. Fixed creation and adjusted the damaged-file test to use the same private directory setup as the app. `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace` (160 passed with local socket access, the USB test run separately), `cargo check --release --locked --offline -p homefolio-mac`, `./mac/package.sh`, `./mac/check-mcp.sh target/Homefolio.app` and `codesign --verify --strict target/Homefolio.app` passed. Launched with `open -n target/Homefolio.app`. Checked relative Markdown links and anchors, `git diff --check` and `git diff --cached --check`.

**For S14** — No reviewed exchange qualifies on this four-page layout. Do not send an unchanged layout as a test. With an authorized disposable layout, check inventory, dock, page visibility and spacing independently before any confirmed swap. Verify visually and by rereading, then repeat for a separately confirmed restore. Keep S05 and S14 open until both pass.

### 2026-12-27 — S14 multi-page Apply

**Codex · partial · main** — Following [S14 development Apply and Recovery](#2026-12-27--s14-development-apply-and-recovery), the owner accepted the possibility of manual rearrangement and requested Apply on the current iPhone. The [Mac review](../mac/src/device.rs) now shows the full proposed layout and explicit Home Screen removals with one final confirmation. The [shared recovery engine](../src/recovery.rs) accepts validated multi-page drafts and restores the selected complete icon state. It binds the device, iOS build, full source, revision, placements and target, checks the shelf, skips unchanged records and verifies a new backup before a single send. The S13 rehearsal still has its own narrow eligibility check. See [instructions](../README.md#apply-and-restore-an-iphone-layout).

**Hardware and simulation** — Ran `cargo test --locked --offline -p homefolio-mac usb_multi_page_review_and_in_memory_restore_are_read_only -- --ignored` with local USB access. The [four-page iPhone](RESEARCH.md#s14-multi-page-apply) reached final confirmation at 610 × 650. Cancelled without sending. The separate in-memory receiver accepted the same records, a dock exchange and full restoration. The temporary Mac reference matched fresh USB reads. No retained personal capture or physical write, restore or independent visual check.

**Checks** — `cargo test --locked --offline -p homefolio --test recovery` passed (24 tests). `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace` (164 passed with local socket access, the USB test run separately), `cargo check --release --locked --offline -p homefolio-mac`, `./mac/package.sh`, `./mac/check-mcp.sh target/Homefolio.app` and `codesign --verify --strict target/Homefolio.app` passed. Launched a new instance with `open -n target/Homefolio.app`. Checked relative Markdown links and anchors, `git diff --check` and `git diff --cached --check`.

**For S14** — Ask for the owner's observed result if they already confirmed Apply. Verify each page, dock, folders, widgets and off-page inventory against a fresh read. Investigate discrepancies without retrying. Review Restore separately. S05 and S14 remain open and release builds stay read-only pending hardware verification.

### 2026-12-27 — S14 first owner Apply

**Codex · partial · main** — Following [S14 multi-page Apply](#2026-12-27--s14-multi-page-apply), the owner reported success. The requested page 2 order was present. [Saved and fresh USB records](RESEARCH.md#s14-first-owner-apply) showed a fifth page with 12 previously off-page entries and one missing widget selection field. No missing original app placements. Record physical Apply as observed and exact preservation as failed.

**Checks** — Built the library with `cargo build --locked --offline --lib`. Used a temporary read-only helper outside the repository to call `usb::read`, `usb::recovery_read`, `recovery::load` for the latest original, approved and observed copies, and prepare a Restore review without sending. Three fresh reads agreed with the recorded result. All three files validated. Compared only aggregate differences. Checked relative Markdown links and anchors, `git diff --check` and `git diff --cached --check`. Documentation only. No added personal captures or new write, retry or restore.

**For S14** — Preserve the original and the current layout. Use synthetic data to reproduce an extra page and changed widget metadata. Make the differences clear in the result sheet. Physical Restore still needs its own review and confirmation. Leave S05 and S14 open.

### 2026-12-27 — S14 extra page recovery

**Codex · partial · main** — Following [the first owner Apply](#2026-12-27--s14-first-owner-apply), the owner confirmed a visible fifth page with 12 previously unplaced apps. [Apply and Restore](../src/recovery.rs) now specify all installed apps to keep off the pages. Compare and the result sheet identify the extra page and missing widget selection. [Review extra page](../README.md#apply-and-restore-an-iphone-layout) targets the approved edit and checks the phone against the saved observation. Ordinary Restore still targets the earlier layout.

**Offline evidence** — A temporary GPUI test ran with `cargo test --locked --offline -p homefolio-mac temporary_replay_saved_extra_page_on_mac_only -- --nocapture`. It showed all 12 removals, included all 12 identifiers in the exclusion list and recovered the approved four pages in memory. Removed the temporary test. No new USB operation, retained personal capture or physical write. See [evidence and limits](RESEARCH.md#s14-extra-page-recovery).

**Checks** — `cargo test --locked --offline -p homefolio --test recovery` (27 passed), `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace` (168 passed with local socket access, one opt-in USB test skipped), `cargo check --release --locked --offline -p homefolio-mac`, `./mac/package.sh`, `./mac/check-mcp.sh target/Homefolio.app` and `codesign --verify --strict target/Homefolio.app` passed. Launched a new instance with `open -n target/Homefolio.app`. Checked relative Markdown links and anchors, `git diff --check`, `git diff --cached --check` and new files for whitespace errors.

**For S14** — After an owner-confirmed correction, compare the new observation and a fresh read with the approved layout. Check first-hand that page 5 is gone, the apps remain available, the page 2 edit remains and the widget still shows its chosen content. Keep the original backup. Physical Restore needs a separate review and confirmation. S05 and S14 remain open.

### 2026-12-29 — UI3 app and folder swaps

**Codex · complete · main** — In the [Mac editor](../mac/src/board.rs), dragging a single app and a folder together on pages or the dock shows **Swap** above **Add** in either direction. The selected half has a white outline and blue fill. At small zoom the icons remain and the status names both items. Add moves the app to the end of the folder in either direction. Holding the app over Add opens the [drawer](../mac/src/folder.rs). The outer quarters still insert. See the [walkthrough](../README.md#try-the-mac-prototype).

**Checks** — [GPUI tests](../mac/src/tests.rs) covered both directions, both halves, the drawer timer, one-step undo and switching between the two actions and insertion over the dock. A temporary offscreen Metal harness rendered the demo at 940 × 786 and 610 × 650 with `gpui/test-support,gpui_platform/test-support`. Removed the harness. `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace` (170 passed, one opt-in USB test skipped), `cargo check --release --locked --offline -p homefolio-mac`, `./mac/package.sh`, `./mac/check-mcp.sh target/Homefolio.app` and `codesign --verify --strict target/Homefolio.app` passed. Opened a separate development instance with `open -n target/Homefolio.app`. Checked relative Markdown links and anchors, `git diff --check` and `git diff --cached --check`. No physical iPhone access.

**For S14** — The owner said the extra page correction seemed to work. No item-by-item comparison or widget confirmation was reported. Check any new saved observation against the approved target before drawing conclusions about preservation. Keep Restore separate.

### 2026-12-29 — ICON1 local launch

**Codex · complete · main** — Only the background MCP process was running. Left it in place and opened the packaged editor with `open -n target/Homefolio.app`. Updated the [local launch instructions](../README.md#try-the-mac-prototype) to distinguish the app bundle from the direct Cargo executable.

**Checks** — `plutil` reported `AppIcon`, `cmp` matched the bundled resource to the approved icon, and `codesign --verify --strict target/Homefolio.app` and `./mac/check-mcp.sh target/Homefolio.app` passed. AppKit reported one visible, fully launched regular instance. The icons returned by `NSWorkspace` and `NSRunningApplication` matched byte for byte and displayed the approved artwork. Checked relative links, anchors and Git whitespace. No code or phone changes.

**For S11** — Keep the visual Dock and Finder checks for the signed builds. This check inspected the icons macOS returned for the development app. It did not capture the Dock.

### 2026-12-29 — UI3 swap or group two apps

**Codex · complete · main** — Extended the [app and folder gesture](#2026-12-29--ui3-app-and-folder-swaps) to two apps on pages and the dock. The upper half swaps. The lower half uses the [existing folder command](../mac/src/folder.rs) at the target and opens naming. The [editor](../mac/src/board.rs) now shows translucent arrows and a folder with a plus. It dims the artwork, hides the floating text for these actions and keeps the accessibility label. Option-drop and edge insertion remain available. See the [controls](../README.md#try-the-mac-prototype).

**Checks** — [GPUI tests](../mac/src/tests.rs) verified swap, folder creation and undo, Option over the upper half, and the existing folder and dock gestures. A temporary Metal harness rendered the demo at 940 × 786 and 610 × 650. Removed the harness before packaging. `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace` (170 passed, one USB test skipped), `cargo check --release --locked --offline -p homefolio-mac`, `./mac/package.sh`, `./mac/check-mcp.sh target/Homefolio.app`, `codesign --verify --strict target/Homefolio.app` and Markdown link and Git whitespace checks passed. Opened a separate development instance with `open -n target/Homefolio.app`. No phone access or spoken VoiceOver check.

**For S14** — This changes Mac editing only. The [existing hardware follow-up](#2026-12-29--ui3-app-and-folder-swaps) remains open.

### 2026-12-29 — UX1 flow review

**Claude · partial · review on main, implementation on `ux/streamlined-flow`** — The owner asked for a review of flows, screens and confirmations. They find the current flow too conservative, too verbose and hard to navigate, and want backups mostly out of the main flow. The owner approved all five proposals below and asked for the pending work to be committed first. That checkpoint is `880150a`. Implementation has not started.

**Findings** — Following the on-screen instructions, applying a reviewed change takes seven actions across three sheets: Review, Apply to iPhone…, Confirm, Done, Done, ⌘R, Return. A verified Apply ends by asking the user to close Review and reread, and the reread then warns that unsaved changes will be replaced. The [confirmation](../mac/src/device.rs) lists every app on every page instead of the reviewed changes. [Review](../mac/src/recovery.rs) carries Compare, Recovery and the simulation. Recovery copies have no dates. One sheet title covers five device states.

**Proposals** — (1) One sheet for review and confirmation, opened by an Apply to iPhone button in the toolbar, listing changes and Home Screen removals. (2) After a verified Apply, close the sheets and reload the phone layout. (3) Move backups to a File menu window with dated entries, and drop Compare and the simulation from Review. (4) Make Discard one undoable edit, open a profile without confirming, and ask before a read only when the phone layout differs. (5) One primary toolbar action. The checks in the [device safeguards](PRODUCT.md#applying-a-draft) stay. Their wording about explaining unobservable state and showing the complete layout changes with the owner's approval.

**Checks** — Read the Mac sources. Rendered 29 offscreen screenshots of the offline sample at 940 × 786 with a temporary harness built with `--features gpui/test-support,gpui_platform/test-support` and run with `HOME` set to a scratch directory. The harness added one untracked file and one marked line each in `mac/src/device.rs` and `mac/src/main.rs`. All three were removed, `git status --short` matched the session start and `target/debug/homefolio-mac` was rebuilt without the features. No tests run. No phone access. A live connection could not be faked, so the connected Review footer was read from source only.

**Decision or blocker** — None. The design goes in `docs/superpowers/specs/` on the branch. The owner has not asked for a merge.

**For S14** — Proposals 1–3 rewrite the panels in `mac/src/device.rs` and `mac/src/recovery.rs`. Keep check logic in `src/` where possible so the two efforts stay apart. A shortcut to revert after Apply depends on Restore, which is unverified on hardware.

### 2026-12-29 — UX1 streamlined flow

**Claude · complete on `ux/streamlined-flow` · not merged, not run on a phone** — Built the five proposals the owner approved in the [UX1 flow review](#2026-12-29--ux1-flow-review). The [design](superpowers/specs/2026-12-29-streamlined-flow-design.md) and the [plan](superpowers/plans/2026-12-29-streamlined-flow.md) are on the branch. Four implementers worked one after another, then one reviewer read the whole branch.

**Result** — An edit reaches the phone in two actions: **Apply to iPhone** in the toolbar, then **Apply** or ⌘Return in one sheet that lists the changes, with the full layout behind a disclosure and one sentence about the backup and gaps. A verified result closes the sheet, reads the phone again and reports "iPhone updated". A difference, an unconfirmed result and a stop are small dialogs with one main button. Backups moved to **File ▸ Backups…**, listed by age and kind. Compare and the simulation moved to the File menu, the simulation in development builds only. Discard and opening a profile are single undoable edits. A read asks only when the phone's layout differs and the draft has changes or history, in a dialog with **Keep Draft** and **Load iPhone Layout**. Profiles, MCP and, once connected, Read left the toolbar. The MCP tool shows while a draft is shared. [README](../README.md), [PRODUCT](PRODUCT.md) and [MCP](MCP.md) describe the new flow.

The device checks in [`src/`](../src/recovery.rs) are unchanged. Apply now runs `Pending::new`, `Pending::check` and the job from one press instead of two. Both callers of `usb::apply_test` stay behind `debug_assertions`. The one change under `src/` is a hidden `DeviceKey::fixture()` in [`usb.rs`](../src/usb.rs), which lets tests and screenshots show connected screens. A keyed USB call with it lists devices and stops at the key check. A test build now panics before any read, compare or device job starts, except in the opt-in USB test.

Changed on purpose: Discard no longer ends MCP sharing, because it is now an ordinary edit. Return alone never applies and never answers the read dialog. Both take a click or ⌘Return.

**Checks** — On `dad5711`: `cargo fmt --all --check`, `cargo clippy --locked --offline --workspace --all-targets -- -D warnings`, `cargo test --locked --offline --workspace` (190 passed, 0 failed, 1 ignored, the USB test, not run) and `cargo check --locked --offline --release -p homefolio-mac` pass. 31 offscreen screenshots of the new screens were rendered on `8bce71f`, before the review fixes, at 940 × 786 and 610 × 650 with the temporary harness and a scratch `HOME`. The harness is removed. The reviewer found no blocker on the write path. Its three editor findings and its smaller ones are fixed in `4da58d3` and `dad5711`, except two left by choice: Close on a stopped check returns to the editor instead of Backups, and Close sits before Read iPhone so the main button is rightmost. `bridge::tests::shared_sample_round_trips_through_the_editor_and_work_profile` failed once in the first full run and passed in every later one. The branch does not touch `mac/src/bridge`. No phone access. Simulation and tests only.

Not covered by any test, because no test may reach USB: the Apply job itself, the read after a verified result, **Check Again**, **Load iPhone Layout**, **Back Up Now** and the restore send.

**Decision or blocker** — The owner decides whether to merge. Known rough edges: the status pill can overlap a page caption, the layout list cuts a line at its scroll edge, large sheets such as Profiles and Backups still let Tab reach the toolbar under them, and backups show ages, not dates.

**For S14** — Run one Apply and one Restore from this branch on the authorized test device before relying on it. Watch for three things. If iOS settles the layout after the read-back, the read after a verified Apply will show the layout-changed dialog. An Apply started while icons still load opens a second SpringBoard session beside the reader's. The opt-in test `usb_multi_page_review_and_in_memory_restore_are_read_only` was rewritten for the new entry points and has not been run. There is still no Revert after Apply. Add one once Restore is verified.

### 2026-12-30 — UX2 organize and cleanup

**Claude · complete on `ux/streamlined-flow` · not merged, not run on a phone** — The owner tried the [UX1](#2026-12-29--ux1-streamlined-flow) build on a phone and asked for five changes: categories for apps on a real phone, a toggle that pulls apps out of folders before a Name or Color sort, less explanatory text in Organize, no wallpaper button, and no folder opening under a dragged app, because opening a folder is "a manual action in all cases". Three implementers worked one after another. One reviewer then read the range `02f7911..c9a0e2b` and one implementer fixed its findings.

**Result** — The wallpaper chooser is gone: the footer button, the File menu item and the image drop. The editor shows the phone's Lock Screen copy, then its Home Screen copy, then the built-in picture. A picture saved by an earlier build is ignored and left on disk.

A folder no longer opens by itself. Holding a dragged app over it, moving an app into it, undo and redo all leave it closed, with focus on its tile. It still opens on a click or Return, for a Find result inside it, for a change clicked in the changes sheet, and once for naming when it is created.

The Organize sheet lost its help line, the bundle identifier under each name and most of its footer text. **Unpack folders**, for Name and Color over All pages or This page, empties the folders on those pages on a copy of the draft, fills free cells in page order, adds last pages only for what is left and then sorts. A folder that holds a protected record stays. This page reports a full page instead of adding one. See [`organize.rs`](../mac/src/organize.rs).

On a phone, **Get App Store categories** asks Apple for the genre of the listed apps. What it sends, what it keeps and what was observed are in the [research notes](RESEARCH.md#s07-category-sources). The request logic is in [`genres.rs`](../mac/src/genres.rs). Organize now starts on **New folders** on a phone, because Pages needs a destination for every category first. New folders goes one category at a time: a category named like exactly one existing folder adds its apps to that folder, another category with two or more apps becomes a new folder, and a category the model refuses stays in place. The result is committed with `Draft::restore_folders`, so the preview and the commit are the same layout and one **⌘Z** undoes it.

Changed in the demo: New folders now adds three apps each to the existing Business and Entertainment folders instead of making two more. The [README](../README.md) and [PRODUCT](PRODUCT.md) describe all of this.

**Checks** — On `d00b890`: `cargo fmt --all --check`, `cargo clippy --locked --offline --workspace --all-targets -- -D warnings`, `cargo test --locked --offline --workspace` (209 passed, 0 failed, 1 ignored, the USB test, not run), `cargo check --locked --offline --release -p homefolio-mac` and `git diff --check` pass. Ten offscreen screenshots of the Organize sheet were rendered on `975800c`, before the review fixes, with the temporary harness and a scratch `HOME`. The harness was built in its own target directory and is removed. The reviewer found one blocker, a single protected record refusing every new folder, and eight smaller points. All are fixed in `91b7d03` to `d00b890` except the two decisions below. No phone access. Tests and simulation only.

Not covered by any test, because a test build panics before any request: the `curl` call itself and the path from the click to it. Four requests with public Apple bundle IDs were made by hand from this Mac. The button has not been pressed in the app.

**Decision or blocker** — The owner decides on the merge, and whether a new folder should still open once for naming. Known limits: an identifier unknown in both storefronts is not asked again until `genres.plist` is deleted or a category is typed. Nothing caps the page count when unpacking adds pages, and the iOS limit is unverified. An answer that is not a lookup response, such as a proxy block page, gets one retry with the US store and then "The App Store did not answer." An empty typed category still means Uncategorized and hides the App Store one. `restore_folders` gives created folders new ids, so the open drawer of a folder made earlier in the session closes on that commit.

**For S15** — The first half is started: the lookup, the per-phone cache and the **App Store** label. Still open: the first live press on a phone, ambiguous apps, offline use and every MCP item. Coordinate here before changing `genres.rs` or the category code in [`organizer_panel.rs`](../mac/src/organizer_panel.rs).

**For S14** — Unpack folders removes original folders and can add pages. New folders creates folders and moves apps into existing ones. An Apply after either sends folder and page changes that are still untested on a real iPhone. The [UX1 follow-up](#2026-12-29--ux1-streamlined-flow) stays open.

### 2026-12-31 — UX1 and UX2 merged into main

**Claude · complete · `main`** — The owner asked for the merge after the UX2 development build was started for them. `main` moves by fast-forward from `2b7bc0b` to the head of `ux/streamlined-flow`: 23 commits, this entry included. Nothing was pushed. The branch and `.claude/worktrees/ux-flow` are kept, because the owner's development build runs from that worktree.

**Checks** — On the tree that was merged: `cargo fmt --all --check`, `cargo clippy --locked --offline --workspace --all-targets -- -D warnings`, `cargo test --locked --offline --workspace` (209 passed, 0 failed, 1 ignored, the USB test, not run), `cargo check --locked --offline --release -p homefolio-mac` and `git diff --check` pass. No phone access by the agent. Tests and simulation only.

**Decision or blocker** — The open points of the [UX2 entry](#2026-12-30--ux2-organize-and-cleanup) stay open. No result is recorded yet for the first press of **Get App Store categories** on a phone, or for an Apply after Unpack folders or New folders.

### 2027-01-01 — V1 preparation for 1.0

**Claude · complete on `main` · not pushed, not released, no phone access** — The owner asked for everything needed to call the app 1.0, with automatic updates and without the sample in release builds, and reported that many Apply and Restore runs on their iPhone had worked. One implementer merged the updater. Three more then worked in parallel worktrees, because the owner asked for speed. One reviewer read the merged branch and one implementer fixed its findings.

**Result** — The updater from `s10/updates` is merged with both histories ([S11](superpowers/plans/2026-12-25-homefolio.md#s11--integrate-signed-updates-with-the-current-editor)). `Editor::holds_work` in [`main.rs`](../mac/src/main.rs) decides whether a restart would lose work, and [UPDATES](UPDATES.md) lists what postpones one.

Release builds apply, restore and back up with the development build's checks. `usb::apply_test` became `usb::apply`. **Simulate Apply and Restore…** and the extra-page cleanup stay development-only. The texts that called writing experimental are gone.

A release build contains no sample phone and no MCP menu entry. It opens on one **Read iPhone** button, and every other command does nothing until a layout is read. Its `--mcp` entry point answers that it cannot share a draft. `crate::development()` has a test-only switch, so the ordinary test run covers the release paths. The development build is unchanged.

A phone's draft is written to `draft.plist` after each edit and comes back at the first read after a launch as one undoable edit ([`kept.rs`](../mac/src/kept.rs)). There is no Quit dialog. A verified Apply forgets the kept draft. A profile opens in a layout of the same phone that changed since it was saved ([`files.rs`](../mac/src/profiles/files.rs)). New profile files also list the App Library's apps, so one taken out of it is told apart.

The version is 1.0.0. The app carries **Third-Party Notices.txt**, generated by [`mac/notices.sh`](../mac/notices.sh) and checked in CI: 425 crates, none under the GPL or LGPL, two under MPL-2.0. [Support and privacy](SUPPORT.md) is new.

**Checks** — On `7eb5f13`: `cargo fmt --all --check`, `cargo clippy --locked --offline --workspace --all-targets -- -D warnings`, `cargo test --locked --offline --workspace` (244 passed, 0 failed, 1 ignored, the USB test, not run), `cargo test --locked --offline -p homefolio-mac --features updates` (157 passed, 0 failed, 1 ignored), `cargo check` and `cargo clippy` with `--release` for `homefolio-mac`, `./mac/notices.sh --check`, `./mac/package.sh` with `./mac/check-mcp.sh` on the development bundle, relative links and `git diff --check` pass. The S10 local rehearsal passed after the updater merge and again on `7eb5f13`: `./mac/check-feed.sh`, `./tests/publish.sh`, a release build with `--features updates`, `./mac/package.sh --candidate 1.1` with an `example.invalid` feed and `./mac/check-mcp.sh` on that candidate. The candidate reports version 1.0.0 and contains the Sparkle framework, its license and the notices. A `strings` search of the release binary found none of the sample's texts. The reviewer found no blocker and judged the write path sound. Its two should-fix findings and one minor one are fixed in `6fe01f0`, `c9cd1d3`, and `5c90db1` with `7eb5f13`. No phone access, no app launch, no signed build. Tests and simulation only.

`bridge::tests::shared_sample_round_trips_through_the_editor_and_work_profile` failed once with `WouldBlock` on its socket while several builds ran, and passed in every later run.

**Decision or blocker** — Owner decisions of this session: release builds write, on the owner's own test runs. Release builds have no sample and no MCP entry. Quit keeps the draft and asks nothing.

Limits to know:

- No agent has observed a write. The [physical checklist](RESEARCH.md#s14-physical-checklist) is unrecorded, and writes were tried on one iPhone.
- The updater's menus, settings dialog, postponed alert and a delayed download were never exercised in a running app. A selected icon or any open sheet postpones a restart.
- Once a profile that moves a widget is applied, the other profiles are refused with "Widgets or fixed items changed".
- A profile saved before 1.0 has no App Library list. If it takes an app out of the App Library, it is refused once the Library no longer holds every app it held.
- Rename and Duplicate of a profile that opened through the matching save it as it opens now and drop what the phone no longer has. The reviewer raised it and the README says so. The owner may want a plain file rename instead.
- Every edit writes and syncs the kept draft on the main thread. Nothing was measured with a large layout.
- With no layout, menu items do nothing and are not greyed out.
- A release `--mcp` process uses the same socket path as a development build on the same Mac, so it can reach a draft that build shares.
- The repository has no license file.

**For S16** — The **Mac draft release** workflow runs only from `main`, as `astings`, so `main` must be pushed first. For a build with updates, set the variables `UPDATE_FEED_URL` and `UPDATE_PUBLIC_KEY` and the secret `UPDATE_PRIVATE_KEY` in the `macos-signing` environment, tick the workflow's `updates` input, and provide a private HTTPS directory for the feed, as [UPDATES](UPDATES.md) describes. An upgrade test needs two builds. The acceptance steps there now need an authorized phone, because a release build has no sample. Build output from the rehearsal is under `target/` in `.claude/worktrees/ux-flow`. Move `target/candidate` away before the next `package.sh --candidate` run there.

### 2027-01-02 — R1 1.0 candidates

**Claude · complete · `main` pushed, two drafts built, nothing published, no phone access** — The owner asked to push `main` and start the release build. They then approved an update signing key made on their Mac, the three update settings and a second build with the updater, and reported a backup of the key.

**Result** — `main` is on `origin` at `2d9531d`, 56 commits further than before. CI passed on it. Two runs of **Mac draft release** built that commit:

| Draft | Tag | Run | Contents |
| --- | --- | --- | --- |
| Homefolio 1.0.0 (7.1) | `v1.0.0-build.7.1` | [53218585290](https://github.com/astings/homefolio/actions/runs/53218585290) | No updater. ZIP, `SHA256SUMS`, `NOTES.md`. |
| Homefolio 1.0.0 (8.1) | `v1.0.0-build.8.1` | [53219733042](https://github.com/astings/homefolio/actions/runs/53219733042) | Sparkle and a signed feed. The same three files and `appcast.xml`. |

Both are signed, notarized, stapled and unpublished. 8.1 is the 1.0 candidate. [The 1.0 channel](UPDATES.md#the-10-channel) is new: the feed is a file of the newest published GitHub release, and the key is account `homefolio` in the owner's login Keychain. The `macos-signing` environment holds `UPDATE_FEED_URL`, `UPDATE_PUBLIC_KEY` and `UPDATE_PRIVATE_KEY`. The release note written by [`stage.sh`](../mac/stage.sh) no longer says "Private rehearsal". Both drafts were built before that change and still carry the old line.

**Checks** — Before the push, the added lines of the 56 commits were searched for addresses, home paths, device identifiers and key material. Only third-party license texts matched. `./mac/feed.sh --check-config` accepts the two public values. The exported key signed a sample that the public key verifies, and the temporary export was deleted.

The four files of 8.1 were downloaded on the development Mac, which is not a clean Mac: `shasum -a 256 -c SHA256SUMS`, `./mac/feed.sh --verify`, `codesign --verify --deep --strict`, `xcrun stapler validate`, `spctl --assess` (Notarized Developer ID), `syspolicy_check distribution` and `./mac/check-mcp.sh` pass. The bundle reports version 1.0.0 and build 8.1, the feed address and public key above, and automatic checks off. It holds the Sparkle framework, its license and the notices. A `strings` search found none of the sample's or the MCP menu's texts. For 7.1 only the run's own checks and the list of its files were looked at.

Not done: nobody launched either build. No clean Mac, no upgrade, no phone.

**Decision or blocker** — The feed address only answers once a release is published, so an upgrade cannot be tried in private. The address and the public key ship in every app built from now on. A lost key or another address needs a fresh installation. The workflow was dispatched with the `astings` login of `gh` for those commands only. The active `gh` account is unchanged. The limits of the [V1 entry](#2027-01-01--v1-preparation-for-10) stay open, and the repository still has no license file.

**For S16** — Download 8.1 on a clean Mac and follow the [download checklist](RELEASE.md#check-the-downloaded-candidate). Edit the draft's description before publishing, because it still says "Private rehearsal". With the owner's go, publish 8.1 as the latest release without announcing it, run the workflow again with updates ticked, publish that build and check that 8.1 offers and installs it. Publishing is the owner's decision each time.

### 2027-01-02 — R2 1.0.0 published

**Claude · complete · published on the owner's go, no phone access** — The owner asked to edit the description of 8.1 and publish it.

**Result** — [Homefolio 1.0.0 (8.1)](https://github.com/astings/homefolio/releases/tag/v1.0.0-build.8.1) is the latest release, with tag `v1.0.0-build.8.1` on `2d9531d`. Its description and its `NOTES.md` now start with the line [`stage.sh`](../mac/stage.sh) writes since R1. The ZIP, `SHA256SUMS` and `appcast.xml` are the files the workflow signed. The update feed is live at the address of [the 1.0 channel](UPDATES.md#the-10-channel). The README has an **Install** section. Draft 7.1, without the updater, stays unpublished.

**Checks** — Before publishing, the downloaded 8.1 app was started on the development Mac for ten seconds: the process stayed up and no crash report appeared. Nobody looked at its window. After publishing, the feed and the ZIP were fetched without signing in from the feed address and from the address the feed names. Both are byte for byte the copies verified in [R1](#2027-01-02--r1-10-candidates). `releases/latest` names 8.1.

Not done: no clean Mac, no browser download with quarantine, no update from one build to another, no phone. The updater's menus and dialogs were never used.

**Decision or blocker** — The owner authorized this release by asking for it. The roadmap's S16 and S17 stay unticked, because their checks on a clean Mac, the upgrade, S05 and the license file are open. The limits of the [V1 entry](#2027-01-01--v1-preparation-for-10) apply to the published build.

**For S16** — To try the updater, run **Mac draft release** with updates ticked, verify the draft as in R1 and publish it with the owner's go. 8.1 should then offer it under **Check for Updates…**. If a build has to be withdrawn, follow [the 1.0 channel](UPDATES.md#the-10-channel).

### 2027-01-02 — G1 gaps on the phone

**Claude · complete offline · not tried on a phone** — The owner applied a draft from 1.0.0 (8.1) and reported one bug: gaps between apps on the last page were not kept on the iPhone. Everything else arrived as drafted. They asked for the fix to be committed, pushed and released once reviewed.

**Result** — Homefolio sent the icons in order and nothing about their cells, and iOS packs a page unless the write names it and lists its fixed cells. [`Snapshot::pins`](../src/snapshot.rs) now gives every app after a page's first gap its cell number, and [`Review::apply`](../src/recovery.rs) adds `listUniqueIdentifiers` and `listMetadata` to the write when a page has some. The [research note](RESEARCH.md#g1-gaps-over-usb) names the source of the format and what is not covered. A draft without such gaps sends the three keys it always sent.

The phone never reports fixed cells. After a verified write [`gaps.rs`](../mac/src/gaps.rs) records each page's icons and cells in the phone's folder, and a read puts the gaps back on pages that still hold the same icons. A change of gaps alone is now a change to send. A gap before a folder, a widget or a web clip still closes, and a change of only that kind stops with "iOS can't keep a gap before a folder or a widget." The version is 1.0.1.

**Checks** — `cargo fmt --all --check`, `cargo clippy --locked --offline --workspace --all-targets -- -D warnings`, `cargo test --locked --offline --workspace` (248 passed, 0 failed, 1 ignored, the USB test, not run), `cargo check` and `cargo clippy` with `--release` for `homefolio-mac`, `./mac/notices.sh --check`, relative links and `git diff --check` pass. New tests cover the keys sent for a gap, the unchanged write without one, putting gaps back after a read, a folder after a gap, the record and the reload after a write of gaps only. One reviewer read the change. It found nothing wrong in what is sent or in the two functions that turn a layout into cells and back. Its three findings in the Mac app are fixed: **Check Again** no longer confirms a write that changed gaps only, a read no longer drops or blocks a draft with edits when the record changed, and the record keeps its page when two pages hold the same icons. No phone access. Tests and simulation only.

**Decision or blocker** — The format rests on another project's report for iOS 27.0.1. The owner's first Apply with 1.0.1 is the first check on a phone, and no read-back can confirm a gap. Known limits: a gap before a folder, a widget or a web clip closes. A gap made on the phone is not seen and closes at the next Apply. A gap closed by hand on the phone comes back at the next Apply. After a write that is not verified the editor shows the pages packed. Giving a folder an identifier of its own so that it can be fixed is untested and was left out.

**For S16** — Ask the owner what the phone showed after the first Apply with a gap before an app, and record it in the research note. If the gap did not hold, stop sending fixed cells before trying another format.

### 2027-01-02 — R3 1.0.1 published

**Claude · complete · published on the owner's go, no phone access** — The owner asked to commit, push and release the gap fix once the reviewer was done.

**Result** — [Homefolio 1.0.1 (9.2)](https://github.com/astings/homefolio/releases/tag/v1.0.1-build.9.2) is the latest release, with tag `v1.0.1-build.9.2` on `3539245`. It is the first build offered to an installed copy through the update feed. 1.0.0 (8.1) stays published as an earlier release.

The first attempt of [run 53230300758](https://github.com/astings/homefolio/actions/runs/53230300758) built and then failed: no hosted macOS runner took the signing job. Nothing was signed or sent to Apple. All jobs were run again as attempt 2, which gives build 9.2. The draft "Incomplete Homefolio build 9.1" of the first attempt is left in place, unpublished, with the unsigned executable.

**Checks** — On the four downloaded files of 9.2, on the development Mac: `shasum -a 256 -c SHA256SUMS`, `./mac/feed.sh --verify`, `codesign --verify --deep --strict`, `xcrun stapler validate`, `spctl --assess` (Notarized Developer ID), `syspolicy_check distribution` and `./mac/check-mcp.sh` pass. The bundle reports version 1.0.1, build 9.2 and the channel's address and key. The app was started for ten seconds without a crash report. After publishing, the feed and the ZIP fetched without signing in are byte for byte the verified copies, and `releases/latest` names 9.2. CI passed on `3539245`.

Not done: no update from 8.1 to 9.2 was run, no clean Mac, no phone. Nobody has seen a gap hold on a phone.

**For S16** — See **Now**. The owner can delete the draft of build 9.1 on the releases page.

### 2027-01-02 — D1 README for distribution

**Claude · complete · main, no phone access** — The owner asked for a short README fit for distribution, with screenshots.

**Result** — The [README](../README.md) now gives a summary, features, install, four usage steps, safety, privacy and build notes. The full reference moved unchanged to the [guide](GUIDE.md), with its links rebased. Links into the old README sections now point to the guide, except in this log. Three screenshots in `docs/images/` were rendered offscreen from the invented sample in release mode, with the temporary harness from the screenshot recipe. The harness and its hooks were removed.

**Checks** — Relative links and anchors in the README and guide resolved with a script. `git diff --check` passes. No Rust source changed.

**For S17** — The repository still has no license file. Add one before announcing the project.

### 2027-01-02 — D2 MIT license

**Claude · complete · main, no phone access** — The owner asked for an MIT license.

**Result** — Added [LICENSE](../LICENSE) (MIT, copyright 2026 Alexandre Lainé), `license = "MIT"` in both Cargo manifests and a License section in the [README](../README.md). This answers the [D1](#2027-01-02--d1-readme-for-distribution) note. The license part of S17 is done. The launch authorization is still open. Builds made from now on list both Homefolio crates as MIT in **Third-Party Notices.txt**.

**Checks** — `cargo metadata` reads the license of both crates. `git diff --check` passes.
