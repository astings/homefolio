# Research notes

See [S08](#s08-results) for the local MCP client, [S07](#s07-category-sources) for categorization, [S05](#s05-recovery-simulation) for the recovery rehearsal, [S04](#s04-results) and [S01](#s01-results) for USB observations and [S02](#s02-results) for the Mac trial.

## S08 results

**2026-12-25 · Offline sample.** Python MCP SDK 1.29.0 launched the development bundle's `Homefolio --mcp` over [stdio](https://modelcontextprotocol.io/specification/2025-11-25/basic/transports#stdio) and negotiated MCP 2025-11-25. A temporary GPUI test window used a separate home directory and the eight-page demo. A script supplied the [documented moves](MCP.md#inspect-the-calls). No model provider, personal profiles or phone participated.

| Check | Observed result |
| --- | --- |
| Tools and consent | The client listed only `read_draft` and `propose_moves`. Reads failed before opt-in and after revocation. A label containing a line break and an Apply instruction round-tripped as text. Both Tickets placements kept distinct IDs. |
| Validation | Direct Apply, malformed and empty moves, an invented placement, the full fourth page and a wrong share were rejected. A second proposal could not replace a pending review. The draft stayed intact. |
| Concurrent edit | Reordering the dock invalidated the pending review. Undo restored the original order at a newer revision. Both states rejected the old request. |
| Acceptance | The client preview matched the editor's six changes. Files, Messages and Focus went to page 5. Photos, Podcasts and Books went to page 6. Every other placement, including the dock and Travel, matched the input. The Mac saved Work in temporary storage and one undo restored the original. The [persistent integration test](../mac/src/bridge/tests.rs) also reopens Work and checks that opening a profile ends sharing. |

**Boundary** — The [stdio server](../mac/src/mcp.rs) starts before GPUI. The [running editor](../mac/src/bridge.rs) accepts one request per 50 ms at most through a Unix socket under `~/Library/Caches/Homefolio/`. A private directory and an exclusive lock limit sharing to one editor per Mac account. Any process running as that user can access the shared sample. The share ID distinguishes sessions. It does not authenticate individual clients. A client may retain or forward what it has read.

## S05 recovery simulation

**2026-12-25 · Simulation only.** The [seven integration tests](../tests/recovery.rs) use a [synthetic phone](../tests/fixtures/recovery.plist) with one inspected page, two dock apps, two ordinary page apps and one inventory-only app. They accept only the two exact states before and after swapping Clock and Notes. The fake phone has an explicit inspection flag for visibility and gaps. No USB calls, live write path or Mac confirmation UI were added.

| Case | Simulated result |
| --- | --- |
| Apply and Restore | Each consumes its own confirmed review. Each saves, syncs and reopens a separate recovery file, reconstructs the reverse draft before sending and compares the entire fresh read. The original copy, off-page app and opaque field survive. |
| Before sending | No change, missing confirmation, wrong phone, changed review, stale layout, inventory or grid, uncertain visibility, unsupported inputs, damaged recovery copies and backup failures stop the operation. |
| After one send | A timeout stays unknown even if the change landed. A disconnect also stays unknown. An unexpected result retains the approved and observed copies and identifies the differing field. No retry or automatic rollback. |

**Hardware remains unknown.** The [preservation matrix](#the-first-experiment) still requires independent inspection, explicit authorization for a disposable test device and a reviewed change. Do not infer safety from a simulated match.

## S04 results

**2026-12-25 · Read-only editing.** Tested one authorized iPhone 16 Pro on iOS 27.2.1 (24B156), an Apple silicon Mac on macOS 27.2.1 (26B131), Rust 1.100.1, GPUI 0.3.0 and idevice 0.1.68. The [editor](../mac/src/main.rs) and [probe](../src/bin/probe/usb.rs) share a [USB reader](../src/usb.rs). See the [handoff](LOG.md#2026-12-25--s04) and [controls](../README.md#try-the-mac-prototype).

### Observed on hardware

| Check | Result |
| --- | --- |
| Source | Two fresh reads agreed on layout, metrics and inventory. The dock held four items and the four page counts matched S01. The [snapshot](../src/snapshot.rs) parsed 33 lists including 28 folder pages. The decoded source survived an in-memory dock move and undo. A fresh read still matched. |
| Icons | The [Mac loader](../mac/src/connection.rs) received 207 app images, including display-only matches. An offscreen GPUI run took about 4.6 s for a fresh load and 3.0 s for a recheck with art already available. These single-run timings include the USB read and test harness. The app batches four requests, prioritizes visible placements and keeps matching images in memory while refreshing them. |
| Disconnect and lock | The owner unplugged the phone during a connection test with a local dock edit. The Mac detected the disconnect and retained both changed positions and 207 icons. After the owner reconnected the trusted phone **locked**, the read succeeded. It also succeeded after unlocking. Undo restored the original. Other lock, trust and USB restriction states remain unknown. |
| Editor | A temporary offscreen GPUI run on the live snapshot searched for a movable app, moved it into a folder, reordered the dock and opened review using keyboard events. Rechecking preserved the three changed positions. Two undos restored the original decoded snapshot. No personal screenshots or captures were saved. Zero device writes. |

### Simulated checks and limits

The [GPUI tests](../mac/src/tests.rs) use an eight-page invented example. They exercise keyboard search during loading, mouse moves, review, undo, resizing during a drag and cancellation. The test window switched from two pages to one at 610 × 786. A separate offscreen Metal run checked the dark appearance and delayed artwork. The simulated window used the light appearance. A [fake SpringBoard stream](../src/usb.rs) covered missing artwork, valid PNG data and disconnect. Lock and trust errors were simulated separately.

The reported grid constrains first-fit placement. Actual coordinates, hidden pages, widget settings and alternate icon fidelity remain unverified. Inventory-only entries stay off the pages and appear in the App Library panel (UI1 Phase 2, simulation only). No hardware read has confirmed that the installed-app inventory minus the placed and hidden identifiers matches the phone's App Library, that the `CFBundleDisplayName` and `CFBundleName` attributes arrive for every app, or that iOS accepts a layout with moved widgets, reordered pages or apps removed from every page. Everything from UI2 is simulation only. No hardware read or write has tried empty cells, empty pages, added or deleted pages or a widget moved to a new cell. `materialize` writes a page's items in reading order without gaps and writes an empty page as an empty list, so whether iOS keeps the cells or accepts an empty page is untested. The wallpaper read (`getWallpaperPreviewImage`, Lock Screen first, then Home Screen) was tested against a fake SpringBoard stream. **Owner observation on hardware, 2026-12-26 (iPhone17,1, iOS 27.2.1), from the running app, not an agent test:** a read-only USB read worked in the real window, the wallpaper request returned an image, and that image is a Home Screen preview with the icons and labels drawn in. The editor then showed only a heavy blur of it. It now asks for the Lock Screen preview first, after the [probe below](#observed-on-hardware-2026-12-26-one-phone); the blurred clock band was checked only on an invented picture. The reply's size, orientation, cropping, locked-phone behavior, the 3 s timeout and the reconnect after a timeout are still unmeasured by an agent. The bound of 4096 px and 16 MiB is a guess. A changed phone or source replaces pending edits or undo history only after the owner confirms the read; edits made during the read are kept. The insert rule (edge drops shift items to the first empty cell) is simulation only. Folders created, renamed or removed in the editor (UI3) are simulation only. No phone has received one. `materialize` writes a created folder as a record the editor invents, with `displayName`, `listType` = `folder` and `iconLists` only, writes a renamed folder with its new `displayName`, and leaves out a removed one. Whether iOS accepts an invented folder record, keeps its name or rebuilds it is unknown. Search accepts typed characters and pasted text, with no full input method editor support. Spoken VoiceOver feedback is still open. Keep the [S05 test boundary](#offline-example-and-write-boundary).

#### Observed on hardware, 2026-12-26, one phone

A temporary read-only probe, run with the owner's authorization on their iPhone (iOS 27.2.1) and deleted without being committed, sent five SpringBoard requests, each on its own connection. This is a hardware observation, not a simulation.

| Request | Reply |
| --- | --- |
| `getHomeScreenWallpaperPNGData` | 2820 × 2820 PNG, 11.7 MB. A stock Apple wallpaper, not the one the phone shows. Stale, not usable. |
| `getWallpaperInfo`, `wallpaperName` = `homescreen` | The same stale image plus `wallpaperType` = `Static`. Not usable. |
| `getWallpaperPreviewImage`, `wallpaperName` = `homescreen` | 3.6 MB PNG of the Home Screen with icons and labels drawn in. Now only the fallback, shown blurred. |
| `getWallpaperPreviewImage`, `wallpaperName` = `lockscreen` | 1206 × 2622 PNG, 6.0 MB. The current wallpaper photo, sharp, with no app icons. Lock Screen overlays: status bar at the very top, date and large clock between roughly 8 % and 22 % of the height, home indicator in the bottom 2 %. The editor uses this one and blurs 0–26 % (fading out by 34 %) and the bottom 3 % (fading in over the 3 % above). |
| `getLockScreenWallpaperPNGData` | The phone closed the connection (early EOF). |

A phone set up with different Lock Screen and Home Screen wallpapers was not tried, and the editor cannot tell them apart. Other phones, sizes, orientations, a locked phone and Lock Screens with widgets or depth effects are unmeasured. The bands come from this one phone.

## S02 results

**2026-12-25 · Retain GPUI for the prototype.** [GPUI](https://gpui.rs/) and `gpui_platform` 0.3.0 ran the interaction sample on Apple silicon with macOS 27.2.1, Xcode 27.3 and Rust 1.100.1. Both crates declare Apache-2.0. Pin the pair together, include applicable license and notice files before distribution and review the full dependency tree in S09. No framework blocker justified a second implementation in Tauri.

### What worked

The S02 [standalone Mac package](../mac/Cargo.toml) had no USB dependency. It read the bundled fixture, added 16 invented icons and used fixed widget positions. The local [packaging script](../mac/package.sh) produced a launchable development app. Its ad hoc signature passed `codesign --verify --strict`. No Apple account or signing secrets were used.

| Check | Evidence |
| --- | --- |
| Build and rendering | Xcode could locate `metal` but the optional Metal toolchain was absent. GPUI's `runtime_shaders` feature worked. An initial rendered frame lacked text. Enabling `gpui_platform/font-kit` restored the labels. Inspected a 2× frame rendered by GPUI. |
| Keyboard | In GPUI's offscreen Metal test window, **2** moved Maps from page 1 to page 2, row 5, column 3 while only one image was available. **1** moved it back. Focus followed the icon. |
| Mouse | Simulated a press on Maps, dragged across the pages through two artwork updates and released on page 2, row 6, column 4. Both placement and focus landed there. Two-click placement, Escape cancellation, dock movement and reset also passed. |
| Responsiveness | A single local run took about 9 ms from dispatched key to redraw and 5 ms from mouse release to redraw. These timings include the test harness and exclude physical display latency. Image updates did not shift the target. |
| Accessibility | Buttons expose name, page, row and column or dock position through [GPUI accessibility](https://gpui.rs/docs/app/accessibility/). The focus change was verified in GPUI. **Spoken output is open.** macOS disallowed external accessibility control and the owner deferred the listening check. VoiceOver settings were left alone. |

For the deferred check with the [current controls](../README.md#try-the-mac-prototype), start the offline sample with VoiceOver enabled. Maps on page 1 starts focused. Press **Space**, **2**, **End**, **Return** and listen for Maps and its new location. Undo and repeat by dragging Maps to the **+** on page 2. Record results in the [log](LOG.md#2026-12-25--s02).

### Packaging implications

- **MCP in S08** — The [bundle check](#s08-results) verified a dedicated `--mcp` invocation of the app executable before GPUI startup. Keep stdout for protocol messages. Repeat the check with the signed candidate in S09.
- **Updates in S09–S10** — Evaluate [Sparkle](https://sparkle-project.org/documentation/) via a small native bridge to its updater controller. CI will need to embed and sign the framework and its helpers, preserve framework symlinks, then [generate the signed update feed](https://sparkle-project.org/documentation/publishing/). Test the installed bundle and a staged upgrade. This trial only packaged the editor.

## S01 results

**2026-12-25 · USB read verified on one device.** [iPhone 16 Pro](https://everymac.com/ultimate-mac-lookup/?identify=iPhone17%2C1) (`iPhone17,1`), iOS 27.2.1 (24B156), Apple silicon Mac running macOS 27.2.1 (26B131), Rust 1.100.1. See the [session log](LOG.md#2026-12-25--s01) and [reproduction steps](../README.md#run-the-probe).

**Decision** — Keep [idevice 0.1.68](https://docs.rs/idevice/0.1.68/idevice/) pinned for the next read-only integration. Its [MIT license](https://github.com/jkcoxson/idevice/blob/d32c8189c51c2789496b0768039419c3705498c3/LICENSE.txt) and tested coverage make it a viable candidate. Include its notice when distributing and review transitive dependencies before release. No second USB library was needed.

### Hardware comparison

The [probe](../src/bin/probe/usb.rs) reused Finder trust via local usbmuxd and lockdown. It read SpringBoard format 2, icon metrics and PNG samples, and browsed selected inventory fields with placeholders enabled. Trust succeeded before and after a physical cable reconnect. A sandbox denial of local socket access was resolved by running the same binary with socket access. No device trust failure was observed. S01 did not test locked or unpaired cases.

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

## S07 category sources

**2026-12-25 · Research only.** For offline grouping, save corrections on the Mac by phone and confirmed bundle ID. Label them **Your choice** and prioritize them over suggestions. Keep unresolved apps **Uncategorized** and in place. Only placements in scope may move.

**Evidence.** [S01](#hardware-comparison) found zero nonempty [`LSApplicationCategoryType`](https://developer.apple.com/documentation/bundleresources/information-property-list/lsapplicationcategorytype) values across 430 inventory IDs on one phone. Apple documents this key for macOS. Developers choose [App Store categories](https://developer.apple.com/app-store/categories/), while iOS takes usage into account for [App Library groups](https://support.apple.com/guide/iphone/iph87abad19a/ios) such as Productivity & Finance. [Screen Time reports](https://developer.apple.com/documentation/deviceactivity/deviceactivityreport) require authorization and confine sensitive data to an extension. None of these sources establishes App Library grouping over USB.

**Simulation.** Run `cargo run --locked --offline --bin probe`, then inspect the [invented plist](../tests/fixtures/phone.plist). Count distinct direct `bundleIdentifier` values across the dock, pages and folder pages. Six placements represent five apps because Maps occurs twice. Exclude the display-only placeholder and unplaced inventory entry.

| Input | Coverage across those five apps |
| --- | --- |
| Inventory | One value (`example.category`), zero usable categories. The probe counts nonempty strings. |
| **Folder hint** from the enclosing folder name | Travel suggests a label for 3/5 apps. With folders and dock fixed, the only ordinary app on a page is Maps, so coverage falls to 0/1. |
| Assign Business to `example.trains` and Entertainment to `example.bus` | Both apps named Tickets get distinct choices. Stays retains the Travel hint. Calls and Maps have no suggestion. |

Require confirmation before using a folder name as a category. The fixture measures coverage only. Agreement with visible App Library groups remains unknown.

**Optional lookup.** Defer it. Apple's [archived software lookup example](https://developer.apple.com/library/archive/documentation/AudioVideo/Conceptual/iTuneSearchAPI/LookupExamples.html) uses a numeric store ID that the [USB reader](../src/usb.rs) never requests. Bundle ID lookup remains unverified. If added, require consent before sending selected app identifiers and storefront to Apple, which also sees the source IP. Exclude device IDs, layout and the rest of the inventory. Label an exact match **App Store genre**. Keep the offline result on refusal, failure or ambiguity.

**2026-12-25 · Organizer simulation.** The [eight-page demo](../README.md#try-work-and-weekend-offline) labels six invented assignments **Demo suggestion**. Actual phone layouts start unclassified. Local edits use **Your choice**, keyed by the phone’s local storage key and bundle ID. No external lookup or automatic inference from folder names. Unassigned apps, including ambiguous items, stay in place. The [rules](../mac/src/organize.rs) group into existing pages or folder pages. Both paths preserved the dock and Travel, moved six apps, produced a stable repeat and reversed in one undo. The [panel checks](../mac/src/organizer_panel.rs) exercised the full fourth page and late artwork. Color ordering uses GPUI’s decoded pixels locally. Missing artwork keeps its slot. Actual App Library categories and alternate icon fidelity are still unknown.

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
| S07 | [Category sources](#s07-category-sources) | Test the offline fallback. Compare any proposed device metadata with visible App Library groups on an authorized test phone. |
| S08 | [MCP tools](https://modelcontextprotocol.io/specification/latest/server/tools) | Test a local client against a sample draft. Verify what it sees, how changes reach the editor and how stale requests fail. |
| S09 | [Apple notarization](https://developer.apple.com/documentation/security/notarizing-macos-software-before-distribution/) and [CI environments](https://docs.github.com/en/actions/how-tos/deploy/configure-and-manage-deployments/manage-environments) | Recheck current signing requirements, supported architectures, account access and protection of release credentials on the chosen host. |
| S02 / S10 | [Sparkle](https://sparkle-project.org/documentation/) for a native bundle or [Tauri updater](https://v2.tauri.app/plugin/updater/) | Assess feasibility when choosing the UI. Prove a signed upgrade, rejection of a modified package and recovery from an interrupted download before shipping. |
