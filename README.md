# Homefolio

Plan your iPhone Home Screen on a Mac. Plug in over USB, arrange familiar icons across pages, then review the changes before sending them back. Save a Work layout and a Weekend layout so you can switch without arranging everything twice.

**Status — planning only.** There is no app to install, build or run yet. No iPhone or iOS version has been verified with Homefolio.

The target is a Rust macOS app with a GPUI interface if the interaction and packaging trials pass. Tauri is the fallback. Manual edits, category sorting, saved layouts and requests from an MCP client should all produce the same kind of editable draft. CI will handle signed, notarized releases and automatic updates.

## Start here

| If you want to… | Read |
| --- | --- |
| Walk through the intended experience | [Product brief](docs/PRODUCT.md) |
| Understand what the reference projects found and what we still need to test | [Research notes](docs/RESEARCH.md) |
| See the ten sessions, dependencies and completion checks | [Roadmap](docs/superpowers/plans/2026-12-25-homefolio.md) |
| Pick up work from another agent | [Agent instructions](AGENTS.md) and [live handoff log](docs/LOG.md) |

The first milestone is a read-only comparison with a real iPhone. The important question is which parts of the visible screen the Mac can actually recover. A layout backup can only restore what the phone exposes.
