# Homefolio

Arrange an iPhone Home Screen on your Mac. Search for apps, move them across pages, folders and the dock, then review every changed position.

**USB is read-only.** Save a profile to keep an arrangement on your Mac after quitting. Unsaved drafts and undo history stay in memory. Apply and Restore run only in the [fake-phone tests](tests/recovery.rs).

## Try the Mac prototype

On macOS with stable Rust and Xcode, run the following from the repository root. This builds an ad hoc signed development app for local testing.

```sh
./mac/package.sh
open target/Homefolio.app
```

You can also run `cargo run --locked -p homefolio-mac` during development. The app starts offline with eight invented pages based on the [two-page fixture](tests/fixtures/phone.plist). Try finding **Lantern** on page 8. Its missing artwork is intentional.

To read a phone, connect one trusted iPhone by USB, unlock it and confirm trust in Finder. Choose **Read iPhone** or press **⌘R**. Check the model and OS in the toolbar. While a new layout's icons load, the canvas shows one "Reading iPhone…" indicator with a count. The pages appear once every icon has arrived or failed, or after 8 seconds; **Esc** shows them at once. If you unplug, keep editing and choose **Recheck iPhone** after reconnecting. A matching read keeps edits and undo history. If the draft has edits or undo history, reading or rechecking first asks you to confirm, because a different layout or phone replaces them. Press **Return** to go ahead or **Esc** to keep editing.

| Action | How |
| --- | --- |
| Find | Press **⌘F** and type or paste a name. The field shows the match count. Use **↑** and **↓** or the arrows beside it to cycle matches, then **Return** to focus one. |
| Navigate | Scroll the strip of pages sideways, or use the page dots, **1–9**, **[** and **]**. Drag the zoom slider or press **⌘−**, **⌘=** and **⌘0** to see more pages at once. Every page shows the same dock. Press **D** to focus it. Use arrows, **Tab**, **Home** or **End** to choose a position. |
| Move | Drag an icon onto an empty cell to place it there. Nothing else moves. Drag onto the middle of another icon to swap the two, even across pages or with the dock. Drag onto its left or right edge to insert before or after it: the icons from there shift one cell forward up to the first empty cell, and a bar and outlines show this before you drop. **⌥Return** inserts the selection before the focused icon. Drag onto a page dot to take the first free cell on that page. Dragging near either edge scrolls the strip. You can also click a source and destination, or press **Space** on a source and **Return** at the destination. Several selected icons fill the target and the empty cells after it. |
| Nudge | Press **⌘←**, **⌘→**, **⌘↑** or **⌘↓** to move the selected or focused item one cell. Past the left or right edge of a page it goes to the neighbouring page. At the top or bottom it stops. The same rules apply as for a drag. |
| Park on the shelf | Press **⇧⌘L** or use the right toolbar button to open the shelf. Drop apps, folders and widgets there while you rearrange, then move them back. The shelf stays open while it holds anything. It is not part of the phone layout. |
| Add or remove apps | Press **⌘L** to open the App Library, which lists installed apps that are on no page. Move one onto a page, folder or the dock to add it. Move an app into the library to take it off the Home Screen. |
| Reorder pages | Drag a page's caption onto another page, or press **⌥⌘←** and **⌥⌘→** to move the current page. One undo puts it back. |
| Add and delete pages | Click the **+** tile after the last page, or open a page's menu with the **…** button on its caption (or right-click the caption) and choose **Add page before** or **Add page after**. A new page is empty. **Delete page**, or **⌘Delete** with nothing selected, sends the current page's items to the shelf in one undo step. A page that holds a protected item, such as a web clip, cannot be deleted, and the menu says why. At least one page always remains. |
| Close gaps | Right-click a page caption and choose **Close gaps on this page** to pack its icons up and left. Other pages stay as they are. |
| Select several | Use **⌘-click** or **Space** on each icon. Selection order determines insertion order. **Esc** cancels. |
| Use folders | Drop an app onto a folder to put it at the end. Hold it over the folder for a moment to open the folder and choose a cell. Click a folder or press **Return** to open it in a drawer beside its page. The pages slide apart to make room, so no icon is covered, and you can drag apps between the drawer and any page. **Esc**, the close button or a second click closes it. **Shift-click** or **Shift-Return** swaps with the folder instead. A badge shows how many apps a folder holds. Hover over a folder to preview them all. |
| Create, rename and ungroup folders | Select apps and choose **New Folder** (**⌥⌘N**) or **New folder with…** in the right-click menu. Or hold **Option** while dropping an app on the middle of another app. The new folder opens with its name selected. Type a name and press **Return**, or **Esc** to keep "Folder". Click the name in an open folder, or choose **Rename…** on a folder, to rename it. **Ungroup** in a folder's right-click menu puts its apps in the next empty cells, then on the shelf. A folder disappears when its last app leaves. The review lists new, renamed and removed folders and says that they have never been written to an iPhone. |
| Use menus | Every command is in the menu bar with its shortcut. Right-click an icon to select it, send it to the shelf or remove it from the Home Screen. Right-click a page caption to move the page. |
| Review and revise | **⌘I** opens a sheet that lists every change, including displaced items. Scroll it, or press **↑** and **↓**. Click a change to go to it. Use **⌘Z** and **⇧⌘Z** to undo and redo. **Discard all…** in the review requires confirmation and clears history. |
| Set a wallpaper | Choose **Wallpaper** in the footer, or drop a PNG, JPEG, WebP or GIF image on the pages. A picture chosen on the Mac stays on this Mac for the selected phone. After each USB read, Homefolio also asks the iPhone for its Lock Screen wallpaper and keeps a copy for that phone. It shows sharp, with the clock, date and bars blurred away. If the phone gives none, Homefolio falls back to the Home Screen preview, which has the icons drawn in, so only a heavy blur of its colours shows. If the phone gives neither, the status says so and the layout still loads. A phone set up with a different Home Screen wallpaper still shows its Lock Screen one: the editor cannot tell them apart. The Mac picture wins, shown sharp, until you choose **Use iPhone wallpaper** (or **Use iPhone colours** for the fallback), which removes it without asking. Nothing is ever sent to the phone. |

