# Session log and handoffs

## Now

| State | Details |
| --- | --- |
| Last completed | [S01](#2026-12-25--s01) · verified read-only USB probe |
| Next | [S02 — Choose the Mac interface](superpowers/plans/2026-12-25-homefolio.md#s02--choose-the-mac-interface) |
| Active owner | Unclaimed |
| Open input | GPUI accessibility, interaction and packaging evidence. No phone required for S02. |

**Starter prompt for the next session**

> Read AGENTS.md and docs/LOG.md. Take S02 only. Try GPUI with tests/fixtures/phone.plist and synthetic artwork. Check cross-page dragging with delayed images, keyboard moves, VoiceOver and a packaged Mac launch. Assess MCP bundling and signed updates. Use the same trial in Tauri only if GPUI hits a material blocker. Record evidence, update the handoff and stop before S03.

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
