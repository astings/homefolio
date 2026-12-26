# UI2 design: free placement, swaps, widgets, phone wallpaper and pages

Approved by the owner on 2026-12-26. This follows [UI1](../../LOG.md#2026-12-26--ui1-phase-3-menus-sheets-search-field-and-motion) and builds in the order below. Everything here is editor behaviour. No device write is part of this work.

## What the owner asked for

1. Place apps anywhere on a page. Empty space stays empty. Positions are locked: moving one item never shifts the others.
2. Move widgets with a preview of the cells they will land on. Moving a widget one row down must be easy. Widgets should look like more than a bundle name.
3. Dropping an app on another app swaps them.
4. Show the wallpaper from the iPhone when possible.
5. Add, remove and reorder pages easily.

## Decisions taken with the owner

| Question | Decision |
| --- | --- |
| A widget is dropped on cells holding apps | The apps move into the cells the widget left, then into the nearest empty cells on that page. Nothing else moves. |
| Is there a mode that pushes icons along, as before? | No. Locked placement is the only rule. A page command, **Close gaps on this page**, repacks one page on request. |

## 1. Page grid

The draft today keeps every list as an ordered `Vec<PlacementId>` and derives cells by first-fit packing. That cannot express a gap.

- A page list holds items and gap entries (`PlacementId::GAP`). Packing the list first-fit, with each gap taking one cell, gives every item its top-left cell. A stored page list is always padded, so every free cell has a gap entry. Any arrangement without overlaps has exactly one such list. The dock, folder pages, the App Library and the shelf stay ordered lists without gaps.
- `Position.index` stays an index into the list, gaps included. On a page without widgets it equals the cell number. This keeps `Layout`, `Position`, `Change`, proposals and saved data in one shape, and every gap is already a drop target. (Revised while planning. The first draft used the cell number as the index, which would have changed every caller.)
- A phone read and the fixture still supply ordered lists. The first layout is packed first-fit, as today. After that an item's cell changes only through an edit that names it or displaces it.
- Validation rejects overlapping footprints, footprints outside the reported grid, widgets off pages or the shelf, and protected records that left their cell. The existing identity, folder and App Library rules are unchanged.
- `materialize` writes page items in row-major order of their top-left cells. Gaps are not written. The review sheet says so: gaps exist in the editor only, and whether iOS keeps them over USB is untested ([research](../../RESEARCH.md#the-first-experiment)).
- **Close gaps on this page** repacks one page first-fit in row-major order as one undoable edit. Protected records keep their cells.
- Profiles saved before this change open packed first-fit. New profiles store cells. MCP `read_draft` and `propose_moves` use the cell number for pages.
- Review describes a page move as "row 2, column 3 to row 5, column 1" with one-based numbers.

## 2. Drop rules

One Rust function decides the result of a move. Drag, keyboard, the right-click menu and MCP all call it, and the preview uses the same function without committing.

| Target | Result |
| --- | --- |
| Empty cell on a page | The item lands there. Nothing else moves. |
| An app or folder, anywhere | The two swap places, including across pages and with the dock. |
| A widget dropped on any page cells | The widget lands. Each displaced app or folder goes to a cell the widget left if one is free, otherwise to the nearest empty cell on that page in row-major distance. |
| An app dropped on a widget | Refused. Widgets are moved, not swapped under. |
| A folder, after the existing hover delay | The app goes into the folder, as today. |
| An ordered list (dock, folder page, App Library, shelf) | Insert at the index, as today. A swap applies when the drop is on an item. |
| No room, a protected record in the way, or a full dock | The preview shows the refusal and the drop does nothing. |

A multi-selection dropped on a page fills the target cell and then the following empty cells in row-major order. It is refused if the page lacks room.

Keyboard: arrow keys with **⌘** move the selection one cell in that direction under the same rules, so **⌘↓** moves a widget one row down. Moving past the page edge goes to the neighbouring page, as today.

## 3. Widgets

- **Drag preview.** While a widget is dragged over a page, an outline of its full footprint (2×2, 4×2 or 4×4) snaps to the grid, clamped to the page. Apps it would displace show where they will go. A refused position draws the outline in the refusal style with a symbol, so it does not depend on colour.
- **Appearance.** A rounded card tinted from the owning app's icon colour (the organizer already computes it), with that app's icon, its name and the size name. A stack draws as layered cards with a count. The phone does not provide widget pictures over USB, so the card never claims to show live content.
- **Shelf.** Widgets on the shelf keep their proportions and no longer draw as one cell.
- The "Fixed position" caption goes away for widgets. Protected records keep it.

## 4. Wallpaper from the iPhone

- After each successful read, ask SpringBoard for the Home Screen wallpaper preview (`getWallpaperPreviewImage`, already in the locked `idevice` crate). It is a read. No new dependency.
- Show it behind the pages. A picture chosen on the Mac takes priority. The footer's Wallpaper control gains **Use iPhone wallpaper** and **Choose picture…**.
- Cache the image in the app's per-phone data directory, beside the icon cache and outside the repository. The offline sample has no phone wallpaper.
- If the phone refuses or returns no image, keep the current background and report it once in the status message. A failure never blocks the layout read.
- Tested first against a fake reply. A hardware read needs the owner's go-ahead in that session.

## 5. Pages

- **Add.** A "+" tile after the last page, and **Add page before** and **Add page after** in the caption menu. A new page is empty.
- **Delete.** In the caption menu. An empty page is removed. A page with items sends them to the shelf in the same undo step. A page holding a protected record cannot be deleted, and the menu says why.
- **Move.** Dragging a caption stays, and now shows an insertion bar between pages. **⌥⌘←** and **⌥⌘→** stay.
- The model stops requiring the original set of page keys. Pages are numbered by order. At least one page always remains.
- `materialize` writes the pages that exist. Empty pages are written as empty lists. What iOS does with an empty page is untested and the review says so.

## Out of scope

Live Apply and Restore, creating or resizing widgets, changing the wallpaper on the phone, showing real widget content, and hidden pages.

## Tests

- **Rust model:** place on an empty cell, swap within a page, across pages and with the dock, widget displacement into freed and nearest cells, every refusal, multi-selection fill, close gaps, add, delete and move a page. Each checks one undo and one redo, and that a refusal leaves the draft untouched. Old profiles open packed.
- **GPUI offscreen:** the widget outline at a valid and a refused position, a drop that swaps, the "+" tile, and the caption insertion bar, in light and dark appearance.
- **USB:** wallpaper success, refusal and missing data against the fake SpringBoard used by the existing icon tests.
- **Close:** `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`, relative links and `git diff --check`.

## Build order

1. Page grid and drop rules in Rust, with the tests above.
2. Board: drop targets on every cell, swap and placement previews, **⌘** arrows, **Close gaps on this page**.
3. Widget outline and cards.
4. Pages: add, delete, insertion bar.
5. Wallpaper read and menu.
6. Profiles and MCP on cell numbers, documentation and the log.
