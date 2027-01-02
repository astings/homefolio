# Research notes

See the [S13 preservation matrix](#s13-preservation-matrix) and [S14 physical checklist](#s14-physical-checklist) for the current write boundary. Earlier results cover [S10](#s10-update-rehearsal) for Sparkle, [S08](#s08-results) for the local MCP client, [S07](#s07-category-sources) for categorization, [S05](#s05-recovery-simulation) for the recovery rehearsal, [S04](#s04-results) and [S01](#s01-results) for USB observations and [S02](#s02-results) for the Mac trial.

## S10 update rehearsal

**2026-12-26 · Development Mac, Apple silicon, macOS 27.2.1.** The opt-in [native bridge](../mac/updates.m) uses the [Sparkle 2.11.1](https://github.com/sparkle-project/Sparkle/releases/tag/2.11.1) standard controller. The [fetch script](../mac/sparkle.sh) pins the upstream archive digest. Configured apps carry the distribution's license and third-party notices in `Contents/Resources/Sparkle-LICENSE.txt`. The existing locked `cc` crate compiles Objective-C for that build only. The bundle preserves framework symlinks. macOS refused to load Sparkle under ad hoc hardened runtime, so the intermediate linked test bundle uses ad hoc signing without that flag. [Developer ID signing](../mac/sign.sh) enables hardened runtime and timestamps on the [nested code](https://sparkle-project.org/documentation/sandboxing/#code-signing) and outer app.

| Local check | Observed result |
| --- | --- |
| Homefolio | The linked arm64 release executable targeting macOS 26.0 started MCP before and after a ZIP round trip. A temporary key signed the archive and feed. Public-key verification passed. A real stapler check rejected the ad hoc app. GPUI tests blocked restart for edits in either window and a simulated busy connection. |
| Sparkle discovery | A temporary AppKit harness exercised the menu, default settings and restart callback. A file URL failed retrieval. Over loopback HTTP, Sparkle verified a signed 8.1 offer from 7.1 and rejected a modified feed with error 1000. The packager accepts only HTTPS staging URLs. |
| Sparkle installation | A separate disposable ad hoc app with its own bundle ID and test driver received a truncated archive (2001) and a changed byte (4005). Both left 7.1 launchable and correctly signed. Exiting the test driver immediately on error once caused 1004 on the next check. After acknowledging errors and letting cleanup finish, the sequence passed. The intact ZIP replaced 7.1, the new process reported 8.1 and deep signature verification passed. |
| Withdrawal | [Local simulation](../tests/publish.sh) used real file operations with substitute signature and policy checks. An interrupted promotion left A advertised. Retrying promoted B. Replacing the feed with A withdrew B and retained both archives. |

These observations leave the [notarized Homefolio upgrade](UPDATES.md#clean-mac-acceptance), data preservation, clean Mac and hosted workflow unverified. No device or live release was involved.

**2027-01-01 · S11, same Mac, read from the binary only.** The restart callback now asks each window's [`holds_work`](../mac/src/main.rs). In the pinned 2.11.1 framework, a refused `updaterShouldRelaunchApplication:` makes the installer driver request an abort without an error. That happens before the postpone hook and before the installer's second stage, so the running app is not asked to quit. No running update has confirmed this, or shown what the installer helper does afterwards with an update it already extracted. Check both in the [clean Mac acceptance](UPDATES.md#clean-mac-acceptance).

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
- **Updates in S09–S10** — S02 only packaged the editor. The [S10 rehearsal](#s10-update-rehearsal) added the controller and [signed feed](https://sparkle-project.org/documentation/publishing/). A clean installation and upgrade are still needed.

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

**Optional lookup.** Deferred on 2026-12-25 and built on 2026-12-30, see the two entries below. Apple's [archived software lookup example](https://developer.apple.com/library/archive/documentation/AudioVideo/Conceptual/iTuneSearchAPI/LookupExamples.html) uses a numeric store ID that the [USB reader](../src/usb.rs) never requests. Bundle ID lookup was unverified at the time. If added, require consent before sending selected app identifiers and storefront to Apple, which also sees the source IP. Exclude device IDs, layout and the rest of the inventory. Label an exact match **App Store genre**. Keep the offline result on refusal, failure or ambiguity.

**2026-12-25 · Organizer simulation.** The [eight-page demo](../README.md#try-work-and-weekend-offline) labels six invented assignments **Demo suggestion**. Actual phone layouts start unclassified. Local edits use **Your choice**, keyed by the phone’s local storage key and bundle ID. No external lookup or automatic inference from folder names. Unassigned apps, including ambiguous items, stay in place. The [rules](../mac/src/organize.rs) group into existing pages or folder pages. Both paths preserved the dock and Travel, moved six apps, produced a stable repeat and reversed in one undo. The [panel checks](../mac/src/organizer_panel.rs) exercised the full fourth page and late artwork. Color ordering uses GPUI’s decoded pixels locally. Missing artwork keeps its slot. Actual App Library categories and alternate icon fidelity are still unknown.

**2026-12-30 · Lookup by bundle ID, observed from this Mac.** Four requests to `https://itunes.apple.com/lookup` with public Apple bundle IDs only. No phone data was sent. `bundleId` accepts several comma-separated identifiers, sent percent-encoded by `curl --data-urlencode`, and returns one result per known app with `bundleId` and `primaryGenreName`. With `country=fr`, 18 of 20 Apple apps came back, including Camera, Messages, Safari, Photos, Wallet, Health and Find My. Settings (`com.apple.Preferences`) and App Store (`com.apple.AppStore`) were absent. Phone came back with `country=us`. Genre names were English with `country=fr`. An unknown identifier is missing from the results without an error. A country that is no storefront (`zz`) gets HTTP 400. A response is about 10 KB per app. Not observed: a batch of 50, a result limit, rate limits, third-party apps and apps sold in one storefront only.

**2026-12-30 · Organizer on a phone (UX2).** The Mac app asks only from **Get App Store categories**, which states how many identifiers it sends. It sends the bundle IDs of the listed apps that have neither a saved choice nor a cached answer, with the Mac's storefront country, 50 per request through `/usr/bin/curl`. It sends no device ID, no layout and no other inventory, and never asks in the demo. Identifiers Apple does not know in that storefront are asked once more with the US one. Answers are kept per phone in `genres.plist` and labeled **App Store**. **Your choice** ranks above them. An identifier unknown in both storefronts is recorded as such and not asked again. The demo label is now **Example**. A test build panics before any request, so the [rules](../mac/src/genres.rs) are tested with invented responses only. The button has not been pressed against Apple from the app: the first press on the owner's phone is the live check. Agreement with App Library groups is still unknown.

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

### S13 preservation matrix

**2026-12-27 · Simulation only.** Run `cargo test --locked --offline -p homefolio --test recovery` to repeat the [S13 rehearsal](LOG.md#2026-12-27--s13). The [tests](../tests/recovery.rs) compare the editor cells and records with the binary plist decoded into a fresh snapshot. Placement IDs belong to one snapshot. The expected result comes from swapping just two entire records in the [invented source](../tests/fixtures/recovery.plist).

| Case | What the model reads and preserves locally | Permitted change in the rehearsal |
| --- | --- | --- |
| One inspected 4 × 6 page | Clock and Notes occupy the first two cells. The complete source matches after swapping and again after restoring, including the opaque field on Clock. | Exchange those two apps. Skip an unchanged draft. |
| Dock and off-page inventory | Calls and Maps keep their dock order. The fifth app stays off the page and dock in both directions. The editor infers Library entries from inventory. | No dock edits, additions or Home Screen removals. Check actual Library membership independently. |
| Identity | A readable layout may have repeated placements, display-only IDs, missing or duplicate inventory, conflicting identifiers, hidden tags, placeholders or demoted apps. | Refuse if any record is ambiguous or an inventory ID cannot be accounted for exactly once. |
| Shelf and gaps | Parking the off-page app produces the same plist as leaving it in the Library. Moving Clock to cell three leaves a leading gap but encodes the same order as the swap. Rebuilding loses both distinctions. | Refuse any shelf item or gap before or between apps. Trailing unused cells are expected. |
| Empty and hidden pages | An appended empty list survives local reconstruction with zero moves in the preview. The lists cannot establish page visibility or the absence of physical gaps. | Refuse extra or empty pages, changed page count and missing or stale inspection. |
| Folders | Created records and renamed titles reparse. A rename alone has no placement changes. Dissolving can reproduce the plain app list. | Refuse folders in either source or draft, including creation, renaming and removal. |
| Widget, stack, web clip, unknown record | Each isolated record survives a neighboring swap and reversal locally. This says nothing about iOS keeping settings, placement or identity. | Refuse even when untouched. |
| Stale review | Two different drafts can share a revision and encoded order. Undo and redo can restore the same cells at a new revision. | Recheck the full draft and revision, then compare the fresh phone, inspection, layout, metrics, inventory and metadata. A conflict stops before backup or send. |

[Draft::rehearse_swap](../src/swap.rs) checks the structure. The fake phone additionally requires independent inspection and an exact match to one of the two fixture states. An inventory with hidden system entries fails this conservative test. A simpler-looking Home Screen alone cannot qualify a phone.

### S13 read-only USB comparison

**2026-12-27 · Observed** on iPhone 16 Pro (`iPhone17,1`), iOS 27.2.1 (24B156), macOS 27.2.1 (26B131), idevice 0.1.68. The [probe](../README.md#run-the-probe) matched layout, metrics and inventory across two fresh reads. Four pages held 14, 17, 18 and 15 items, with 24 folders, eight widgets and four dock items. Six display-only records matched placeholders or demoted apps.

A temporary read-only check ran `Snapshot::parse_named`, `Draft::materialize`, binary plist encoding and decoding, then parsed again in memory. The unedited source, cells and records across all 35 lists matched. A fresh USB read also matched. Of 430 inventory IDs, 223 had no corresponding icon and 203 carried a hidden tag. The editor inferred 20 Library entries. Physical membership, page visibility and spacing remain **unknown**. The rehearsal stopped at page count. No device writes, restores or personal captures.

### S14 Mac rehearsal and USB comparison

**2026-12-27 · Simulation only.** The [Mac sheet](../mac/src/recovery.rs) and [fault tests](../tests/recovery.rs) use the same [review and recovery code](../src/recovery.rs). Only the two exact inspected fixture states qualify. In the [GPUI test](../mac/src/tests.rs) at 610 × 650, cancellation created no copy. Separate confirmations swapped Clock and Notes and restored the original. Both copies survived and the open draft stayed intact. Damaging the original after reviewing Restore now stops confirmation before a second backup or send.

The simulator connects idevice 0.1.68 to an in-memory pipe. For each confirmed action it checks one framed plist containing only `command = setIconState`, `formatVersion = 2` and the approved `iconState`. The client call alone cannot establish acceptance. The simulator updates the sample and compares a new read with the approved state. Injected timeouts and disconnects retain an unknown result even when a change landed. Read-back differences retain the approved and observed records in memory. There is no automatic retry or rollback. The exercise cannot establish iOS acceptance or recover a physical phone.

**2026-12-27 · Observed over USB.** On the [S13 iPhone 16 Pro](#s13-read-only-usb-comparison), iOS 27.2.1 (24B156), macOS 27.2.1 (26B131), idevice 0.1.68, a temporary GPUI test read the original and ran [Compare with iPhone](../mac/src/connection.rs) twice. A dock swap in the Mac draft produced a difference. The first attempt to undo missed the shortcut when the busy button lost focus. After returning focus to Review, undo removed both changed positions and a fresh comparison matched. The comparison kept the draft revision unchanged on each read. Dock and page-specific messages were checked offline. No capture, iPhone edit, physical write, restore or visual comparison. Physical preservation remains **unknown**. See the [S14 handoff](LOG.md#2026-12-27--s14-and-s05).

### S14 development build after the iOS update

**2026-12-27 · Observed over USB.** The owner authorized their iPhone for testing. During the reboot, lockdown and USB reads failed. After reconnect, the probe reported an iPhone 16 Pro (`iPhone17,1`) on iOS 27.3.1 (24C101), macOS 27.2.1 (26B131), idevice 0.1.68. Two independent reads agreed. Four pages still contained 14, 17, 18 and 15 items, with 24 folders, eight widgets and four dock items. Inventory now held 432 entries including 205 hidden tags and seven placeholders. These counts differ from the earlier build.

The [opt-in GPUI check](../mac/src/connection.rs) made a dock swap in a Mac draft. **Apply to iPhone** stopped at page count without a send control. **Save phone layout** read the phone twice, wrote a private temporary copy and reopened it. **Review Restore** compared two fresh reads to that copy and skipped the matching layout. Undo still worked. No personal capture was retained. No physical send, restore or independent visual inspection occurred. The [multi-page review check](#s14-multi-page-apply) supersedes this earlier test.

**Implementation and offline evidence.** The [development review](../mac/src/device.rs) accepts the [S13 swap](#s13-preservation-matrix) on a 4 × 6 grid with ordinary app records and a separate inspection step. The [USB test transport](../src/usb.rs) is compiled only with debug assertions. Firmware changes invalidate the review and old copies. The [recovery engine](../src/recovery.rs) verifies a checksum and reconstruction, saves the intended state and original in a new directory, then checks the result from a new service connection. Only original snapshots are offered for Restore. The [failure tests](../tests/recovery.rs) cover changed builds, stale edits, missing or damaged copies, unexpected replies and unknown outcomes. The simulator still sends only to its in-memory receiver.

**Unknown on hardware.** No physical layout has passed an Apply and Restore cycle. A stable USB match cannot prove that iOS will preserve app visibility, page placement, Library membership or widget settings after a send. The owner subsequently opted into [multi-page testing](#s14-multi-page-apply). See the [handoff](LOG.md#2026-12-27--s14-development-apply-and-recovery).

### S14 multi-page Apply

**2026-12-27 · Development scope.** The owner accepted the possibility of manually rebuilding the Home Screen on the authorized iPhone. The development app now offers [full layout Apply and Restore](../README.md#apply-and-restore-an-iphone-layout). The S13 two-app rehearsal remains a narrow regression check. The app validates the actual draft and reopens the serialized target and backup. Restore uses the selected snapshot's complete icon state. The original source, device, build, inventory, grid and non-layout metadata must remain compatible. The final confirmation is required for every physical send.

**Observed over USB.** On the same iPhone 16 Pro running iOS 27.3.1 (24C101), macOS 27.2.1 (26B131), idevice 0.1.68, the opt-in [GPUI test](../mac/src/connection.rs) reached the Apply confirmation at 610 × 650 with a Mac-only dock change. It cancelled the sheet, saved a temporary reference and verified a matching Restore was skipped. No USB write, physical restore or retained capture. Repeat with an authorized multi-page phone using `cargo test --locked --offline -p homefolio-mac usb_multi_page_review_and_in_memory_restore_are_read_only -- --ignored`.

**In-memory only.** A separate receiver processed the reviewed dock edit and reverse operation with the same decoded records. The saved copy restored the original exactly. The [synthetic tests](../tests/recovery.rs) also exercised new folders, a rename without any moves, folder reordering, hidden inventory, repeated app placements, widgets and protected records. Physical acceptance, placement, visibility and widget preservation remain unknown. Release builds exclude the USB write path.

### S14 first owner Apply

**2026-12-27 · Owner report.** The owner reported that Apply worked on the authorized iPhone. The saved target shows an order change on page 2. Compare the following USB findings separately from what is visible on the screen.

**Observed over USB.** iPhone 16 Pro (`iPhone17,1`), iOS 27.3.1 (24C101), macOS 27.2.1 (26B131), idevice 0.1.68. All three saved files passed device, checksum and reconstruction checks. Three fresh USB reads matched the saved read-back. The grid and app inventory matched the approved state. The dock and the order of icons on the four approved pages matched. No original app placements disappeared.

**Exact preservation failed.** The approved layout had four pages. The read-back had an additional fifth list of 12 distinct installed apps previously absent from the pages and dock. Eleven had bundle IDs and one was a display-only record. A page 2 widget no longer contained `userSelectedElementIdentifier`. Excluding that field, all records on the intended pages and dock matched. USB alone cannot establish page visibility or what the missing field means for widget content.

**Recovery.** The original backup passed Restore review preparation against the fresh state. No additional write or physical Restore was attempted. Reapplying the original layout could produce the same extra page. Keep the saved copies and avoid automatic retries. See the [handoff](LOG.md#2026-12-27--s14-first-owner-apply).

### S14 extra page recovery

**2026-12-27 · Owner observation.** The owner confirmed that the [fifth page](#s14-first-owner-apply) was visible and contained 12 icons that had previously been off the Home Screen. The effect of the missing widget selection on page 2 remains unknown.

**Possible cause.** The first write used the list returned by the reader. It omitted any indication of which installed apps should stay off the pages. [Unjiggle's iOS 27 report](https://github.com/chungty/unjiggle/pull/4) describes the same symptom and an explicit `ignored` list. [IconShuffle](https://github.com/YakupEmreYerli/IconShuffle/blob/main/CONTRIBUTING.md) documents user and system app inventory and display identifiers. [homescreen-mcp](https://github.com/kats1123/homescreen-mcp#why-other-tools-dump-app-library-apps-onto-your-home-screen) also describes the archive form, with different filtering and widget handling. These reports informed an independent Rust implementation. No code or assets were copied.

**Development build.** [Apply and Restore](../src/recovery.rs) now send a dictionary containing `buttonBar`, `iconLists` and `ignored`. The latter contains inventory identifiers absent from the approved dock, pages and folders, including hidden and offloaded entries. Widget providers and web clips do not count as placed apps. The original icon dictionaries, saved records and USB read format stay intact. The [Mac review](../mac/src/device.rs) distinguishes the extra page from a missing widget selection. Both remain discrepancies.

**Offline evidence.** A temporary GPUI test replayed the saved records locally. Recovery listed all 12 removals, including the display-only icon. The outgoing frame explicitly excluded all 12. The in-memory receiver reconstructed the approved four pages with the page 2 edit. Both review and confirmation controls fit at 610 × 650. [Synthetic tests](../tests/recovery.rs) cover the archive, membership changes and mismatches. [Mac tests](../mac/src/device.rs) reject later phone edits and check that removals include apps missing from the inferred Library panel.

**Hardware still open.** No new send or restore during this investigation. [Review extra page](../README.md#apply-and-restore-an-iphone-layout) targets the approved layout. Review Restore targets the pre-Apply layout. Each requires its own confirmation, backup and single full write. After any confirmed correction, compare the dock and all pages, check the page 2 widget and verify the 12 apps are still available off the Home Screen. Reread once and investigate any difference before another change.

### S14 owner report

**2027-01-01 · Reported by the owner, not observed by an agent.** The owner ran Apply and Restore many times from the development build on their iPhone, after the [extra page recovery](#s14-extra-page-recovery), and reports that everything worked. Asked beforehand about a simple move, an Organize result that creates a folder and a restore from a backup, the owner answered that all of it had worked and decided that release builds apply and restore from 1.0. No agent saw these runs. The iOS version, the layouts used and a cell-by-cell comparison are not recorded, so the [physical checklist](#s14-physical-checklist) below is still unrecorded rather than passed.

### G1 gaps over USB

**2027-01-02 · Reported by the owner and by another project. No agent has observed the phone.** The owner applied a draft from 1.0.0 (8.1) with gaps between apps on the last page, and the phone showed the page packed. Everything else arrived as drafted. Until G1 Homefolio sent the icons in order and nothing about their cells.

[Homescreen](https://github.com/kats1123/homescreen-mcp/blob/1bf46f6304a3b7b04a07a86c63ce86b647b04e2f/README.md#gaps-and-hidden-pages-what-ios-allows-over-usb) (MIT) reports, on iOS 27.0.1, that iOS keeps a gap as a fixed cell of its page. The write names each page in `listUniqueIdentifiers` and lists `fixedLocations` under `listMetadata`, as the icon's identifier and its cell number in reading order from zero, beside `fixedLocationsGridColumns` and `fixedLocationsGridRows`. Icons that are not fixed fill the first free cells in order. No read over USB returns the fixed cells, in any format, so a gap made on the phone cannot be seen and a write without fixed cells packs every page. [IconState](https://github.com/Jubstaaa/iconstate/blob/b1c3f47149f2e6193a4d6c67f48036c656d46f5c/README.md#what-the-device-will-and-will-not-do) tried four other encodings and the phone packed the icons each time. Only the key names and their meaning were taken from Homescreen. No code was copied.

| Case | What Homefolio does since G1 | Evidence |
| --- | --- | --- |
| Gap before an app | Fixes every app after the page's first gap at its cell, by the identifier of its record. | Homescreen's report. The owner's first Apply with the fix is the first check here. |
| Gap before a folder, a widget or a web clip | Sends no fixed cell for that page, so it packs. A folder and a widget carry no identifier over USB, and a clip's identity is not relied on. | Not tried. Adding an identifier to a folder's record is an untested idea. |
| Page without a gap before its last icon | Sends the three keys it always sent. | [Tests](../tests/recovery.rs). |
| After a verified write | Records each page's icons and fixed cells in `gaps.plist` in the phone's folder and puts the gaps back on every read whose page still holds the same icons in the same order. | Tests. The read-back cannot confirm a gap. |
| A write that is not verified, a restore, a page changed on the phone | Drops the record, or that page's part of it. The page then shows packed in the editor even if the phone still has its gaps, and the next Apply packs it. A draft with edits is kept, not reloaded. | Tests for the record. The phone's side is unknown. |
| A write that changed gaps only and got no answer | **Check Again** cannot confirm it, because the phone reads the same either way. The result stays unknown. | Tests. |
| A gap closed by hand on the phone | The icons keep their order, so the record still matches and the next Apply fixes the old cells again. | Follows from the above. Not tried. |

### S14 physical checklist

The original S13 qualification procedure below is for validating the narrow release baseline. The owner-authorized multi-page development test uses the same review, backup, read-back and separate Restore checks, comparing every page, dock, folder, widget and off-page app with its actual starting state.

1. Use a separately authorized disposable test layout. Independently inspect the page overview for hidden or empty pages, verify exactly two ordinary apps in the first two cells of one visible page and check the remaining cells, dock order, artwork and every app kept off the Home Screen. Stop for any uncertainty or unsupported case above.
2. Follow the [Apply safeguards](PRODUCT.md#applying-a-draft). Review the exact exchange on the selected phone in the Mac app. Require confirmation, a matching fresh read and a durable, reopened recovery copy that can reconstruct the reverse change before sending once.
3. Reread and compare the entire source. On the phone check every page, visibility, spacing, icons, dock and Library against step 1 with only the two positions exchanged. On a mismatch, timeout or disconnect, keep the evidence locally and offer a fresh read. Never retry or roll back automatically.
4. After a verified match, review and confirm Restore separately with the same checks and a new backup. Retain the earlier copy. Repeat the full read and visual comparison against the original. Record only the model family, OS builds, aggregate results and limits.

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
