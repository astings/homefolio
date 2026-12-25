# Homefolio

Plan your iPhone Home Screen on a Mac. Plug in over USB, arrange familiar icons across pages, then review the changes before sending them back. Save a Work layout and a Weekend layout so you can switch without arranging everything twice.

**Status — read-only research probe.** We verified USB reads on one iPhone running iOS 27.2.1. The desktop editor, applying changes and restoring layouts are still planned. See the [compatibility report](docs/RESEARCH.md#s01-results).

The target is a Rust macOS app with a GPUI interface if the interaction and packaging trials pass. Tauri is the fallback. Manual edits, category sorting, saved layouts and requests from an MCP client should all produce the same kind of editable draft. CI will handle signed, notarized releases and automatic updates.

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

The next milestone is an offline GPUI interaction trial using the synthetic fixture.
