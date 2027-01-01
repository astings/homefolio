# Mac draft release

The S09 candidate is **Homefolio.app** for Apple silicon, targeting macOS 26.0 and later. Its bundle ID is `com.homefolio.app`. The app and its `--mcp` server share one executable and signature. Build 6.2 only reads over USB. A candidate built from the current source can also apply and restore. The target still needs a clean Mac installation test.

Use [Mac draft release](https://github.com/astings/homefolio/actions/workflows/rehearsal.yml) in the public repository. One manual run builds, signs, notarizes and checks the app. It stops with a [draft](https://docs.github.com/en/rest/releases/releases#list-releases) visible to repository writers. Logs are public. The workflow never publishes a release or uploads an [Actions artifact](https://docs.github.com/en/actions/how-tos/manage-workflow-runs/download-workflow-artifacts). Ordinary [CI](../.github/workflows/ci.yml) runs without Apple credentials.

## Run a rehearsal

Leave **Include Sparkle and a signed private staging feed** unchecked for S09. For the two new S10 candidates, follow the [staging and withdrawal runbook](UPDATES.md). Build 6.2 predates the updater and stays unpublished.

1. Complete [one-time setup](#one-time-setup). Review the exact main commit, including the workflow, scripts, dependencies and version in [mac/Cargo.toml](../mac/Cargo.toml).
2. As `astings`, choose **Actions → Mac draft release → Run workflow → main**. Wait for both jobs to pass. Other accounts, branches, tags, push events and pull requests cannot start this signing path.
3. Open [Releases](https://github.com/astings/homefolio/releases). Choose the completed **Homefolio** draft matching the run. Download the ZIP, `SHA256SUMS` and `NOTES.md` for the [clean Mac check](#check-the-downloaded-candidate). Keep the draft unpublished throughout S09. Review [dependency notices](RESEARCH.md#s01-results) before wider distribution.

The [workflow](../.github/workflows/rehearsal.yml) runs formatting, Clippy, tests and a locked release build without Apple secrets. The [draft helper](../mac/draft.sh) creates an **Incomplete** draft to transfer the executable. A fresh runner verifies the draft, commit and SHA-256, removes the unsigned file, and assembles the app. The build number is the workflow run number plus four, followed by the run attempt. Earlier rehearsals reached 4.1.

Only the [signing step](../mac/sign.sh) receives Apple credentials. It uses a temporary keychain, checks the team, hardened runtime and timestamp and submits the signed app to Apple. An accepted result and clean log are required before [stapling and rebuilding the ZIP](https://developer.apple.com/documentation/security/customizing-the-notarization-workflow/). [Staging](../mac/stage.sh) verifies a fresh extraction with codesign, stapler, distribution policy, Gatekeeper and [MCP](../mac/check-mcp.sh). The helper checks each uploaded file against the GitHub digest before renaming the draft.

**If a step fails**, keep any incomplete draft unpublished. A failed transfer can leave an unsigned executable there. A missing credential stops before creating a keychain. A timeout may leave Apple processing the submission. Check `xcrun notarytool history --keychain-profile Homefolio` and inspect the matching submission with `notarytool info` and `log` before any retry. Keep identifiers and Apple logs out of public issues and workflow logs. After resolving the failure, start a new run from reviewed main. Preserve the previous good ZIP.

## One-time setup

### Apple account

1. In [Apple Developer](https://developer.apple.com/account/), confirm active Program membership, your team and role, current agreements and the bundle ID. Ask the Account Holder to resolve missing access. Check that the ID belongs to this project before signing.
2. In Keychain Access, choose **My Certificates**. Find **Developer ID Application** for that team, check the expiry date and expand it to see its private key. If several identities appear, choose one valid pair. An existing pair can sign this app. If none is available, the Account Holder can [create a certificate](https://developer.apple.com/help/account/certificates/create-developer-id-certificates/).
3. Use the same team's Apple Account with two-factor authentication for notarization. For GitHub signing, export one Developer ID Application identity and private key as an encrypted `.p12` with a unique password. Keep all values out of chat, Git, screenshots and logs.

### GitHub signing environment

1. In `astings/homefolio`, create the [environment](https://docs.github.com/en/actions/how-tos/deploy/configure-and-manage-deployments/manage-environments) **macos-signing**. Under **Deployment branches and tags**, select only the branch `main`. Leave tags excluded. Keep the owner as the sole writer. Revisit signing controls before granting more people write access. Use environment secrets only.
2. On the Mac, sign in to GitHub CLI as `astings`. Place just the encrypted export temporarily at the project root and run [`./mac/setup-signing.command`](../mac/setup-signing.command) in Terminal. It checks the destination, owners and branch rule. The prompts hide the export password, Apple Account email and [app-specific password](https://support.apple.com/en-us/102654). It reads the team from the certificate.
3. Check the destination before confirming. The helper sends these five values through [GitHub CLI](https://cli.github.com/manual/gh_secret_set) using standard input. Verify the names in **Settings → Environments → macos-signing**. Move the export back to secure storage outside the checkout. Never paste passwords into chat, workflow inputs or Git.

| Name | Purpose |
| --- | --- |
| `APPLE_CERTIFICATE` | Base64 of the single exported Developer ID Application identity, including its private key |
| `APPLE_CERTIFICATE_PASSWORD` | Unlocks the encrypted export |
| `APPLE_TEAM_ID` | Selects the signing team and scopes Apple notarization |
| `APPLE_ID` | Apple Account authorized to submit for the team |
| `APPLE_PASSWORD` | Dedicated app-specific password for notarization |

## Check the downloaded candidate

Use a clean Apple silicon Mac or fresh VM at the deployment floor. While signed in as the owner, download the ZIP, `SHA256SUMS` and `NOTES.md` from the draft in Safari. For local signing use a private download of the same three files from `dist/`. Keep the app ZIP intact and run `shasum -a 256 -c SHA256SUMS` in its directory. Match the commit and build in the notes to the approved run.

1. Unzip the app in Finder. Check that `xattr -p com.apple.quarantine Homefolio.app` finds the download marker. If absent, repeat the browser download in a clean environment. Move the app to Applications and launch it normally. Stop on any Gatekeeper rejection. Never remove quarantine or override policy. Check the version and developer.
2. Check the start screen: no layout, one **Read iPhone** button, and no **MCP Server…** or **Simulate Apply and Restore…** in the menus. Run `./mac/check-mcp.sh /Applications/Homefolio.app` from a checkout, or use a separate client with command `/Applications/Homefolio.app/Contents/MacOS/Homefolio` and argument `--mcp`. Confirm that both tools are listed and that `read_draft` answers "No shared draft. This version of Homefolio cannot share one." The [six-move Work example](MCP.md#try-the-work-example) needs the development build.
3. With permission to read one trusted phone, follow the [USB walkthrough](../README.md#try-the-mac-prototype). Check the displayed phone, icon loading and a draft-only dock edit across a recheck. Undo. Apply or Restore only with the owner's authorization for that phone.
4. Record the commit, build, architecture, OS versions and pass or failure for each check in the [session log](LOG.md). Omit personal device details, layouts, certificates and account identifiers. Leave S09 open until all checks pass.

## Optional private build with local signing

This path keeps Apple credentials in Keychain. It needs a separate private copy only if you choose this fallback. Start with a reviewed checkout matching the private repository's `main`, a `staging` Git remote pointing to that repository and GitHub CLI signed in as its personal owner. The Mac needs Xcode, `jq`, one Developer ID Application identity and the **Homefolio** profile from [local setup](#sign-and-notarize-on-this-mac).

1. In the private repository, choose **Actions → CI → Run workflow → main**. Wait for the run to succeed. The manual run checks the workspace, builds for macOS 26, checks the packaged MCP server and keeps the unsigned executable for one day. Pull requests and pushes cannot upload that artifact.
2. Check the commit against `git rev-parse HEAD`. Copy the numeric run ID from the Actions URL. In Terminal, run `./mac/finish-ci.sh RUN_ID` in the reviewed checkout. **This authorizes signing and submission to Apple.** Allow the single Keychain operation if macOS asks.
3. The [helper](../mac/finish-ci.sh) checks the repository, workflow, branch, successful run and exact commit. It verifies the archive against [GitHub's artifact digest](https://docs.github.com/en/rest/actions/artifacts), extracts the executable and runs the reviewed packaging scripts in an isolated local checkout. It checks Apple's result, staples the ticket and verifies the final ZIP, including Gatekeeper and MCP.
4. Find the ZIP, notes and checksum under `target/rehearsals/RUN_ID-ATTEMPT/source/dist/`. The project-level `dist/` retains the earlier local release. Each run attempt gets its own directory. Keep accepted ZIPs in private storage outside `target/` before using `cargo clean`.

If interrupted, inspect the run's `source/target/candidate/notary/` using the recovery steps below. Never resubmit an unknown result. If the run failed before signing or the download digest differed, investigate and start a fresh reviewed run. Keep the original run intact.

## Sign and notarize on this Mac

Use the [Apple account checks](#apple-account) above. Local signing uses one distinct Developer ID Application identity already in Keychain. Keep any exported `.p12` in secure storage outside the checkout. The export and its password are unnecessary for this path.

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

## Check packaging locally

Start with a clean build directory on an Apple silicon Mac with Xcode, Rust and `jq`. These commands use an ad hoc signature and contact no Apple signing service. The candidate path must be fresh. Keep the previous output elsewhere if you repeat this test.

```sh
MACOSX_DEPLOYMENT_TARGET=26.0 cargo build --locked --release -p homefolio-mac
./mac/package.sh --candidate 1.1
./mac/check-mcp.sh target/candidate/Homefolio.app
```

`package.sh` copies [`mac/notices.txt`](../mac/notices.txt) into the app as **Third-Party Notices.txt**. After changing a dependency, run `./mac/notices.sh` and commit the result. CI fails when the file is out of date.

In that checkout, `env -i PATH="$PATH" ./mac/sign.sh` must exit with a missing certificate error. Running `./mac/stage.sh` against this ad hoc app must fail ticket validation and leave `dist/` absent.
