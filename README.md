# Homefolio

Arrange an iPhone Home Screen on your Mac. Search for apps, move them across pages, folders and the dock, then review every changed position.

**Homefolio can [apply a draft to the iPhone and restore a saved layout](#apply-and-restore-an-iphone-layout).** Development and release builds run the same checks. You can [compare a draft with your iPhone](#compare-a-draft-with-your-iphone) first. A release build opens with no layout and one **Read iPhone** button. The development build opens on an invented phone instead, and adds an [offline rehearsal](#practice-apply-and-restore) and an [MCP server](#propose-the-same-moves-with-mcp). Save a profile to keep an arrangement on your Mac after quitting. Unsaved drafts and undo history stay in memory.

## Install

Download the ZIP from the [latest release](https://github.com/astings/homefolio/releases/latest), unzip it and move Homefolio to Applications. It needs Apple silicon and macOS 26 or later. [Support and privacy](docs/SUPPORT.md) lists what was checked and what the app stores and sends.

## Try the Mac prototype

On macOS with stable Rust and Xcode, run the following from the repository root. This builds an ad hoc signed development app for local testing.

```sh
./mac/package.sh
open target/Homefolio.app
```

Use `open target/Homefolio.app` for the Homefolio icon in the Dock. During development, `cargo run --locked -p homefolio-mac` starts the executable directly, outside the bundle that supplies the icon.

The development app starts offline with eight invented pages based on the [two-page fixture](tests/fixtures/phone.plist). Try finding **Lantern** on page 8. Its missing artwork is intentional.

A release build has no sample. It opens with one **Read iPhone** button, and every other command does nothing until a phone has been read. **File ▸ Backups…** and **Compare with iPhone** ask for a read first. Nothing is stored on the Mac before one.

To read a phone, connect one trusted iPhone by USB, unlock it and confirm trust in Finder. Choose **Read iPhone** or press **⌘R**. Check the model and OS in the toolbar. While a new layout's icons load, the canvas shows one "Reading iPhone…" indicator with a count. The pages appear once every icon has arrived or failed, or after 8 seconds; **Esc** shows them at once. Once a phone is connected, the toolbar button gives way to the main action, and **⌘R** or **File ▸ Read iPhone** reads again. If you unplug, keep editing and choose **Read iPhone** after reconnecting. A matching read keeps your changes and undo history. If the phone's layout has changed and the draft has changes or undo history, a dialog asks first. **Keep Draft** or **Esc** keeps editing. **Load iPhone Layout** or **⌘Return** replaces the draft.

| Action | How |
| --- | --- |
| Find | Press **⌘F** and type or paste a name. The field shows the match count. Use **↑** and **↓** or the arrows beside it to cycle matches, then **Return** to focus one. |
| Navigate | Scroll the strip of pages sideways, or use the page dots, **1–9**, **[** and **]**. Drag the zoom slider or press **⌘−**, **⌘=** and **⌘0** to see more pages at once. Every page shows the same dock. Press **D** to focus it. Use arrows, **Tab**, **Home** or **End** to choose a position. |
| Move | Drag an icon onto an empty cell to place it there. Nothing else moves. Drop on the upper middle of another icon to swap the two, even across pages or with the dock. Drop on its left or right edge to insert before or after it. Icons shift forward up to the first empty cell. A bar and outlines preview the move. **⌥Return** inserts the selection before the focused icon. Drag onto a page dot to take the first free cell on that page. Dragging near either edge scrolls the strip. You can also click a source and destination, or press **Space** on a source and **Return** at the destination. Several selected icons fill the target and the empty cells after it. |
| Nudge | Press **⌘←**, **⌘→**, **⌘↑** or **⌘↓** to move the selected or focused item one cell. Past the left or right edge of a page it goes to the neighbouring page. At the top or bottom it stops. The same rules apply as for a drag. |
| Park on the shelf | Press **⇧⌘L** or use the right toolbar button to open the shelf. Drop apps, folders and widgets there while you rearrange, then move them back. The shelf stays open while it holds anything. It is not part of the phone layout. |
| Add or remove apps | Press **⌘L** to open the App Library, which lists installed apps that are on no page. Move one onto a page, folder or the dock to add it. Move an app into the library to take it off the Home Screen. |
| Reorder pages | Drag a page's caption onto another page, or press **⌥⌘←** and **⌥⌘→** to move the current page. One undo puts it back. |
| Add and delete pages | Click the **+** tile after the last page, or open a page's menu with the **…** button on its caption (or right-click the caption) and choose **Add page before** or **Add page after**. A new page is empty. **Delete page**, or **⌘Delete** with nothing selected, sends the current page's items to the shelf in one undo step. A page that holds a protected item, such as a web clip, cannot be deleted, and the menu says why. At least one page always remains. |
| Close gaps | Right-click a page caption and choose **Close gaps on this page** to pack its icons up and left. Other pages stay as they are. |
| Select several | Use **⌘-click** or **Space** on each icon. Selection order determines insertion order. **Esc** cancels. |
| Swap or group | On a page or the dock, drag one app over another, or drag an app and a folder together in either direction. Aim down the middle. The **arrows above** swap positions. The **folder with a plus below** groups two apps at the target, or adds the app to an existing folder’s last page. The active symbol brightens. The left and right edges still insert. **⌘Z** undoes either action. |
| Open a folder | Click a folder or press **Return** to open its drawer beside the page. Drag apps between the drawer and any page. **Esc**, the close button or a second click closes it. With an app selected, **Shift-click** or **Shift-Return** swaps with the folder. A badge shows how many apps a folder holds. Hover over a folder to preview them all. |
| Create, rename and ungroup folders | **⌘-click** the apps, then click **New Folder** (the folder with a **+** beside **Organize**). You can also press **⌥⌘N**, choose **New folder with…** in the right-click menu or hold **Option** while dropping an app on the middle of another app. The new folder opens with its name selected. Type a name and press **Return**, or **Esc** to keep "Folder". Click the name in an open folder, or choose **Rename…** on a folder, to rename it. **Ungroup** in a folder's right-click menu puts its apps in the next empty cells, then on the shelf. A folder disappears when its last app leaves. The changes sheet lists new, renamed and removed folders. |
| Use menus | Every command is in the menu bar with its shortcut. Right-click an icon to select it, send it to the shelf or remove it from the Home Screen. Right-click a page caption to move the page. |
| Review and revise | **⌘I** opens a sheet that lists every change, including displaced items. Scroll it, or press **↑** and **↓**. Click a change to go to it. **Show full layout** lists every page. Use **⌘Z** and **⇧⌘Z** to undo and redo. **Discard Changes** is one edit, so **⌘Z** brings the changes back. |
| See the wallpaper | After a USB read, the editor shows the iPhone's Lock Screen wallpaper behind the pages and keeps a copy on this Mac for that phone. It shows sharp, with the clock, date and bars blurred away. If the phone gives none, the editor shows a heavy blur of the Home Screen preview, which has the icons drawn in. If the phone gives neither, the status says so and the last copy stays. The development sample shows a built-in picture. A phone set up with a different Home Screen wallpaper still shows its Lock Screen one: the editor cannot tell them apart. There is nothing to choose, and nothing is ever sent to the phone. |

For a keyboard walkthrough in the development app, find Lantern and press **Return**. Press **Space**, **1**, **Return**, **End**, **Return** to put it in Travel. Press **D**, **Space**, **→**, **Return** to reorder the dock. Review with **⌘I**, then undo twice.

Positions are approximate. Empty cells stay empty, and moving an app never shifts the other icons. When you drag a widget, its card follows the pointer where you grabbed it, and an outline shows the cells it will cover from the card's top-left cell. Apps under it go to the cells it left, then to the nearest empty cells on that page. The outline turns dashed with a lock when the drop is refused. A widget one row down is one drag within its own tile, or **⌘↓**. Widgets draw as cards tinted from their app's icon, with its name and the widget size. They do not show live content. A widget moves between pages and the shelf as a whole block, and cannot enter the dock, a folder or the App Library. Dropping an app on a widget is refused. Web clips, display-only and unknown records are protected. They keep their cell and their place in the page's list, and move only with their whole page. A move that would change that, or overflow a list, is blocked. Apply tells the iPhone which cells stay empty before an app. A gap before a folder, a widget or a web clip closes on the phone, and so does any gap the editor did not send itself. A gap closed by hand on the phone comes back with the next Apply. See the [research note](docs/RESEARCH.md#g1-gaps-over-usb). iOS may remove empty pages. The editor cannot establish hidden pages. See the [device checks](docs/RESEARCH.md#s04-results) for limits.

## Compare a draft with your iPhone

1. Read the iPhone with **⌘R**. Arrange the draft on the Mac and empty the shelf. To keep a local copy, open **Profiles** with **⌘P**, press **⌘S**, name it and press **Return**, then **Esc**. A profile reopens on the same phone after its layout or apps change.
2. Press **⌘I** to check the changes, including any **Remove from Home Screen** entries. To try the comparison without changing your phone, swap two dock icons in the draft only.
3. Choose **File ▸ Compare with iPhone**. A fresh USB read checks the selected phone against the draft and keeps your changes and undo history. The result appears in the status line. For the dock test, expect a difference. Press **⌘Z** and compare again.

To follow a draft on the phone, make the desired moves by hand and compare again. A difference can point to the grid, inventory, dock, page count or first differing page. A match covers only the icon order. Check spacing, page visibility, widget settings and App Library membership on the phone.

## Apply and restore an iPhone layout

1. Press **⌘R** to read the unlocked iPhone, edit the draft and empty the shelf.
2. Choose **Apply to iPhone** in the toolbar, or press **⌘I**. The sheet lists the moves, folder edits and any removals from the Home Screen. **Show full layout** lists every page. Choose **Apply** or press **⌘Return** to write. **Return** alone never writes. **Cancel** or **Esc** leaves the draft intact. The app checks the selected phone, iOS build, original layout, grid and inventory again. It skips unchanged layouts and verifies a new local backup before sending once.
3. When the read-back matches, the sheet closes, Homefolio reads the phone again and the status says **iPhone updated**. Check every page, folder, widget, dock icon and the App Library. The USB request replaces the full icon state. iOS may rearrange apps, close gaps, change visibility or reset widgets. If the result differs, the sheet says how and offers **Load iPhone Layout**. If it could not be confirmed, use **Check Again**. Nothing is retried automatically.

**To restore**, choose **File ▸ Backups…**. Backups are listed newest first by age. One is saved before every change, and **Back Up Now** saves one by hand without sending anything. Select a backup and choose **Restore…**. Homefolio compares it with two fresh reads and skips a match. Check the summary, or **Show layout**, and choose **Restore**. Restore keeps the earlier backup and backs up the current layout before sending. A changed grid or inventory blocks a stale restore.

**To remove an extra page while keeping your approved edits**, use the development build. Press **⌘R**, then choose **File ▸ Backups…**. Select the backup from that Apply and choose **Review extra page…**. This option appears when the recorded result shows a new last page of previously unplaced apps. It serves backups from the first development write, which did not yet name the apps to keep off the Home Screen, so release builds leave it out. Homefolio checks that the phone still matches that result. Check the listed removals and the intended layout before choosing **Confirm removal from Home Screen**. The apps stay installed. This sends the full approved layout again with an explicit list of apps to keep off the Home Screen. The [correction has been tested offline](docs/RESEARCH.md#s14-extra-page-recovery). Check the phone, including widget settings, after sending.

Backups cover the observable layout. They cannot recover the whole phone or guarantee that iOS will restore widget settings, hidden pages or spacing.

Backups are local and unencrypted under `~/Library/Application Support/Homefolio/<phone key>/Recovery/`. Each attempt uses a new private directory with `before.plist`, the layout that was sent and any recorded read-back. They include the app inventory and decoded layout. A changed phone or iOS build blocks reuse.

## Practice Apply and Restore

In the development app, choose **File ▸ Simulate Apply and Restore…**. Review the swap of Clock and Notes on an invented page. Choose **Confirm simulated apply**, then **Review restore…** and **Confirm simulated restore**. Press **Esc** to return to your layout. The exercise works offline and never changes the open draft or the iPhone. Release builds leave this command out.

Each run keeps two sample recovery files under `~/Library/Application Support/Homefolio/Rehearsals/swap-*/` if you complete both steps. Homefolio saves and reopens `before-apply.plist` and `before-restore.plist` before their respective changes. These files contain invented data only. See the [verification results and limits](docs/RESEARCH.md#s14-mac-rehearsal-and-usb-comparison).

## Try Work and Weekend offline

These steps use the development app's sample. In a release build, read an iPhone first: the same commands then work on its layout, with your own apps and categories.

1. Press **⌘P** for Profiles, then **⌘S**. Type **Weekend** and press **Return** to save the original demo. Press **Esc** to go back.
2. Press **⌘O** for Organize. The demo suggests Files, Messages and Focus for Business on page 5, plus Photos, Podcasts and Books for Entertainment on page 6. The dock, Travel and uncategorized apps stay put.
3. Use **Previous** on Business to try page 4. The footer says that the page is full. Use **Next** to go back, or **Use folder** to target the existing folder with the same name. Previous and Next cycle through all existing pages and folder pages.
4. Choose **Add to draft** (**⌘Return**) to accept the preview. Check **⌘I**, then **Esc**. Save this arrangement as **Work**. Reopen the app and use **Profiles** (**⌘P**) to switch between the two. Each thumbnail samples the first page and dock. Click a profile to open it. One **⌘Z** reverses a switch or bulk edit.

Use **Rename** or **Duplicate** in Profiles. **⌘Backspace** clears the proposed name. Existing names are protected. A profile opens only on the phone it was saved for, and still opens after that phone's layout or apps change. Apps go where the profile put them, matched by bundle identifier. Folders are matched by name, created when the phone has none of that name, and removed when the profile does not use them. Apps installed since follow the last item of the profile's last page, then fill new last pages. Apps deleted since leave their cell empty. The picker counts both beside the name, such as **2 new · 1 missing**. Opening never changes the saved file, while **Rename** and **Duplicate** save the arrangement as it opens now.

A profile stays shut, with the reason beside its name, when the grid changed, when a widget or another item Homefolio cannot move was added, removed or moved, when an app or a folder name it needs appears twice, or when a profile saved by an earlier build takes an app out of the App Library and the App Library has lost an app since. Read the phone again to refresh the source before opening the picker.

### Choose what to organize

Use **Selection**, **This page** or **All pages**. All pages covers loose apps and leaves the dock and folder contents alone. Select individual apps to include them, or open a folder and choose This page. A group that would shift an excluded item is blocked.

- **Name** sorts alphabetically. **Color** sorts loaded icons by average hue, with neutrals last. Missing images keep their positions. Click Color again to include newly loaded art. For This page or All pages, **Unpack folders** takes the apps out of the folders there before sorting.
- **Category** shows invented categories, marked **Example**, only in the development app's sample. On a phone, apps start **Uncategorized**. Categories come from your own choices and, on request, from the App Store. **Get App Store categories** sends Apple the app identifiers of the listed apps that have no category yet, with the Mac's country code and nothing else. Apps that store does not know are asked once more in the US store. The answers are kept on the Mac. Click the category by an app, type a label and press **Return** to save it locally. An empty label clears the assignment. **Your choice** applies to the same bundle on that phone and survives layout undo. With **Pages**, choose a destination for each group before adding the changes to the draft. On a phone the list starts on **New folders**, which needs no destination.
- **New folders**, beside **Pages** at the top of the category list, turns each category with at least two apps in scope into a new folder named after the category, at the place of its first app. A category named exactly like one existing folder adds its apps to that folder instead, even a single app. The preview lists each folder with its app count and where each app comes from. A category that would shift a protected item, a category with one app and no folder of its name, and uncategorized apps stay in place. One **⌘Z** undoes it all. In the demo, Business and Entertainment already have a folder, so three apps join each.

Profiles, category choices and App Store categories live under `~/Library/Application Support/Homefolio/`, separated by phone, with one more folder for the development sample. Profiles contain the original layout, app inventory, App Library order and saved arrangement, including empty cells and added or deleted pages. Profiles saved before empty cells existed open packed first-fit. A phone's draft that differs from its layout is kept beside them as `draft.plist`, so quitting loses nothing: the first read of that phone after a launch brings it back as one edit that **⌘Z** reverses, and the demo keeps none. These private local files are unencrypted. Homefolio asks the App Store only when you click **Get App Store categories**, and never for the sample.

### Propose the same moves with MCP

MCP is in the development app only. Press **⌘K** (**View ▸ MCP Server…**) and choose **Test server** to check the bundled server without sharing a draft. If a phone layout is open, choose **Open offline sample** to keep your edits in the original window. Choose **Share sample draft** in the sample window and follow the [local client setup and six-move example](docs/MCP.md). On a page, a move targets an entry index. An empty cell is a valid destination, and a destination that holds another item must be one of the moved items' old places.

Sharing starts off. While enabled, clients running under your Mac account can read the sample's names and positions, including later edits. They may forward that information to a model provider.

Review the proposal in Homefolio. **Accept into draft** makes one undoable edit. **Dismiss** leaves the draft unchanged. **Revoke access** stops sharing and clears any pending proposal. Opening a profile or starting an iPhone read also stops sharing. MCP has no access to live layouts or device actions.

A release build has no MCP command, no **⌘K** and nothing to share. Its `--mcp` entry point still starts and lists both tools. A call answers "No shared draft. This version of Homefolio cannot share one."

## Test layout changes offline

Run `cargo test --locked -p homefolio` to exercise the [draft model](src/lib.rs) and probe with [invented data](tests/fixtures/phone.plist). Run `cargo test --locked -p homefolio-mac` for the [editor interactions](mac/src/tests.rs) and reconnect checks.

The draft tracks each placement separately, so moving Maps on page 1 leaves the other Maps icon in the dock. The preview compares the current draft with the original snapshot, including items shifted by an edit. Undoing all edits clears the preview. Inventory entries without placements stay off the pages.

The [fixture tests](tests/draft.rs) use ordered lists. Moves target the final index after removal. Page capacity uses simulated widget footprints. The model cannot establish where iOS leaves gaps or whether a write would preserve the layout.

Run `cargo test --locked --offline -p homefolio --test recovery` for the [synthetic Apply and Restore rehearsal](docs/RESEARCH.md#s13-preservation-matrix). It checks a two-app swap and its reversal, including the dock and apps kept off the Home Screen. These tests use in-memory devices and temporary recovery copies separate from profiles.

## Run the probe

On macOS with a current stable Rust toolchain and Xcode Command Line Tools, run the offline example first. It uses an [invented two-page phone](tests/fixtures/phone.plist) and never opens a device connection.

```sh
cargo run --locked --bin probe
```

For a live comparison, connect only the intended iPhone over USB, unlock it and confirm trust in Finder. Run the following command twice if you want to compare before and after unplugging and reconnecting the phone.

```sh
cargo run --locked --bin probe -- --usb
```

Each invocation opens fresh service connections for two reads. Compare the dock, page item counts, folders and widgets with the screen. Each folder or widget counts as one top-level item regardless of size. The last line compares the decoded layout, grid metrics and sorted inventory. A mismatch exits with an error. A missing icon sample is reported as `unavailable`.

The probe uses an existing pairing. It prints the model, OS build, counts and image diagnostics. It keeps identifiers, layout and icon bytes in memory and writes nothing to the iPhone. A successful comparison cannot establish that an edit would preserve everything.

## Check the workspace

The [Mac CI workflow](.github/workflows/ci.yml) runs on pull requests and pushes to `main`. Reproduce the checks locally without a phone or signing credentials.

```sh
cargo fmt --all --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked
./mac/package.sh
./mac/check-mcp.sh target/Homefolio.app
```

The bundle check uses `jq` to verify the MCP version and both tools without sharing a draft. Regular CI builds the development app. The owner can manually [build a Mac draft release](docs/RELEASE.md) for Developer ID signing, Apple notarization and clean installation checks.

Only [builds with updates](docs/UPDATES.md) include **Homefolio → Check for Updates…** and **Update Settings…**. Daily checks start off. You choose when to download and install. The restart [waits](docs/UPDATES.md#what-users-control) while any window has unsaved changes, an open sheet, MCP sharing or a phone job. The feed is a file of the newest published [release](docs/UPDATES.md#the-10-channel).

## Project documents

| If you want to… | Read |
| --- | --- |
| Walk through the intended experience | [Product brief](docs/PRODUCT.md) |
| Understand what the reference projects found and what we still need to test | [Research notes](docs/RESEARCH.md) |
| Know what 1.0 was checked on, what stays on the Mac and what leaves it | [Support and privacy](docs/SUPPORT.md) |
| See the original milestones and remaining work | [Roadmap](docs/superpowers/plans/2026-12-25-homefolio.md) and [v1 implementation plan, S11–S17](docs/superpowers/plans/2026-12-25-homefolio.md#v1-implementation-plan) |
| Pick up work from another agent | [Agent instructions](AGENTS.md) and [live handoff log](docs/LOG.md) |
