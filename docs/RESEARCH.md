# Research notes

The [S01 results](#s01-results) describe our own hardware observations. The references and test matrix below them describe external reports and checks for future sessions.

## S01 results

**2026-12-25 · USB read verified on one device.** [iPhone 16 Pro](https://everymac.com/ultimate-mac-lookup/?identify=iPhone17%2C1) (`iPhone17,1`), iOS 27.2.1 (24B156), Apple silicon Mac running macOS 27.2.1 (26B131), Rust 1.100.1. See the [session log](LOG.md#2026-12-25--s01) and [reproduction steps](../README.md#run-the-probe).

**Decision** — Keep [idevice 0.1.68](https://docs.rs/idevice/0.1.68/idevice/) pinned for the next read-only integration. Its [MIT license](https://github.com/jkcoxson/idevice/blob/d32c8189c51c2789496b0768039419c3705498c3/LICENSE.txt) and tested coverage make it a viable candidate. Include its notice when distributing and review transitive dependencies before release. No second USB library was needed.

### Hardware comparison

The [probe](../src/bin/probe/usb.rs) reused Finder trust via local usbmuxd and lockdown. It read SpringBoard format 2, icon metrics and PNG samples, and browsed selected inventory fields with placeholders enabled. Trust succeeded before and after a physical cable reconnect. A sandbox denial of local socket access was resolved by running the same binary with socket access. No device trust failure was observed. Locked and unpaired cases remain untested.

Each run compared two fresh SpringBoard and installation proxy sessions. Decoded layouts, metrics and inventory sorted by bundle ID matched within each pair. The visible counts also stayed stable across the reconnect. We retained only aggregate observations between runs. The library normalizes date precision, so this check compares decoded values.

| Page in screenshot order | Visible items / USB items | Visible folders / USB folders | Visible widgets / USB widgets |
| --- | --- | --- | --- |
| 1 | 14 / 14 | 3 / 3 | 2 / 2 |
| 2 | 17 / 17 | 8 / 8 | 1 / 1 |
| 3 | 18 / 18 | 9 / 9 | 2 / 2 |
| 4 | 15 / 15 | 4 / 4 | 3 / 3 |

| Feature | Observation and limits |
| --- | --- |
| Grid and folders | **Observed** a 4 × 6 grid and four dock items with a reported limit of four. The phone returned 24 folders with 28 internal pages and a 3 × 3 folder grid. Screenshots confirmed top-level counts. Individual item order and folder interiors were not audited. |
| Widgets | **Observed** six small and two medium widgets, matching the screenshots. Only one exposed a nonempty `userSelectedElementIdentifier`. No multi-element stack was identified. Preserving settings remains **unknown**. |
| Identity | **Observed** 201 distinct direct bundle IDs plus six entries with only a display ID matching the inventory. All six matched a placeholder or demoted app flag. Carry those records forward intact. Joining them by display ID is an **inference** and cannot justify rewriting them. |
| App Library | **Observed** 430 distinct inventory IDs, 203 hidden tags and seven placeholder or demoted IDs. After matching the six display IDs, 223 inventory IDs had no corresponding app icon. This includes potential system entries. Actual Library membership remains **unknown**. |
| Categories | **Observed** zero nonempty `LSApplicationCategoryType` strings in this browse response. S07 needs another source or user corrections. This does not rule out other metadata. |
| Artwork | **Observed** 192 × 192 PNG headers for all seven sampled IDs, including one display-only match. Final sequential batches took 91 ms and 76 ms. The probe checks headers only. Cache state, pixel fidelity, alternate icons and failure behavior on missing artwork remain **unknown**. |
| Gaps, hidden pages and web clips | **Unknown**. No controlled example or confirmed web clip. Four visible pages matching four returned lists cannot prove visibility or cell coordinates. |

### Offline example and write boundary

The [invented plist](../tests/fixtures/phone.plist) combines three responses for repeatable offline checks. The display-only item matching a placeholder reproduces the difficult identity case above. The duplicate label, repeated placement, two-page folder, widget stack, clip, unplaced app and opaque record are deliberate test inputs. No screenshot or phone capture is in the fixture.

**S05 recommendation** — Keep this personal layout read-only. First test recovery offline. On a separately authorized, disposable test layout, use one visible page with two ordinary installed apps, unchanged dock, known inventory and no folders, widgets, gaps, hidden pages, clips, placeholders or ambiguous items. Swap the two apps only after independently establishing what must stay off the page and validating recovery. Check all pages, the dock and Library before and after restore. If the inventory cannot be reconciled, stop before writing.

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
