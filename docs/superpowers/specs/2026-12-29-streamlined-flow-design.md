# UX1 design: a streamlined flow from edit to iPhone

Approved by the owner on 2026-12-29 ("go ahead with all five"). This follows the [UX1 flow review](../../LOG.md#2026-12-29--ux1-flow-review). The work is on `ux/streamlined-flow`. Nothing here is verified on a phone: see [What is not verified](#what-is-not-verified).

## What the owner asked for

The flow is too conservative, too verbose and hard to navigate. Make it streamlined. Backups are good but belong out of the main flow, because most people will rarely open them.

Today an edit reaches the phone through 7 actions, 3 stacked sheets and 7 notices. The target is 2 actions and one sentence: **Apply to iPhone** in the toolbar, then **Apply** in one sheet.

## Decisions taken with the owner

| Question | Decision |
| --- | --- |
| Do the device checks change? | No. The fresh read, the conflict stop, the verified backup before a write, the single send without retry, the read-back comparison and the shelf and unsupported-layout blocks all stay. They run silently and speak only when they fail. |
| Where do backups go? | They stay automatic before every write. A **Backups** window in the File menu lists them. They leave the review and the result screens. |
| Is there a Revert button after Apply? | No. Restore is not verified on hardware. Add one after [S14](../plans/2026-12-25-homefolio.md) passes. Backups carries an Experimental tag until then. |
| Do the simulation and Compare stay in Review? | No. Compare becomes a File menu command. The simulation stays in development builds only, as a File menu command. |
| Which confirmations become undo? | Discard, and opening a profile. Reading the phone asks only when it would replace unsaved changes with a different layout. |
| What leaves the toolbar? | Read (once connected), Profiles and MCP. All three stay in the menus with their shortcuts. |

## Words

The screens this work touches use four nouns. Other screens keep their text.

| Word | Meaning | Replaces |
| --- | --- | --- |
| layout | What is on the phone or in the editor | USB records, approved layout, read-back, original |
| changes | Edits not yet on the phone | changed positions, edits |
| profile | An arrangement saved on the Mac | draft (in Save draft…) |
| backup | A copy of the phone's layout saved before a write or by hand | copy, recovery copy, Recovery |

"Draft" stays only where it is set against the phone, as in **Keep Draft**. "Recheck" becomes "Read".

## 1. Toolbar

Order: App Library, Undo, Redo, Find, Organize, New Folder, the primary action, Shelf. The MCP and Profiles tools are removed. Organize and New Folder show their labels from 820 points of width (960 today), so they are labelled at the default 940.

The connection is **ready** when a phone has been read and its session has not ended with an error. A read that fails, a disconnect and a declined reload all end the session.

| State | Buttons |
| --- | --- |
| No phone, or the session ended | `review` "Review" (plain) and `read` "Read iPhone" (accent). "Reading…" while a read runs. |
| Ready, development build | `review` "Apply to iPhone" (accent when there are changes). No `read` button. |
| Ready, release build | `review` "Review" (plain). No `read` button. |

The `review` label ends with " · N" when N changes exist, and reads "Back to layout" while its sheet is open, as today. ⌘I still opens it and ⌘R still reads.

Subtitle text under the phone name:

| Today | New |
| --- | --- |
| Reading over USB… | Reading iPhone… |
| USB · Loading icons | Connected · Loading icons |
| USB · Read only | Connected (development build) or Connected · Read only (release build) |
| Disconnected. Draft kept. Reconnect and recheck. | Disconnected · Your changes are kept |
| Draft edited during the read. Draft kept. Recheck to replace it. | Edited during the read · Read again to load the iPhone |

## 2. One sheet to review and apply

⌘I or the `review` button opens one sheet under the live toolbar, as today. It replaces the Review list, the device footer, the Apply confirmation and its full layout dump.

```
Apply to iPhone?                 iPhone 17 Pro · Experimental
3 changes on Dock, Page 8 and Travel
  Maps      Dock 2 → Dock 1
  Calls     Dock 1 → Dock 2
  Lantern   Page 8 → Travel
▸ Show full layout
A backup is saved on this Mac first. iOS may close gaps or remove empty pages.
Discard Changes                              [Cancel]  [Apply ⌘↩]
```

- **Header.** "Apply to iPhone?" when Apply is offered, otherwise "Changes". The phone name follows, with "Experimental" when Apply is offered. The header has no Done button.
- **Headline.** "N changes on A, B and C", where N counts changed positions and folder edits and the names are the changed lists. More than three lists read "A, B and 4 more". With nothing changed it reads "No changes yet" and the rest of the body is empty.
- **Rows.** Folder edits first, then one row per changed position, as today. A move to the App Library reads "Remove from Home Screen · where it was". A row still jumps to its item and closes the sheet.
- **Show full layout** (`show-layout`). A disclosure, closed by default and closed again each time the sheet opens. It shows every list with its apps, in the list that the confirmation showed before.
- **One note** (`apply-note`), muted, one line that wraps:

| State | Note |
| --- | --- |
| Apply offered | A backup is saved on this Mac first. iOS may close gaps or remove empty pages. |
| Apply offered, with folder edits | The same, followed by: Folder changes are untested on a real iPhone, so check them afterwards. |
| Ready, shelf not empty | Move everything off the shelf to apply. |
| Ready, release build | This version can't change the iPhone yet. |
| Session ended | Read the iPhone again to apply. |
| No phone | This is a sample. Read an iPhone to apply changes to it. |

- **Footer.** **Discard Changes** (`reset`) on the left when there are changes. On the right, **Cancel** (`cancel-review`) and **Apply ⌘↩** (`apply-iphone`, accent) when Apply is offered, otherwise **Done** (`close-review`).

Apply is offered when the connection is ready, the build is a development build, the shelf is empty and there is at least one change.

Esc and Cancel close the sheet. ⌘Return applies. Return alone never applies, so a repeated or stray Return cannot write to the phone. A double click counts once.

**Apply** runs the checks that the two confirmations ran before, in one step: build the pending change from the draft, re-check it against the editor, then start the device job. The sheet is the explicit confirmation that [the safeguards](../../PRODUCT.md#applying-a-draft) require. If the change only moves empty space, nothing is sent and the result says so.

## 3. Results

A device job shows one compact dialog, about 500 points wide. Its header is the state's own heading and it has no Done button. Buttons sit in one row, right-aligned, with the primary button rightmost. Esc closes any state except Working.

| State | Screen |
| --- | --- |
| Working | "Applying to iPhone…", "Restoring…", "Saving backup…" or "Checking iPhone…", with "Keep the iPhone unlocked and connected." |
| Verified, result saved | No screen. The sheets close, the phone is read again and the status reads "iPhone updated", or "iPhone restored" after a restore. |
| Verified, result not saved to disk | "iPhone updated" and "The result couldn't be saved on this Mac." **Load iPhone Layout** (`load-iphone`). |
| Different | "iPhone updated, with differences" and one line: the extra-page sentence, "A widget lost its settings. Check your widgets on the iPhone." or "iOS arranged some icons differently." Then "Your previous layout is in Backups." **Load iPhone Layout** (accent) and **Backups…** (`view-backups`). |
| Unknown | "Couldn't confirm the result" and the reason. "Check the iPhone. Nothing is retried automatically." **Check Again** (`check-iphone-again`, accent) and **Backups…**. |
| Stopped | "Nothing was sent" and the reason. **Close** (`close-stopped`). When the phone changed since it was read, **Read iPhone** (`load-iphone`, accent) is the primary button. The heading is "Backup not saved" when Back Up Now fails and "Can't open Backups" when the list cannot be read. |

**Check Again** takes a fresh read, as today. A match is treated as Verified. A difference shows "The iPhone differs from what was sent." with **Load iPhone Layout**.

**Load iPhone Layout** closes the sheets and reads the phone.

A stop because the phone changed, and any result that is shown, end the session. The toolbar then offers Read iPhone instead of an Apply that could only stop again.

The read after a verified Apply replaces the draft without asking, because the phone already holds the draft's layout (see section 5). The working dialog stays up until that read lands, so no edit can be made against the old layout. If the read fails, the status still reads "iPhone updated". A read keeps the page you were on. The loading indicator shows while the icons reload. Reusing the icons already loaded is left out.

## 4. Backups

**File ▸ Backups…** opens the window. Before any phone is read it does not open, and the status reads "Read an iPhone to see its backups", because backups are stored per phone. Listing needs no connection. Back Up Now and Restore report a missing phone as a stopped job.

```
Backups                      iPhone 17 Pro · Experimental   [Done]
[Back Up Now]
  2 hours ago · Before a change            ← selected
  Yesterday · Before a change
  12 days ago · Saved by hand
8 pages · 5 folders · 3 widgets                        [Restore…]
▸ Show layout
Backups stay on this Mac, unencrypted. They hold your app list and layout.
Spacing, hidden pages and widget settings may be missing.
```

- **Rows** (`backup-0`, `backup-1`, …), newest first, in a scrolling list. Each shows its age and its kind. The kind is "Before a change" when the attempt folder also holds the layout that was sent, otherwise "Saved by hand". Clicking a row selects it and validates it, as the Newer and Older buttons did.
- **Age** comes from the file's modification time: "Just now", "N minutes ago", "N hours ago", "Yesterday", "N days ago", "N months ago". Absolute local dates need a time-zone library, so they are left out.
- **Back Up Now** (`backup-iphone`) saves the phone's current layout and selects the new row.
- **Restore…** (`review-iphone-restore`) appears for a valid selection and runs the same checks as today. It leads to a confirmation: "Restore this backup?", the age and kind, the counts, any apps it removes from the Home Screen, **Show layout**, the note "The current layout is backed up first. iOS may close gaps or reset widgets. Restore is experimental.", then **Cancel** (`cancel-send`) and **Restore** (`send-test`, accent). Cancel and Esc return to Backups. Return on the focused Restore button does not send: it takes a click or Space.
- The extra-page sentence and **Review extra page…** appear only when an extra page is detected, as today.
- With no backups the list reads "No backups yet. One is saved before every change to the iPhone."

**File ▸ Compare with iPhone** runs the existing comparison and shows its result in the status pill. The match text becomes "Same icon order as the iPhone. Spacing, hidden pages and widget settings can't be checked." It needs a ready connection and an empty shelf, and says which is missing otherwise.

**File ▸ Simulate Apply and Restore…** exists in development builds only and opens the existing simulation.

## 5. Undo instead of asking

**Discard Changes** restores the layout the draft started from and clears folder edits, as one edit. ⌘Z brings everything back. The sheet closes and the status reads "Changes discarded · ⌘Z brings them back". The second click and its warning are removed.

**Opening a profile** takes one click on its row. The sheet closes and the status reads "Opened Work · ⌘Z to undo", or "Work matches the current layout" when nothing changed. The confirmation and its count are removed. The line about offloaded apps and placeholders moves under the profile list, shown when the phone has any. "Save draft… ⌘S" becomes "Save as Profile… ⌘S".

**Reading the phone** no longer asks first. ⌘R reads, then one rule decides:

| The phone's layout | The draft | Result |
| --- | --- | --- |
| Same as when the draft was read, same phone | Anything | Keep the draft and its history. |
| Different | No changes and no history | Load the phone's layout. |
| Different, but equal to the draft's own layout | Anything | Load it. Nothing is lost. This is the read after Apply. |
| Different | The offline sample | Load it. |
| Different | Edited after the read began | Keep the draft. The subtitle says so, as today. |
| Different | Has changes or history | Ask. |

Asking is a small modal dialog, not a line in the status pill:

```
The iPhone's layout has changed
Loading it replaces 3 unsaved changes.
                        [Keep Draft]  [Load iPhone Layout]
```

With no changes but an undo history, the second line reads "Loading it clears this draft's undo history." **Keep Draft** (`keep-draft`) and Esc close the dialog and end the session, so the toolbar offers Read iPhone again. **Load iPhone Layout ⌘↩** (`load-iphone-layout`, accent) and ⌘Return read again and load the result. Return alone does nothing, because the dialog can appear while you are typing. Keeping the replaced draft for a later undo belongs to draft protection in S12.

## 6. Menus

| Menu | Items |
| --- | --- |
| File | Read iPhone ⌘R, Profiles… ⌘P, Backups…, Compare with iPhone, Choose Wallpaper…, Simulate Apply and Restore… (development builds), Close Window ⌘W |
| View | Unchanged. Review Changes ⌘I and MCP Server… ⌘K stay here. |

The new items have no shortcut and run their action directly, as Choose Wallpaper does.

## Code shape

- `mac/src/connection.rs` holds whether the session ended, the three-way read rule as a pure function and the Compare text.
- `mac/src/board.rs` holds the toolbar, the merged sheet and the small dialog. The sheet frame omits Done for confirmations.
- `mac/src/device.rs` holds Apply in one step, the result screens, the Backups list and the age text. The decision "what does this report mean" is a pure function, so tests cover it without a phone.
- `mac/src/recovery.rs` loses the Review footer. The simulation stays.
- `mac/src/profiles.rs` opens on click.
- `mac/src/main.rs` gains the menu actions and loses the two confirmation flags' key handling.
- `src/usb.rs` gains one hidden constructor, `DeviceKey::fixture()`, so tests and screenshots can show connected screens. No phone has that key, so every USB call with it stops at the device check.

No new dependency.

## What stays

1. The draft is checked against the editor before sending.
2. A fresh read, and a stop when the phone, layout or inventory changed.
3. A backup saved and validated before the write. A failed backup cancels it.
4. One send, no retry and no automatic rollback.
5. A read-back compared with what was sent.

The shelf block and the unsupported-layout block stay too.

## Tests

- Pure functions: the read rule, the report outcome, the headline, the age text.
- Editor tests: the toolbar per state, the sheet per state, Discard as one undo, a profile opening on click, the dialog's Keep Draft and Esc, the Backups list from files in a temporary folder, the simulation from its new entry point.
- No test starts a USB read or a device job. Tests set state directly instead of pressing ⌘R, Apply, Back Up Now or Restore on a connected editor. A test build panics before it would start one, so a mistake fails loudly instead of reading a plugged-in phone.
- The ignored USB test is rewritten to the new entry points. It still never presses Apply.

## What is not verified

No phone was used for this work. Apply in one step, the automatic read after a verified result, Check Again and the restore confirmation are covered by pure-function tests and by reading the code. They need one run on the authorized test device, with S14.

## Documents to update

- `docs/PRODUCT.md`, step 2: explain what cannot be observed in the Apply sheet, in one sentence. Development testing: show the changes, with the complete proposed layout on request.
- `README.md`: the Compare, Apply and restore, Practice and profiles walkthroughs.
- `docs/LOG.md`: the UX1 entry, ownership and a note for S14.
