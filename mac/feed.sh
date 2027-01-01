#!/bin/bash
set +x
set -euo pipefail
export -n UPDATE_PRIVATE_KEY

fail() {
    echo "$1" >&2
    exit 1
}

: "${UPDATE_PUBLIC_KEY:?Missing update public key}" "${UPDATE_FEED_URL:?Missing update feed URL}"
[[ $UPDATE_PUBLIC_KEY =~ ^[A-Za-z0-9+/]{43}=$ ]] &&
    [[ $(printf %s "$UPDATE_PUBLIC_KEY" | base64 -D | base64) == "$UPDATE_PUBLIC_KEY" ]] ||
    fail "Expected a base64-encoded 32-byte Sparkle public key"
[[ $UPDATE_FEED_URL =~ ^https://([A-Za-z0-9.-]+)(:([1-9][0-9]{0,4}))?(/[A-Za-z0-9._~-]+)*/appcast\.xml$ ]] ||
    fail "Expected an HTTPS URL ending in /appcast.xml"
host=${BASH_REMATCH[1]}
port=${BASH_REMATCH[3]:-443}
label='[A-Za-z0-9]([A-Za-z0-9-]{0,61}[A-Za-z0-9])?'
[[ ${#host} -le 253 && $host =~ ^$label(\.$label)*$ && $port -le 65535 &&
    $UPDATE_FEED_URL != */../* && $UPDATE_FEED_URL != */./* ]] || fail "Invalid update feed URL"

root=$(cd "$(dirname "$0")/.." && pwd)
if [[ $# == 1 && $1 == --check-config ]]; then
    exit 0
elif [[ $# == 0 ]]; then
    : "${UPDATE_PRIVATE_KEY:?Missing update private key}"
    cd "$root/dist"
elif [[ $1 == --verify && $# -le 2 ]]; then
    cd "${2:-$root/dist}"
else
    fail "Usage: $0 [--check-config | --verify [DIRECTORY]]"
fi

archives=(Homefolio-*-arm64.zip)
archive=${archives[0]}
[[ ${#archives[@]} == 1 && $archive =~ ^Homefolio-([0-9]+\.[0-9]+\.[0-9]+)-([1-9][0-9]{0,3}\.[1-9][0-9]?)-arm64\.zip$ ]] ||
    fail "Expected one Homefolio release archive"
version=${BASH_REMATCH[1]}
build=${BASH_REMATCH[2]}
[[ -f $archive && ! -L $archive && -f SHA256SUMS && ! -L SHA256SUMS ]] || fail "Missing release files"
length=$(stat -f %z "$archive")
feed=appcast.xml

# The signing tool can echo a malformed secret on failure. Capture or discard both streams.
sign() {
    printf '%s\n' "$UPDATE_PRIVATE_KEY" |
        "$root/target/sparkle/bin/sign_update" -p --disable-signing-warning --ed-key-file - "$1" 2>/dev/null
}

if [[ $# == 0 ]]; then
    [[ ! -e $feed && ! -L $feed && ! -e - ]] || fail "Expected a fresh staging directory"
    shasum -a 256 "$archive" | cmp - SHA256SUMS || fail "Staged ZIP checksum mismatch"
    plist=Homefolio.app/Contents/Info.plist
    unzip -p "$archive" "$plist" | cmp - "$root/target/candidate/unpacked/$plist" ||
        fail "Staged ZIP differs from verified bundle"
    work=$(mktemp -d .feed.XXXXXXXX)
    trap 'rm -rf "$work"' EXIT
    feed="$work/appcast.xml"
    signature=$(sign "$archive") || fail "Sparkle could not sign the archive"
else
    [[ -f $feed && ! -L $feed ]] || fail "Missing release feed"
    shasum -a 256 "$archive" "$feed" | cmp - SHA256SUMS || fail "Update checksum mismatch"
    signature=$(sed -nE 's/.*sparkle:edSignature="([A-Za-z0-9+\/]{86}==)".*/\1/p' "$feed")
fi
[[ $signature =~ ^[A-Za-z0-9+/]{86}==$ ]] || fail "Missing ZIP signature"

# Recreate the exact single-item payload for verification, including the final newline.
payload=$(cat <<XML
<?xml version="1.0" encoding="utf-8"?>
<rss version="2.0" xmlns:sparkle="http://www.andymatuschak.org/xml-namespaces/sparkle">
  <channel>
    <title>Homefolio</title>
    <sparkle:bundleIdentifier>com.homefolio.app</sparkle:bundleIdentifier>
    <item>
      <title>Homefolio $version ($build)</title>
      <sparkle:version>$build</sparkle:version>
      <sparkle:shortVersionString>$version</sparkle:shortVersionString>
      <sparkle:minimumSystemVersion>26.0</sparkle:minimumSystemVersion>
      <sparkle:hardwareRequirements>arm64</sparkle:hardwareRequirements>
      <enclosure url="${UPDATE_FEED_URL%/*}/$archive" type="application/octet-stream" length="$length" sparkle:edSignature="$signature"/>
    </item>
  </channel>
</rss>
XML
)
if [[ $# == 0 ]]; then
    printf '%s\n' "$payload" > "$feed"
    sign "$feed" >/dev/null || fail "Sparkle could not sign the feed"
fi

# Sparkle's sign_update --verify needs the private key. Staging has only the public key.
swift - "$archive" "$signature" "$feed" "$payload" <<'SWIFT' || fail "Invalid update signature or feed metadata"
import CryptoKit
import Foundation

let args = CommandLine.arguments
let zip = try Data(contentsOf: URL(fileURLWithPath: args[1]))
let feed = try Data(contentsOf: URL(fileURLWithPath: args[3]))
let payload = Data((args[4] + "\n").utf8)
guard let raw = Data(base64Encoded: ProcessInfo.processInfo.environment["UPDATE_PUBLIC_KEY"]!),
      let key = try? Curve25519.Signing.PublicKey(rawRepresentation: raw),
      let signature = Data(base64Encoded: args[2]), key.isValidSignature(signature, for: zip),
      feed.starts(with: payload),
      let trailer = String(data: feed.dropFirst(payload.count), encoding: .utf8),
      let match = trailer.wholeMatch(of: #/<!-- sparkle-signatures:\nedSignature: ([A-Za-z0-9+/]{86}==)\nlength: ([0-9]+)\n-->\n/#),
      match.2 == String(payload.count),
      let feedSignature = Data(base64Encoded: String(match.1)),
      key.isValidSignature(feedSignature, for: payload) else { exit(1) }
SWIFT

unzip -p "$archive" Homefolio.app/Contents/Info.plist | plutil -convert json -o - - |
    jq -e --arg version "$version" --arg build "$build" '
        .CFBundleIdentifier == "com.homefolio.app" and .CFBundleShortVersionString == $version and
        .CFBundleVersion == $build and .LSMinimumSystemVersion == "26.0" and
        .SUPublicEDKey == env.UPDATE_PUBLIC_KEY and .SUFeedURL == env.UPDATE_FEED_URL and
        .SURequireSignedFeed == true and .SURequireFeedBundleIdentifier == true and
        .SUVerifyUpdateBeforeExtraction == true and .SUSignedFeedFailureExpirationInterval == 0 and
        .SUAllowsPackageUpdates == false and .SUEnableAutomaticChecks == false and
        .SUAllowsAutomaticUpdates == false' >/dev/null || fail "Bundle update settings mismatch"

if [[ $# == 0 ]]; then
    cp SHA256SUMS "$work/"
    (cd "$work" && shasum -a 256 appcast.xml >> SHA256SUMS)
    mv "$feed" appcast.xml
    mv "$work/SHA256SUMS" SHA256SUMS
fi
