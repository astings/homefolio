# Homefolio

Arrange your iPhone Home Screen on a Mac, with a keyboard, a mouse and room to see every page at once.

![Homefolio showing three Home Screen pages side by side](docs/images/editor.png)

Connect an iPhone by USB, read its layout, and rearrange apps, folders, widgets and the dock across all pages. When the draft looks right, review the changes and apply them to the phone. A backup is saved on the Mac before every write.

## Features

- **Every page side by side.** Drag icons between pages, folders, the dock and a holding shelf. Zoom out to see the whole phone.
- **Keyboard first.** Find any app with ⌘F, move it with the arrow keys, and undo anything with ⌘Z.
- **Folders and pages.** Create, rename and ungroup folders. Add, delete and reorder pages.
- **Organize in bulk.** Sort by name, icon color or App Store category, or turn each category into a folder.
- **Profiles.** Save arrangements such as *Work* and *Weekend* and switch between them.
- **Review before writing.** Every moved item is listed before anything reaches the phone.

## Install

Download the ZIP from the [latest release](https://github.com/astings/homefolio/releases/latest), unzip it and move Homefolio to Applications.

Requires a Mac with Apple silicon and macOS 26 or later. Homefolio is signed and notarized, and can update itself from **Homefolio ▸ Check for Updates…**.

## Use it

1. Connect your iPhone by USB, unlock it and trust the Mac.
2. Choose **Read iPhone** (⌘R).
3. Rearrange. Nothing touches the phone while you edit.
4. Choose **Apply to iPhone**, check the list and press ⌘Return.

![The Apply sheet listing two dock changes](docs/images/changes.png)

**Organize** (⌘O) proposes a new order for a page or the whole phone, and shows every move before you accept it.

![The Organize sheet sorting apps by icon color](docs/images/organize.png)

The [guide](docs/GUIDE.md) covers every command, shortcut and edge case.

## Safety

Homefolio writes only when you press Apply, and only once.

- Before writing, it reads the phone again and stops if the layout, iOS version or app list changed since you started.
- It saves a backup on the Mac first, then reads the result back and tells you if it differs from your draft.
- **File ▸ Backups…** restores any earlier layout through the same checks.

iOS has the last word. It may close gaps, drop empty pages or reset widget settings, and a backup cannot bring those back. Tested on an iPhone 16 Pro with iOS 27. Other models and versions should work but are unverified. See [support](docs/SUPPORT.md) for details.

## Privacy

No account and no analytics. Layouts, backups and profiles stay in `~/Library/Application Support/Homefolio/`. Two things leave the Mac, both only on request:

- **Get App Store categories** sends the identifiers of uncategorized apps to Apple's public lookup.
- **Check for Updates** asks GitHub for the latest release.

## Build from source

With stable Rust and Xcode:

```sh
./mac/package.sh
open target/Homefolio.app
```

This builds a development version that opens on an invented phone, so you can try everything without a device. It also includes an offline Apply and Restore rehearsal and an [MCP server](docs/MCP.md) for proposing moves from an AI client.

Run the checks with:

```sh
cargo fmt --all --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked
```

## Documentation

| | |
| --- | --- |
| [Guide](docs/GUIDE.md) | Every command, shortcut and limit |
| [Support and privacy](docs/SUPPORT.md) | What was tested, what is stored and what is sent |
| [Product brief](docs/PRODUCT.md) | The intended experience and device safeguards |
| [Research notes](docs/RESEARCH.md) | How the iPhone layout protocol behaves |
| [Releases](docs/RELEASE.md) and [updates](docs/UPDATES.md) | Signing, notarization and the update feed |
| [Agent instructions](AGENTS.md) and [log](docs/LOG.md) | For contributors picking up work |

## License

[MIT](LICENSE)
