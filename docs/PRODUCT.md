# Product brief

Someone with ten pages of apps should be able to find a familiar icon, move it to the right page and understand exactly what will change on their iPhone. The Mac earns its place by showing several pages at once and making the result easy to revise.

## A first session on the Mac

1. **Connect.** Plug in an iPhone over USB. Show which phone is selected, how to unlock or trust it, and how to retry a read. Never guess between two connected phones.
2. **Recognize the screen.** Show the dock once and pages in order. Fit multiple pages side by side when space allows. On a smaller window, keep page navigation and the drop destination visible. Show the grid and icon art reported by the phone. Label any approximation.
3. **Arrange.** Search by name, drag across pages, rearrange the dock and move items into or out of folders. Open a folder in a drawer beside its page, with every icon still visible, and create, rename and ungroup folders. Let people place an item on any empty cell, swap two icons by dropping one on the middle of the other, and insert by dropping on its left or right edge, which shifts the following icons up to the first empty cell. Keep every other position locked. Show where a move lands, including the cells a widget will cover, and any refusal before dropping. Let people add, delete and move pages, and close the gaps on one page on request. Support keyboard moves, multi-selection, undo and redo. Let people cancel a drag without disturbing the layout.
4. **Review.** Summarize changed pages and expand to individual moves, including side effects on other pages. Keep the draft editable if the phone disconnects. Reconnect and check for changes before applying.
5. **Verify.** Show whether the phone matched the draft, differed, or could not be checked. Offer a way back to the last verified layout when available.

### Icons are part of navigation

- When dragging two apps or an app and a folder together on pages or the dock, let either item start the drag. The upper half swaps them. The lower half groups two apps in a new folder at the target or moves the app into the existing folder. Leave the sides for insertion. Holding a dragged app over a folder does not open it, and neither does dropping it there. Use translucent arrows and a folder icon, with higher opacity for the active action. Keep the action and both names in the accessibility label.
- Load page structure and labels first. While a new layout's icons arrive, show one loading indicator with a count instead of pages filling in, then reveal the pages when every icon is answered or after 8 seconds. Request visible pages first. A missing image gets a stable, legible placeholder with its name. Late images must never move a drop target.
- Read first. Ask only when the phone's layout differs and loading it would replace changes or undo history. Esc keeps the draft.
- Quit and Close never ask. Keep a phone's unapplied draft on the Mac and bring it back on the first read of that phone after a launch, as one edit that undo reverses.
- Preserve proportions and sharpness on Retina displays. Keep cache entries separate by phone and refresh stale artwork. Check alternate icons, long and duplicate names, folder previews and missing images. Never identify an item by its artwork or display name alone.
- Provide visible focus, VoiceOver names and locations, keyboard access to the same destinations, and feedback that works without color. Test light and dark appearances and window resizing during a drag.

## Three ways to prepare another layout

| Action | Expected behavior |
| --- | --- |
| **Save and switch** | Save a named local profile such as Work or Weekend. Pick a thumbnail to open it as a draft for the same phone. Show new, missing or offloaded apps and any incompatible grid before switching. Opening a profile is one edit that undo reverses, so it needs no confirmation. |
| **Organize** | Scope a sort to a selection, page or all pages. Start with name, category and icon color. Offer category groups as pages, existing folders or new folders. Keep the dock and existing folders fixed unless included. Let the user correct a category, see uncategorized apps and undo a bulk change in one step. |
| **Describe a setup** | An opt-in local Model Context Protocol (MCP) server lets a compatible assistant inspect a shared draft, propose moves and explain the result. The assistant interprets the request. Homefolio checks the proposal and presents it in the editor. |

> Give me a Business page and an Entertainment page. Keep my dock and my Travel folder as they are.

A useful proposal names the apps assigned to each page, flags ambiguous apps and leaves unrelated items alone. If Business is too large for one page, offer a folder or another page and show who would move. The user can fix the suggestion by hand, save it as Work, or discard it. Test this same scenario with manual edits, grouping and MCP.

## Applying a draft

**Save Profile** records a reusable arrangement on the Mac. **Apply to iPhone** changes the selected phone. **Restore** prepares a recovery draft from the automatic backup taken before an earlier write. Keep these actions distinct.

1. Bind review to the selected phone, last read and exact draft. Re-read before writing. If the device, layout, inventory or reviewed draft changed, stop and show the conflict. Skip writes for unchanged drafts.
2. Check capacity, item identity and placement, folder membership, dock order and items that must stay off the pages. Block Apply while the shelf holds anything, because parked items have no place on the phone. Show every app moved into the App Library as a removal from the Home Screen. Preserve unknown data. Block writes when the layout cannot be represented safely. Say what cannot be observed, including gaps or hidden pages, in one sentence beside Apply.
3. Require explicit confirmation in the Mac app. Save and validate a durable local recovery snapshot before sending anything. A failed backup cancels the write. Keep earlier backups accessible during a restore.
4. Send once and read again from the phone. Compare the full observable result with the approved draft. If different or uncertain, retain both versions, explain the difference and offer a fresh read. Never retry or roll back blindly. Restore goes through the same review and checks.

**Development and release builds** — Apply, Restore and Backups run the same checks in the same order in both builds. A release build opens with no layout and one **Read iPhone** button. The invented phone, the offline rehearsal and the MCP command are in the development build only. Show the changes, with the complete proposed layout on request. Say that iOS may change spacing, widget settings or visibility, and require one explicit confirmation. Restore the selected full icon state through the same checks. The owner reported on 2027-01-01 that repeated Apply and Restore runs from the development build worked on their iPhone. No agent observed them.

## Proposed first-release limits

- One trusted iPhone at a time, USB, macOS, local profiles and backups. Direct download with Developer ID signing, notarization and signed automatic updates. Verify supported iOS and macOS versions before advertising them.
- Preserve existing widgets, stacks, web clips, gaps and hidden state where proven possible. Creating widgets, changing the wallpaper on the phone, Wi-Fi, iPad and cross-device profile migration can wait. A feature outside editing scope still matters for preservation. The editor shows the phone's wallpaper behind the pages, and no other picture can be chosen. It reads the phone's Home Screen wallpaper preview, which has the icons drawn in, and shows only a blur of its colours. It never changes the phone's wallpaper. The copy stays local.
- Put user corrections first, then App Store genres fetched on request. Label each source and distinguish App Store genres from actual iOS groupings. A lookup that shares app identifiers runs only from a button that says how many it sends. Defer usage-based sorting until a suitable data source and privacy model are established.
- MCP stays in the development build, where it shares the invented phone only. A release build has no MCP command, and its `--mcp` entry point answers that no draft is shared. When MCP reaches a release, it starts with draft access only. Explain that an external client may forward shared data to a model provider. Limit access to the chosen draft and the metadata needed to arrange it. No device writes, raw device identifiers, backups or icon files through MCP in this first version.
