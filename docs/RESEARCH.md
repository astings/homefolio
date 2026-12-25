# Research notes

Reviewed on 2026-12-25. Everything below is a report from another project or a question for Homefolio. No device tests have run here.

## What to borrow

| Reference at the reviewed revision | Useful idea | Question for Homefolio |
| --- | --- | --- |
| [homescreen-mcp](https://github.com/kats1123/homescreen-mcp/blob/1bf46f6304a3b7b04a07a86c63ce86b647b04e2f/README.md) · [device handling](https://github.com/kats1123/homescreen-mcp/blob/1bf46f6304a3b7b04a07a86c63ce86b647b04e2f/homescreen/device.py) | Per-phone drafts, an editor shared with MCP and separate accounting for apps kept off the Home Screen. | Can a Rust reader recover enough information to preserve the same layout, including configured widgets? |
| [IconState](https://github.com/Jubstaaa/iconstate/blob/b1c3f47149f2e6193a4d6c67f48036c656d46f5c/README.md) · [Rust validator](https://github.com/Jubstaaa/iconstate/blob/b1c3f47149f2e6193a4d6c67f48036c656d46f5c/app/src-tauri/src/plan.rs) | Side-by-side pages, device images and grid metrics, user category corrections and one set of checks before writing. | Does its Rust device library cover our target iPhone? Which limits are measured and which are defaults? |
| [IconShuffle](https://github.com/YakupEmreYerli/IconShuffle/blob/1e5af2c8bb351a95c089bb6a38763ca400ab4f8a/README.md) · [safety checks](https://github.com/YakupEmreYerli/IconShuffle/blob/1e5af2c8bb351a95c089bb6a38763ca400ab4f8a/docs/reference.md) · [MCP tools](https://github.com/YakupEmreYerli/IconShuffle/blob/1e5af2c8bb351a95c089bb6a38763ca400ab4f8a/docs/mcp.md) | Offline demonstrations, human-readable move lists, stale-layout detection and recovery tests. | Can a client propose the same plan the editor displays while the app retains sole control of Apply? |

## The first experiment

Start with [idevice](https://docs.rs/idevice/latest/idevice/) as a Rust candidate. Record the version and license. Evaluate pairing, SpringBoard layout and icon access, and installed app inventory. Compare alternatives only for a specific missing capability. Repeat the read from the packaged Mac app in S09.

**S01 is read-only.** On an authorized test phone, compare two independent reads with what the user sees. Record counts and discrepancies. Mark any cases absent from the test layout as untested. Do not send an unchanged layout as a test. [Homescreen reports](https://github.com/kats1123/homescreen-mcp/blob/1bf46f6304a3b7b04a07a86c63ce86b647b04e2f/README.md#why-other-tools-dump-app-library-apps-onto-your-home-screen) that even this can bring apps back onto pages.

| Case | S01 observation to collect | S05 evidence required before claiming preservation |
| --- | --- | --- |
| Dock, pages, folders | Compare order, folder pages, repeated icons, device grid and capacity with the screen. | Move one item. Check every page and the dock, then restore and compare again. |
| App Library | Compare visible items with installed, hidden, offloaded and Library-only examples. Mark inferred membership separately. | Check that untouched apps neither appear on a page nor disappear. Test an inventory change since review. |
| Widgets and stacks | Check size, placement, identity and whether a configured choice is observable. | Verify actual settings on the phone after apply and restore. Presence alone is insufficient. |
| Gaps and hidden pages | Compare a phone-created gap and a hidden page with the returned order and visibility. | Inspect untouched pages too. An identical read-back can conceal lost spacing or visibility. |
| Web clips and unknown items | Distinguish bookmarks from installed apps. Document missing metadata and unsupported types. | Check for reappearing, lost or duplicated items. Reject any unproven conversion. |
| Icon artwork | Compare normal, alternate, missing and offloaded icons. Record sizes, failures and cold versus cached load time. | Confirm moves keep artwork attached to the right item after reload. |

[IconState](https://github.com/Jubstaaa/iconstate/blob/b1c3f47149f2e6193a4d6c67f48036c656d46f5c/README.md#what-the-device-will-and-will-not-do) reports limitations around free placement and widgets. [Homescreen](https://github.com/kats1123/homescreen-mcp/blob/1bf46f6304a3b7b04a07a86c63ce86b647b04e2f/README.md#gaps-and-hidden-pages-what-ios-allows-over-usb) distinguishes gaps created in its editor from those created on the phone. [IconShuffle](https://github.com/YakupEmreYerli/IconShuffle/blob/1e5af2c8bb351a95c089bb6a38763ca400ab4f8a/docs/reference.md#limitations) flags widget settings, hidden pages and gaps. These experiments used different representations and OS versions. Test reading, preserving and intentionally editing each feature separately.

### Recording results

Add a dated row here per environment and feature. Include iPhone model family, iOS build, macOS version, library revision, data source, result for each operation and the next test. Use **unknown**, **observed**, **inferred** or **failed**. Keep simulation results separate. Link to the corresponding log entry and synthetic regression case. Never include a phone name, serial, real app inventory or raw capture.

If a feature is invisible to the reader, absence in the response proves nothing. Document how to establish a safe test layout independently. Keep unsupported combinations in preview until their risks are resolved.

## Other decisions and where to make them

| Session | Decision | Evidence to bring back |
| --- | --- | --- |
| S02 | [GPUI](https://www.gpui.rs/) first, [Tauri](https://v2.tauri.app/) if needed | Record versions, build and redistribution terms, drag behavior with loading images, keyboard and VoiceOver results, app bundle and updater integration effort. Compare the same scenario if GPUI fails. |
| S07 | Category source | Compare available device metadata with user-visible categories. Measure coverage on synthetic cases and look for a local fallback. Label any optional store lookup and document data leaving the Mac. |
| S08 | [MCP tools](https://modelcontextprotocol.io/specification/latest/server/tools) | Test a local client against a sample draft. Verify what it sees, how changes reach the editor and how stale requests fail. |
| S09 | [Apple notarization](https://developer.apple.com/documentation/security/notarizing-macos-software-before-distribution/) and [CI environments](https://docs.github.com/en/actions/how-tos/deploy/configure-and-manage-deployments/manage-environments) | Recheck current signing requirements, supported architectures, account access and protection of release credentials on the chosen host. |
| S02 / S10 | [Sparkle](https://sparkle-project.org/documentation/) for a native bundle or [Tauri updater](https://v2.tauri.app/plugin/updater/) | Assess feasibility when choosing the UI. Prove a signed upgrade, rejection of a modified package and recovery from an interrupted download before shipping. |
