# Private Mac rehearsal

The S09 candidate is **Homefolio.app** for Apple silicon, targeting macOS 26.0 and later. Its bundle ID is `com.homefolio.app`. The app and its `--mcp` server share one executable and signature. USB remains read-only. The target still needs a clean Mac installation test.

[Public CI](../.github/workflows/ci.yml) tests the development app. Keep the [hosted signing workflow](../.github/workflows/rehearsal.yml) disabled on the public repository. GitHub lets [repository readers download artifacts](https://docs.github.com/en/actions/how-tos/manage-workflow-runs/download-workflow-artifacts). Keep signing credentials and candidates on the Mac or in a protected private copy. Neither workflow publishes a release or update feed.

## Build in private CI and notarize on the Mac

This path keeps Apple credentials in Keychain. It works while the hosted signing workflow is disabled. Start with a reviewed checkout matching the private repository's `main`, a `staging` Git remote pointing to that repository and GitHub CLI signed in as its personal owner. The Mac needs Xcode, `jq`, one Developer ID Application identity and the **Homefolio** profile from [local setup](#sign-and-notarize-on-this-mac).

1. In the private repository, choose **Actions → CI → Run workflow → main**. Wait for the run to succeed. The manual run checks the workspace, builds for macOS 26, checks the packaged MCP server and keeps the unsigned executable for one day. Pull requests and pushes cannot upload that artifact.
2. Check the commit against `git rev-parse HEAD`. Copy the numeric run ID from the Actions URL. In Terminal, run `./mac/finish-ci.sh RUN_ID` in the reviewed checkout. **This authorizes signing and submission to Apple.** Allow the single Keychain operation if macOS asks.
3. The [helper](../mac/finish-ci.sh) checks the repository, workflow, branch, successful run and exact commit. It verifies the archive against [GitHub's artifact digest](https://docs.github.com/en/rest/actions/artifacts), extracts the executable and runs the reviewed packaging scripts in an isolated local checkout. It checks Apple's result, staples the ticket and verifies the final ZIP, including Gatekeeper and MCP.
4. Find the ZIP, notes and checksum under `target/rehearsals/RUN_ID-ATTEMPT/source/dist/`. The project-level `dist/` retains the earlier local release. Each run attempt gets its own directory. Keep accepted ZIPs in private storage outside `target/` before using `cargo clean`.

If interrupted, inspect the run's `source/target/candidate/notary/` using the recovery steps below. Never resubmit an unknown result. If the run failed before signing or the download digest differed, investigate and start a fresh reviewed run. Keep the original run intact.

## Sign and notarize on this Mac

Use the [Apple account checks](#apple-account) below. Local signing uses one distinct Developer ID Application identity already in Keychain. Keep any exported `.p12` in secure storage outside the checkout. The export and its password are unnecessary for this path.

From a reviewed checkout on Apple silicon with Xcode, Rust and `jq`, start with empty output paths. Preserve any previous `dist/` or `target/candidate/` before preparing a new build. If the bundle is already signed, run just the last command.

```sh
MACOSX_DEPLOYMENT_TARGET=26.0 cargo build --locked --release -p homefolio-mac
./mac/package.sh --candidate 1.1
./mac/check-mcp.sh target/candidate/Homefolio.app
./mac/sign.sh --local
./mac/notarize.command
```

1. If macOS asks to let **codesign** use the key, check the identity and allow the single operation. Only the system prompt needs your Mac login password.
2. In [the notarization command](../mac/notarize.command), enter your Apple Account email. Paste a dedicated [app-specific password](https://support.apple.com/en-us/102654) into Apple's secure prompt. The command derives the team from the signature. Apple validates the credentials and saves them in the **Homefolio** Keychain profile. On later runs, press Return at the email prompt to reuse that profile.
3. Enter **y** to submit the signed app to Apple. Any other answer stops before upload. Once Apple accepts the submission, the command checks the log, staples the ticket and runs [local verification](../mac/stage.sh). The verified ZIP, checksum and notes land in `dist/`. Nothing goes to GitHub.
4. If processing is interrupted, keep `target/candidate/notary/`. Read the ID from `submission.json` and check `xcrun notarytool info SUBMISSION_ID --keychain-profile Homefolio`. If no ID was saved, check `xcrun notarytool history --keychain-profile Homefolio`. Review the result before attempting another submission. Keep Apple logs private.

## One-time setup

### Apple account

1. In [Apple Developer](https://developer.apple.com/account/), confirm active Program membership, your team and role, current agreements and the bundle ID. Ask the Account Holder to resolve missing access. Check that the ID belongs to this project before signing.
2. In Keychain Access, choose **My Certificates**. Find **Developer ID Application** for that team, check the expiry date and expand it to see its private key. If several identities appear, choose one valid pair. An existing pair can sign this app. If none is available, the Account Holder can [create a certificate](https://developer.apple.com/help/account/certificates/create-developer-id-certificates/).
3. Use the same team's Apple Account with two-factor authentication for notarization. Only for private CI, export that single identity as an encrypted `.p12` outside the checkout with a unique password. Keep all values out of chat, Git, screenshots and logs.

### Fully hosted signing setup

1. Use a standalone private repository with limited read and write access. Copy only reviewed `main` commits. Keep it private for the lifetime of the secrets, runs and artifacts. Check the [GitHub plan and environment features](https://docs.github.com/en/actions/how-tos/deploy/configure-and-manage-deployments/manage-environments) first. Private repositories need Pro, Team or Enterprise for environments. Required environment reviewers in private repositories need Enterprise.
2. Protect `main` with reviewed pull requests, required CI, and no force pushes or bypass. Review workflow, script and dependency changes carefully. Under **Settings → Environments**, create **macos-rehearsal**. Allow only the **main** branch. Require independent approval and prevent self-review wherever supported. If the branch and environment restrictions cannot be enforced, leave signing disabled.
3. Add these five **environment secrets** there. Never put them in the public repository or in general repository secrets. See [GitHub's Mac signing guidance](https://docs.github.com/en/actions/how-tos/deploy/deploy-to-third-party-platforms/sign-xcode-applications).

| Name | Purpose |
| --- | --- |
| `APPLE_CERTIFICATE` | Base64 of the single exported Developer ID Application identity, including its private key |
| `APPLE_CERTIFICATE_PASSWORD` | Unlocks the encrypted export |
| `APPLE_TEAM_ID` | Selects the signing team and scopes Apple notarization |
| `APPLE_ID` | Apple Account authorized to submit for the team |
| `APPLE_PASSWORD` | Dedicated app-specific password for notarization |

4. To enter the certificate without printing it, run `base64 -i "/path/to/export.p12" | pbcopy` on your Mac. Paste only into the protected environment's certificate field, then clear the clipboard with `pbcopy < /dev/null`. Confirm the [dependency notices](RESEARCH.md#s01-results) before distributing builds beyond this private test. No updater keys are needed in S09.

## Check packaging locally

Start with a clean build directory on an Apple silicon Mac with Xcode, Rust and `jq`. These commands use an ad hoc signature and contact no Apple signing service. The candidate path must be fresh. Keep the previous output elsewhere if you repeat this test.

```sh
MACOSX_DEPLOYMENT_TARGET=26.0 cargo build --locked --release -p homefolio-mac
./mac/package.sh --candidate 1.1
./mac/check-mcp.sh target/candidate/Homefolio.app
```

In that checkout, `env -i PATH="$PATH" ./mac/sign.sh` must exit with a missing certificate error. Running `./mac/stage.sh` against this ad hoc app must fail ticket validation and leave `dist/` absent.

## Run a fully hosted rehearsal

1. Review the exact commit and the version in [mac/Cargo.toml](../mac/Cargo.toml). In the protected private copy choose **Actions → Private Mac rehearsal → Run workflow → main**. Both workflows reserve `1.1` for the locally notarized ZIP. The first number is the workflow run number plus one. The second is the run attempt. The two workflows have independent counters. Check that the build number advances before promoting any future update.
2. Check formatting, Clippy, tests and the locked release build. A successful build transfers only the executable in a one-day `unsigned-*` artifact. Never distribute it. Review the commit before approving signing. The fresh signing runner assembles the app without running Cargo.
3. [Signing](../mac/sign.sh) uses a temporary keychain, checks the team, hardened runtime and secure timestamp, then submits a ZIP to Apple. Only an accepted result and clean log proceed. Apple requires [stapling the app and rebuilding the ZIP](https://developer.apple.com/documentation/security/customizing-the-notarization-workflow/).
4. [Staging](../mac/stage.sh) extracts that final ZIP and checks the signature, ticket, distribution policy, Gatekeeper and [MCP handshake](../mac/check-mcp.sh). Download the seven-day **Homefolio-** artifact. It contains the inner ZIP, `SHA256SUMS` and `NOTES.md` with the version, commit and recent changes. Preserve the exact ZIP and checksum privately for S10 only after acceptance.

**On failure** — A failed step stops candidate upload. A missing credential stops before creating a keychain. Check the private run and [Apple's troubleshooting guide](https://developer.apple.com/documentation/security/resolving-common-notarization-issues). A timeout can leave a submission in progress. Inspect `xcrun notarytool history` and `log` with your own local Keychain profile before resubmitting. Correct the cause and dispatch a new run from reviewed main. Keep the last accepted ZIP untouched.

## Check the downloaded candidate

Use a clean Apple silicon Mac or fresh VM at the deployment floor. For Mac signing, use a private download of the original ZIP and both companion files from the selected build's `dist/`. For fully hosted signing, extract the outer artifact first. Download in Safari, keep the app ZIP intact, and run `shasum -a 256 -c SHA256SUMS` in its directory. Match the commit and build in the notes to the approved run.

1. Unzip the app in Finder. Check that `xattr -p com.apple.quarantine Homefolio.app` finds the download marker. If absent, repeat the browser download in a clean environment. Move the app to Applications and launch it normally. Stop on any Gatekeeper rejection. Never remove quarantine or override policy. Check the version and developer.
2. On the offline layout choose **MCP server → Test server**. Use a separate client with command `/Applications/Homefolio.app/Contents/MacOS/Homefolio` and argument `--mcp`. Confirm that reads fail before sharing. Complete the [six-move Work example](MCP.md#try-the-work-example), including saving and undoing. Confirm revocation.
3. With permission to read one trusted phone, follow the [USB walkthrough](../README.md#try-the-mac-prototype). Check the displayed phone, icon loading and a draft-only dock edit across a recheck. Open a separate offline sample, share it and close it. Confirm the client loses access and the original window retains its edit. Undo. No Apply or Restore.
4. Record the commit, build, architecture, OS versions and pass or failure for each check in the [session log](LOG.md). Omit personal device details, layouts, certificates and account identifiers. Leave S09 open until all checks pass.
