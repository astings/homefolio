# Rehearse a private Mac update

**S10 is open.** Build 6.2 remains the [S09 clean installation candidate](RELEASE.md#check-the-downloaded-candidate). It has no updater. Use two new, separately notarized builds for this rehearsal. Keep GitHub releases in draft until the owner publishes one for [the 1.0 channel](#the-10-channel).

## What users control

**Homefolio → Check for Updates…** contacts the configured HTTPS host on demand. **Update Settings…** enables or disables daily checks. Checks start off and installation always needs a choice. The host sees a network request with update client information. Homefolio does not send layouts, phone identifiers or profiles. Development builds and the default release path omit Sparkle. The MCP entry point never starts the updater.

Before restarting, Homefolio asks every window whether it [holds work](../mac/src/main.rs). One such window postpones the restart for all of them and shows **Update postponed**. Undo history alone does not count.

| A window holds work while | To let the restart go |
| --- | --- |
| An item is dragged or picked up | Drop it or press **Esc** |
| A folder name is being typed | Press **Return** or **Esc** |
| The draft differs from the layout it was loaded from, including a folder that was only renamed | Undo the edits, or press **⌘I** and choose **Discard Changes**. To keep them, save a profile with **⌘P** first |
| A sheet is open, such as Profiles, Organize, Backups, a phone job or its result | Finish and close it |
| The draft is shared over MCP, in a development build | Choose **Revoke access** |
| The iPhone is being read or compared, or the App Store is being asked for categories | Wait for it to end |

Then choose **Check for Updates…** again. Quitting keeps a phone's draft, which the first read of that phone after the launch brings back as one edit. It discards undo history and, in a development build, the offline sample's edits. Release builds, including update-enabled ones, apply and restore like the development build. A release build's window with no layout holds no work, unless it is reading a phone.

## The 1.0 channel

The owner chose this channel on 2027-01-02. The `macos-signing` environment holds its values, so a run with updates ticked now builds for it and no longer for a private staging host.

| Environment value | Value |
| --- | --- |
| Variable `UPDATE_FEED_URL` | `https://github.com/astings/homefolio/releases/latest/download/appcast.xml` |
| Variable `UPDATE_PUBLIC_KEY` | `TyxjuGYxqSqDQ0OXPHgW3QyyPMJYkhDhzQ2pHelYu7g=` |
| Secret `UPDATE_PRIVATE_KEY` | The key of account `homefolio` in the owner's login Keychain, made with `generate_keys --account homefolio`. |

The feed and the ZIP are files of the newest published release. **Publishing a draft as the latest release is the promotion.** A draft or a pre-release is never offered. Before publishing, download the draft's four files into the `dist/` of a fresh checkout, export the two public values and run `./mac/feed.sh --verify`. [`publish.sh`](../mac/publish.sh) serves a private directory and is not used for this channel.

The address only answers once a release is published, so an upgrade cannot be tried in private. Publish the first build without announcing it, install it on the clean Mac, publish a second build with a higher number and check that the first one offers and installs it.

To withdraw a build, publish a corrected higher build. Deleting the release or marking it as a pre-release stops the offer and makes the previous release the latest again. The feed names its ZIP under `releases/latest/download/`, so a feed held in a cache stops downloading once a newer release is the latest.

The address and the public key ship in every app built for this channel. A lost key or a changed address needs a fresh installation. Keep a copy of the key outside Git. `target/sparkle/bin/generate_keys --account homefolio -x FILE` exports it.

## Check locally without release credentials

Start in a fresh checkout on Apple silicon with Xcode, Rust and `jq`. The [download](../mac/sparkle.sh) checks a pinned SHA-256. The tests use temporary signing keys and simulated publication. The last three commands build the linked app, package it with an unusable example address and test its MCP entry point.

```sh
./mac/sparkle.sh
cargo test --workspace --locked --all-features
./mac/check-feed.sh
./tests/publish.sh
MACOSX_DEPLOYMENT_TARGET=26.0 cargo build --release --locked -p homefolio-mac --features updates
UPDATE_FEED_URL=https://example.invalid/appcast.xml UPDATE_PUBLIC_KEY="$(openssl rand -base64 32)" ./mac/package.sh --candidate 1.1
./mac/check-mcp.sh target/candidate/Homefolio.app
```

## One-time staging setup

1. Complete [Apple and GitHub setup](RELEASE.md#one-time-setup). Use the same main-only `macos-signing` environment on `astings/homefolio`. Keep private repository signing disabled.
2. Choose a dedicated private HTTPS directory on a test network. Use a valid TLS certificate, one writer and a server that can read owner-only files. The publisher needs a local or mounted directory with hard links and atomic rename. Serve the XML and ZIP bytes unchanged, deny directory listing and hidden paths, and revalidate the feed on every request. Keep notes and credentials outside the web root.
3. After owner approval, run `./mac/sparkle.sh` and `target/sparkle/bin/generate_keys --account homefolio-staging` on a trusted Mac. Back up the [Sparkle signing key](https://sparkle-project.org/documentation/) securely outside Git. Use a separate key for a future public channel. Losing the key requires a new trusted installation because [feed validation never expires](https://sparkle-project.org/documentation/customization/).
4. Configure the following environment values. Only the two public variables belong on the publishing Mac. Use a secure export outside the checkout and standard input for the GitHub secret. Never put private key material in an argument, workflow input or log.

| Environment value | Purpose |
| --- | --- |
| Variable `UPDATE_FEED_URL` | Full URL ending in `/appcast.xml` with no credentials, query or fragment. The URL ships in the app. |
| Variable `UPDATE_PUBLIC_KEY` | Base64 public key from `target/sparkle/bin/generate_keys --account homefolio-staging -p`. |
| Secret `UPDATE_PRIVATE_KEY` | Base64 contents of the matching `generate_keys --account homefolio-staging -x` export. Only the feed signing step receives the key. |

## Produce and promote a candidate

1. Review the main commit. As the owner, dispatch [Mac draft release](../.github/workflows/rehearsal.yml) with **Include Sparkle and a signed private staging feed** checked. The build job runs synthetic tests and checks the linked app before transfer. The signing job checks configuration, signs nested helpers and the app, notarizes, staples and [verifies the extracted ZIP](../mac/stage.sh). Only then does it [sign the ZIP and appcast](../mac/feed.sh). Keep failed drafts private and follow [notary recovery](RELEASE.md#run-a-rehearsal) for uncertain submissions.
2. Check the completed draft's commit and build against the run. Keep an untouched private copy of its ZIP, `appcast.xml`, `SHA256SUMS` and `NOTES.md`. Place one set in a fresh checkout's `dist/`. Preserve previous builds separately. Export the two trusted public variables from setup, independent of the download. Set `PRIVATE_FEED_DIR` to the absolute directory served at the feed URL.

   ```sh
   ./mac/feed.sh --verify
   ./mac/publish.sh "${PRIVATE_FEED_DIR:?}"
   ```

3. The [publisher](../mac/publish.sh) checks a private copy, including both signatures, exact metadata, bundle settings, code signature, stapling and Gatekeeper. It writes the versioned ZIP first and replaces the feed last. It refuses to overwrite a different archive at the same name. The CI trigger stops at the unpublished draft. This command is the separate decision to expose it to testers.
4. From the test network, download both files over HTTPS to a fresh directory. Compare them to the preserved copies using `cmp` and check against the original `SHA256SUMS`. Do not edit the XML or repackage the ZIP.

## Clean Mac acceptance

1. Promote A. On a clean Apple silicon Mac or VM running macOS 26, use the [download checklist](RELEASE.md#check-the-downloaded-candidate). Verify the menus, manual check and saved automatic-check setting across launches. A release build has no sample, so profiles need a phone: with authorization to read one, save two [profiles](../README.md#try-work-and-weekend-offline). Record private hashes of those profiles. Use a copy of the [invented recovery fixture](../tests/fixtures/recovery.plist) as a file preservation check only. Real recovery data still requires S05.
2. Repeat the workflow and promotion for B with a higher bundle build number, the same key, URL, identity and team. On a disposable copy of the server, point the same test hostname at a truncated or byte-modified B ZIP with the original signed feed. Test each failure separately. Confirm A remains launchable, profiles still open and the file hashes match. Restore the original server bytes. Verify a failed notarization never reaches feed signing or publication.
3. Check from A. During the download, leave an edit to the layout read from the authorized phone and request installation. Confirm **Update postponed** appears and A keeps running with the edit. Resolve the edit, choose **Check for Updates…** again, then install B. Verify the running build, profiles, preserved file hashes, the [`--mcp` entry point](../mac/check-mcp.sh), menus, signing and Gatekeeper again. Repeat device checks only with authorization. Record sanitized results and versions in the [log](LOG.md).

## Withdraw a bad build

- Stop promotion. Re-run the publisher with the preserved, verified A set. Check the live XML and confirm another A installation sees no B offer. A cached feed may still point to B. For an unsafe build, also block its ZIP at the server and invalidate caches. Retain the bytes privately for diagnosis.
- If promotion was interrupted, compare the live feed to A and B before acting. A ZIP without a matching feed can remain unused. Restore A or finish an approved promotion using identical verified files. Never overwrite a versioned ZIP.
- A Mac already running B needs a corrected higher build C. Preserve user data and investigate compatibility before any manual recovery. Never force a downgrade or disable signature, quarantine or Gatekeeper checks.

**Public launch remains unapproved.** Complete the [roadmap checks](superpowers/plans/2026-12-25-homefolio.md), including VoiceOver, device safety and clean installation. Review dependency notices, supported OS and device combinations, what Apply and Restore cannot preserve and the production host and key with the owner. Obtain explicit release authorization before any public promotion.
