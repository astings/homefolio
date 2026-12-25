# Homefolio

Plan your iPhone Home Screen on a Mac. Plug in over USB, arrange familiar icons across pages, then review the changes before sending them back. Save a Work layout and a Weekend layout so you can switch without arranging everything twice.

**Status — offline Mac prototype and a separate read-only USB probe.** The app uses sample data. Reading a real iPhone is available from the terminal. Neither tool can change the phone.

We're using Rust and GPUI for the [Mac trial](docs/RESEARCH.md#s02-results). VoiceOver confirmation remains open. Manual edits, category sorting, saved layouts and MCP requests will eventually share a draft. CI will handle signed, notarized releases and automatic updates.

## Try the Mac prototype

On macOS with stable Rust and Xcode, run the following from the repository root. This builds an ad hoc signed development app for local testing.

```sh
./mac/package.sh
open target/Homefolio.app
```

You can also run `cargo run --locked -p homefolio-mac` during development. The sample uses the [two-page fixture](tests/fixtures/phone.plist) with extra illustrated icons. Artwork appears gradually so you can test moves while it loads.

| Action | How |
| --- | --- |
| Move or swap | Drag an icon onto a dot or another icon. You can also click the source, then the destination. |
| Move by keyboard | Tab or Shift-Tab to an icon. Press **1**, **2** or **D** for the first free slot on a page or in the dock. |
| Cancel | Press **Esc** during a drag or selection. |
| Start over | Click **Reset sample**. Maps on page 1 gets focus. Press **2** to send it to page 2, row 5, column 3. |

The folder moves as a unit. Widgets and the unknown item stay fixed. All changes disappear on reset or exit.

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

## Project documents

| If you want to… | Read |
| --- | --- |
| Walk through the intended experience | [Product brief](docs/PRODUCT.md) |
| Understand what the reference projects found and what we still need to test | [Research notes](docs/RESEARCH.md) |
| See the ten sessions, dependencies and completion checks | [Roadmap](docs/superpowers/plans/2026-12-25-homefolio.md) |
| Pick up work from another agent | [Agent instructions](AGENTS.md) and [live handoff log](docs/LOG.md) |

For local checks run `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings` and `cargo test --workspace`.