For a keyboard walkthrough, find Lantern and press **Return**. Press **Space**, **1**, **Return**, **End**, **Return** to put it in Travel. Press **D**, **Space**, **→**, **Return** to reorder the dock. Review with **⌘I**, then undo twice.

Positions are approximate. Empty cells stay empty, and moving an app never shifts the other icons. When you drag a widget, its card follows the pointer where you grabbed it, and an outline shows the cells it will cover from the card's top-left cell. Apps under it go to the cells it left, then to the nearest empty cells on that page. The outline turns dashed with a lock when the drop is refused. A widget one row down is one drag within its own tile, or **⌘↓**. Widgets draw as cards tinted from their app's icon, with its name and the widget size. They do not show live content. A widget moves between pages and the shelf as a whole block, and cannot enter the dock, a folder or the App Library. Dropping an app on a widget is refused. Web clips, display-only and unknown records are protected. They keep their cell and their place in the page's list, and move only with their whole page. A move that would change that, or overflow a list, is blocked. Empty cells and empty pages exist in the editor only. Whether iOS keeps them over USB is untested, and Apply is not available on a phone. The editor cannot establish hidden pages. See the [device checks](docs/RESEARCH.md#s04-results) for limits.

## Try Work and Weekend offline

1. Press **⌘P** for Profiles, then **⌘S**. Type **Weekend** and press **Return** to save the original demo. Press **Esc** to go back.
2. Press **⌘O** for Organize. The demo suggests Files, Messages and Focus for Business on page 5, plus Photos, Podcasts and Books for Entertainment on page 6. The dock, Travel and uncategorized apps stay put.
3. Use **Previous** on Business to try page 4. The preview explains that the page is full. Use **Next** to go back, or **Use folder** to target the existing folder with the same name. Previous and Next cycle through all existing pages and folder pages.
4. Choose **Add to draft** (**⌘Return**) to accept the preview. Check **⌘I**, then **Esc**. Save this arrangement as **Work**. Reopen the app and use **Profiles** to switch between the two drafts. Each thumbnail samples the first page and dock. Confirm **Open draft** to switch, or cancel with **Esc**. One **⌘Z** reverses a switch or bulk edit.

