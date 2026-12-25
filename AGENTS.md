# Working on Homefolio

Homefolio is a macOS editor for iPhone Home Screens. Keep the work small enough that the next agent can reproduce the result.

## Start a session

1. Read the [current handoff](docs/LOG.md), [product brief](docs/PRODUCT.md) and the relevant [roadmap session](docs/superpowers/plans/2026-12-25-homefolio.md). Check [research notes](docs/RESEARCH.md) before relying on device or framework behavior.
2. Check `git status --short --branch` and recent commits. Preserve unrelated work. If the user asks for planning, stay in planning. For execution, take one session unless the user requests more.
3. Use the log to check dependencies and ownership. Record the session ID, agent and scope under **Now** before working. When resuming a partial session, start from its last failing or unrun check. If another agent owns it, coordinate through the log before editing the same files.

## Keep these boundaries

- Use Rust for layout rules. The editor, profiles, sorting and MCP should share validation and change previews. Test GPUI first. Record the specific reason before switching to Tauri.
- Start with synthetic layouts and fake devices. A connected phone is never permission to write. Real writes and restores need an explicitly authorized test device and a reviewed change. Never experiment on a daily phone by default.
- For Apply and Restore, follow the [device safeguards](docs/PRODUCT.md#applying-a-draft). Stop when preservation is uncertain. A timeout is an unknown result. Do not retry blindly.
- Keep personal captures outside the repo. Never commit device IDs, pairing records, real layouts, icon caches, signing keys, credentials or screenshots of personal data. Use invented fixtures. Sanitize logs and CI artifacts.
- Treat linked repositories as research. Check licenses and record attribution before reusing code or assets. Keep new dependencies justified by the current session.

## Close a session

1. Run the session's completion checks. For Rust changes, run `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings` and `cargo test --workspace` so both the probe and Mac sample are covered. For docs, check relative links and `git diff --check` (also `git diff --cached --check` for staged changes).
2. Update the relevant document if a decision or capability changed. Separate observations on hardware from simulations and reports by other projects. Mark the roadmap checkbox only when its completion check passes.
3. Append a dated entry to [the log](docs/LOG.md) even if blocked. Refresh **Now**, release ownership and leave a concrete next action. Address messages to a session ID. Answer them in a later entry so the original context survives.
