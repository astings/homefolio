# Handover: bundle the Homefolio app icon

Written 2026-12-26 by Claude (design session with the owner, no code changes). Read [AGENTS.md](../../AGENTS.md) and the [log](../../docs/LOG.md) first. This note covers only what they don't.

## Goal

Make the packaged `Homefolio.app` show the new icon in the Dock and Finder. The artwork is finished and approved by the owner. Your job is packaging only.

Done means: `./mac/package.sh` produces an app that contains `Contents/Resources/AppIcon.icns`, references it from `Info.plist`, still passes signature and MCP checks, and visibly shows the icon on the development Mac.

## Where things stand

The assets are in this folder. They are untracked. Nothing else in the repository was changed.

| File | What it is |
| --- | --- |
| `homefolio-icon.svg` | Master. 1024 canvas, 824 shape with 100 px margins, soft shadow. |
| `homefolio-icon-small.svg` | Simplified drawing for small sizes (bare fan, one tile). |
| `AppIcon.iconset/` | Ten PNGs, 16 to 1024. The 16, 16@2x and 32 slots use the small drawing. The rest use the master. |
| `AppIcon.icns` | Built from the iconset on Linux by a hand-written encoder. See the first caveat. |
| `homefolio-icon-fullbleed.svg`, `.png` | Flat square, no margin or shadow. For a README or website. Not needed here. |
| `layers/` | Four flat SVG layers on a 1024 canvas, intended as Icon Composer input. Not needed here. |

Not done: [`mac/package.sh`](../package.sh) never creates `Contents/Resources`, and [`mac/Info.plist`](../Info.plist) has no icon key.

## Caveats you should know before starting

1. **The `.icns` has never been opened by macOS.** Its structure was checked only against my own decoder. Rebuild it with Apple's tool before relying on it (step 1).
2. **Legacy `.icns` on macOS 26 and later is unconfirmed.** The app targets macOS 26.0. Apple's preferred format there is an Icon Composer `.icon` compiled into `Assets.car`. Developer forum reports say a plain `.icns` in the bundle still displays, with system lighting applied. I found no Apple documentation confirming this. Treat step 5 as the real test.
3. **The PNG renderer is not in the repository.** The PNGs were rendered from the two SVGs with resvg. If you need to re-render, use any SVG renderer that supports `feGaussianBlur`, and keep the slot mapping in the table above.

## Steps

1. Rebuild the icon file on the Mac and confirm it is readable.

   ```sh
   iconutil -c icns mac/icon/AppIcon.iconset -o mac/icon/AppIcon.icns
   iconutil -c iconset mac/icon/AppIcon.icns -o "$TMPDIR/roundtrip.iconset" && ls "$TMPDIR/roundtrip.iconset"
   ```

2. Add the key to `mac/Info.plist`.

   ```xml
   <key>CFBundleIconFile</key><string>AppIcon</string>
   ```

3. In `mac/package.sh`, copy the file into the bundle after the executable is installed and before either `codesign` call. Resources are sealed by the signature, so the order matters. Both the development and `--candidate` paths must get it.

   ```sh
   mkdir -p "$app/Contents/Resources"
   cp mac/icon/AppIcon.icns "$app/Contents/Resources/AppIcon.icns"
   ```

4. Track the assets in Git. [`finish-ci.sh`](../finish-ci.sh) and the hosted release package from a clean checkout of a commit, so an untracked `.icns` would make `package.sh` fail there. Commit at least `AppIcon.icns`, `AppIcon.iconset/` and the two master SVGs. The folder is about 760 KB.

5. Check the result.

   ```sh
   ./mac/package.sh
   test -f target/Homefolio.app/Contents/Resources/AppIcon.icns
   plutil -extract CFBundleIconFile raw target/Homefolio.app/Contents/Info.plist
   codesign --verify --strict target/Homefolio.app
   ./mac/check-mcp.sh target/Homefolio.app
   open target/Homefolio.app
   ```

   Then look at it: Dock, Finder icon view, Finder list view (the 16 px slot) and Get Info, in light and dark appearance. Finder caches icons. If the old generic icon persists, copy the app to a new path before judging. `cargo run -p homefolio-mac` has no bundle and will not show the icon.

6. Close the session as [AGENTS.md](../../AGENTS.md#close-a-session) describes. CI runs `cargo fmt`, Clippy and tests even though no Rust changes, so run them. Add a log entry that separates what you saw on the Mac from what you only ran.

## Boundaries

- **Do not change the artwork, colors or the PNGs.** If something looks wrong at a given size, report it.
- **Leave S09 alone.** The 6.2 draft, `dist/` and `target/candidate/` must stay as they are. Do not run `package.sh --candidate`, `sign.sh`, `notarize.command`, `stage.sh` or dispatch `rehearsal.yml` in this checkout. If you want to prove the candidate path, do it in a throwaway clone. The icon ships with the next build.
- **Expect a conflict with S10.** Branch `s10/updates` rewrites the same part of `package.sh`: it adds its own `mkdir -p "$app/Contents/Resources"` inside an updates-only branch, splits the `codesign` call in two and switches verification to `--deep`. Put the icon copy outside that conditional so it runs for every build. Coordinate through the log before editing if S10 is active.
- **No session ID exists for this work.** It is not in the roadmap. UI1 set the precedent for an off-roadmap ID. Use `ICON1` unless the owner names another, and record it under **Now** before you start.
- `.claude/` is untracked and `Certificate.p12` is ignored. Leave both out of your commit.

## Stop and ask the owner if

- The icon appears shrunk on a grey plate, cropped, or with a visible double border on macOS 26 or later. That means the system is treating it as non-conforming, and the fix is the Icon Composer route (`layers/` is the starting material). That is a larger change with its own build step and needs the owner's decision.
- `iconutil` rejects the iconset.
- The S10 merge has landed or is in review and your change no longer applies cleanly.

## Design record

For anyone who later needs to extend the identity. The concept is "Folio": saved layouts as a fanned hand of cards, with the front card drawn as a Home Screen (four tiles and a dock). The owner chose it over five other directions, then chose the Midnight palette.

| Role | Hex |
| --- | --- |
| Ground | `#1B1F3B` (gradient `#2A2F5C` to `#161A33`) |
| Back pages | `#7F77DD` purple, `#5DCAA5` teal |
| Back-page tiles | `#AFA9EC`, `#9FE1CB` |
| Front page | `#FFFFFF` |
| Front tiles | `#D85A30`, `#378ADD`, `#EF9F27`, `#D4537E` |
| Dock pill and its tiles | `#E4E2F5`; `#1B1F3B`, `#7F77DD`, `#1D9E75` |

The app's UI uses a different palette (slate and teal, see [`board.rs`](../src/board.rs)). The owner preferred Midnight for the icon. Aligning the two is an open design question, not part of this task.

## Starter prompt

> Read AGENTS.md, docs/LOG.md and mac/icon/HANDOVER.md. Claim session ICON1 under Now. Bundle the approved app icon: rebuild AppIcon.icns with iconutil, add CFBundleIconFile to mac/Info.plist, copy the icon into Contents/Resources in mac/package.sh before signing, and track mac/icon in Git. Do not touch the S09 draft, dist/ or target/candidate/. Verify with ./mac/package.sh, codesign, check-mcp.sh and a visual check in the Dock and Finder, then log the result.