Use **Rename** or **Duplicate** in Profiles. **⌘Backspace** clears the proposed name. Existing names are protected. Profiles require the same phone and an exact match to the original read. If the grid, inventory or layout has changed, check the picker for conflicts. Recheck the phone to refresh the source before opening the picker.

### Choose what to organize

Use **Selection**, **This page** or **All pages**. All pages covers loose apps and leaves the dock and folder contents alone. Select individual apps to include them, or open a folder and choose This page. A group that would shift an excluded item is blocked.

- **Name** sorts alphabetically. **Color** sorts loaded icons by average hue, with neutrals last. Missing images keep their positions. Click Color again to include newly loaded art.
- **Category** uses invented suggestions only in the demo. On a phone, start with **Uncategorized**. Click the category by an app, type a label and press **Return** to save it locally. An empty label clears the assignment. **Your choice** applies to the same bundle on that phone and survives layout undo. Choose a destination for each group before adding the changes to the draft.
- **New folders**, beside **Chosen pages** at the top of the category list, turns each category with at least two apps in scope into a new folder named after the category, at the place of its first app. The preview lists each folder with its app count and where each app comes from. Categories with one app and uncategorized apps stay where they are. One **⌘Z** removes all the new folders. In the demo, this makes a Business and an Entertainment folder with three apps each.

Profiles and category choices live under `~/Library/Application Support/Homefolio/`, separated by phone and demo. Profiles contain the original layout, app inventory and saved arrangement, including empty cells and added or deleted pages. Profiles saved before empty cells existed open packed first-fit. These private local files are unencrypted. Homefolio makes no category lookup over the network.

### Propose the same moves with MCP

Click **MCP server** (**⌘K**) and choose **Test server** to check the bundled server without sharing a draft. If a phone layout is open, choose **Open offline sample** to keep your edits in the original window. Choose **Share sample draft** in the sample window and follow the [local client setup and six-move example](docs/MCP.md). On a page, a move targets an entry index. An empty cell is a valid destination, and a destination that holds another item must be one of the moved items' old places.

Sharing starts off. While enabled, clients running under your Mac account can read the sample's names and positions, including later edits. They may forward that information to a model provider.

Review the proposal in Homefolio. **Accept into draft** makes one undoable edit. **Dismiss** leaves the draft unchanged. **Revoke access** stops sharing and clears any pending proposal. Opening a profile, discarding the draft or starting an iPhone read also stops sharing. MCP has no access to live layouts or device actions.

## Test layout changes offline

Run `cargo test --locked -p homefolio` to exercise the [draft model](src/lib.rs) and probe with [invented data](tests/fixtures/phone.plist). Run `cargo test --locked -p homefolio-mac` for the [editor interactions](mac/src/tests.rs) and reconnect checks.

The draft tracks each placement separately, so moving Maps on page 1 leaves the other Maps icon in the dock. The preview compares the current draft with the original snapshot, including items shifted by an edit. Undoing all edits clears the preview. Inventory entries without placements stay off the pages.

The [fixture tests](tests/draft.rs) use ordered lists. Moves target the final index after removal. Page capacity uses simulated widget footprints. The model cannot establish where iOS leaves gaps or whether a write would preserve the layout.

Run `cargo test --locked --offline -p homefolio --test recovery` for the [synthetic Apply and Restore rehearsal](docs/RESEARCH.md#s05-recovery-simulation). Only the in-memory phone can receive a change. Temporary recovery copies are separate from profiles.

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

## Project documents

| If you want to… | Read |
| --- | --- |
| Walk through the intended experience | [Product brief](docs/PRODUCT.md) |
| Understand what the reference projects found and what we still need to test | [Research notes](docs/RESEARCH.md) |
| See the original milestones and remaining work | [Roadmap](docs/superpowers/plans/2026-12-25-homefolio.md) and [v1 implementation plan, S11–S17](docs/superpowers/plans/2026-12-25-homefolio.md#v1-implementation-plan) |
| Pick up work from another agent | [Agent instructions](AGENTS.md) and [live handoff log](docs/LOG.md) |
