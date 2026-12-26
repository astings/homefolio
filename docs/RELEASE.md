# Private Mac rehearsal

The S09 candidate is **Homefolio.app** for Apple silicon, targeting macOS 26.0 and later. Its bundle ID is `com.homefolio.app`. The app and its `--mcp` server share one executable and signature. USB remains read-only. The target still needs a clean Mac installation test.

[Public CI](../.github/workflows/ci.yml) tests the development app. Keep the [rehearsal workflow](../.github/workflows/rehearsal.yml) disabled on the public repository. GitHub lets [repository readers download artifacts](https://docs.github.com/en/actions/how-tos/manage-workflow-runs/download-workflow-artifacts). Only a separate private copy may hold signing secrets and candidates. Neither workflow publishes a release or update feed.

## One-time setup

### Apple account

1. In [Apple Developer](https://developer.apple.com/account/), confirm active Program membership, your team and role, current agreements and the bundle ID. Ask the Account Holder to resolve missing access. Check that the ID belongs to this project before signing.
2. In Keychain Access, choose **My Certificates**. Find **Developer ID Application** for that team, check the expiry date and expand it to see its private key. If several identities appear, choose one valid pair. An existing pair can sign this app. If none is available, the Account Holder can [create a certificate](https://developer.apple.com/help/account/certificates/create-developer-id-certificates/).
3. Export that single identity as a password-protected `.p12` outside the checkout. Use a unique export password. For notarization, use the same team's Apple Account with two-factor authentication and [generate an app-specific password](https://support.apple.com/en-us/102654) dedicated to Homefolio. Keep all values out of chat, Git, screenshots and logs.

### Private GitHub copy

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

## Run a rehearsal

1. Review the exact commit and the version in [mac/Cargo.toml](../mac/Cargo.toml). In the private copy choose **Actions → Private Mac rehearsal → Run workflow → main**. The build number is the workflow run number followed by the attempt, separated by a period. Keep the same workflow and compare build numbers before promoting any future update.
2. Check formatting, Clippy, tests and the locked release build. A successful build transfers only the executable in a one-day `unsigned-*` artifact. Never distribute it. Review the commit before approving signing. The fresh signing runner assembles the app without running Cargo.
3. [Signing](../mac/sign.sh) uses a temporary keychain, checks the team, hardened runtime and secure timestamp, then submits a ZIP to Apple. Only an accepted result and clean log proceed. Apple requires [stapling the app and rebuilding the ZIP](https://developer.apple.com/documentation/security/customizing-the-notarization-workflow/).
4. [Staging](../mac/stage.sh) extracts that final ZIP and checks the signature, ticket, distribution policy, Gatekeeper and [MCP handshake](../mac/check-mcp.sh). Download the seven-day **Homefolio-** artifact. It contains the inner ZIP, `SHA256SUMS` and `NOTES.md` with the version, commit and recent changes. Preserve the exact ZIP and checksum privately for S10 only after acceptance.

**On failure** — A failed step stops candidate upload. A missing credential stops before creating a keychain. Check the private run and [Apple's troubleshooting guide](https://developer.apple.com/documentation/security/resolving-common-notarization-issues). A timeout can leave a submission in progress. Inspect `xcrun notarytool history` and `log` with your own local Keychain profile before resubmitting. Correct the cause and dispatch a new run from reviewed main. Keep the last accepted ZIP untouched.

## Check the downloaded candidate

Use a clean Apple silicon Mac or fresh VM at the deployment floor. Download the private artifact in Safari. Extract the outer artifact, keep the inner ZIP intact, and run `shasum -a 256 -c SHA256SUMS` in its directory. Match the commit and build in the notes to the approved run.

1. Unzip the app in Finder. Check that `xattr -p com.apple.quarantine Homefolio.app` finds the download marker. If absent, repeat the browser download in a clean environment. Move the app to Applications and launch it normally. Stop on any Gatekeeper rejection. Never remove quarantine or override policy. Check the version and developer.
2. On the offline layout choose **MCP server → Test server**. Use a separate client with command `/Applications/Homefolio.app/Contents/MacOS/Homefolio` and argument `--mcp`. Confirm that reads fail before sharing. Complete the [six-move Work example](MCP.md#try-the-work-example), including saving and undoing. Confirm revocation.
3. With permission to read one trusted phone, follow the [USB walkthrough](../README.md#try-the-mac-prototype). Check the displayed phone, icon loading and a draft-only dock edit across a recheck. Open a separate offline sample, share it and close it. Confirm the client loses access and the original window retains its edit. Undo. No Apply or Restore.
4. Record the commit, build, architecture, OS versions and pass or failure for each check in the [session log](LOG.md). Omit personal device details, layouts, certificates and account identifiers. Leave S09 open until all checks pass.
