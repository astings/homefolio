#!/bin/bash
set +x
set -euo pipefail
unset UPDATE_PRIVATE_KEY
cd "$(dirname "$0")/.."
root=$PWD
work=$(mktemp -d "$root/target/feed-test.XXXXXXXX")
trap 'rm -rf "$work"' EXIT
cd "$work"
mkdir -p target/candidate/unpacked/Homefolio.app/Contents dist mac
cp "$root/mac/feed.sh" mac/
ln -s "$root/target/sparkle" target/

# Use a fresh Sparkle seed in memory, without accessing the operator's Keychain.
read -r seed UPDATE_PUBLIC_KEY < <(swift - <<'SWIFT'
import CryptoKit
import Foundation
let key = Curve25519.Signing.PrivateKey()
print(key.rawRepresentation.base64EncodedString(), key.publicKey.rawRepresentation.base64EncodedString())
SWIFT
)
export UPDATE_PUBLIC_KEY UPDATE_FEED_URL=https://example.com:8443/staging/appcast.xml
archive=Homefolio-0.1.0-7.1-arm64.zip
(
    cd target/candidate/unpacked
    plist=Homefolio.app/Contents/Info.plist
    plutil -create xml1 "$plist"
    plutil -insert CFBundleIdentifier -string com.homefolio.app "$plist"
    plutil -insert CFBundleShortVersionString -string 0.1.0 "$plist"
    plutil -insert CFBundleVersion -string 7.1 "$plist"
    plutil -insert LSMinimumSystemVersion -string 26.0 "$plist"
    plutil -insert SUFeedURL -string "$UPDATE_FEED_URL" "$plist"
    plutil -insert SUPublicEDKey -string "$UPDATE_PUBLIC_KEY" "$plist"
    for field in SURequireSignedFeed SURequireFeedBundleIdentifier SUVerifyUpdateBeforeExtraction; do
        plutil -insert "$field" -bool YES "$plist"
    done
    for field in SUAllowsPackageUpdates SUEnableAutomaticChecks SUAllowsAutomaticUpdates; do
        plutil -insert "$field" -bool NO "$plist"
    done
    plutil -insert SUSignedFeedFailureExpirationInterval -integer 0 "$plist"
    ditto -c -k --keepParent Homefolio.app "$work/dist/$archive"
)
(cd dist && shasum -a 256 "$archive" > SHA256SUMS)

reject() {
    if ./mac/feed.sh "$@" > check.log 2>&1; then
        echo "An invalid update passed the feed check" >&2
        exit 1
    fi
}

./mac/feed.sh --check-config
UPDATE_FEED_URL=http://example.com/appcast.xml reject --check-config
UPDATE_PRIVATE_KEY=malformed-secret reject
[[ $(< check.log) != *malformed-secret* ]]
UPDATE_PRIVATE_KEY=$(openssl rand -base64 32) reject
[[ ! -e dist/appcast.xml ]]

UPDATE_PRIVATE_KEY=$seed ./mac/feed.sh
printf '%s\n' "$seed" | target/sparkle/bin/sign_update --verify --ed-key-file - dist/appcast.xml
cp -R dist downloaded
./mac/feed.sh --verify downloaded
head -c 128 "dist/$archive" > "downloaded/$archive"
reject --verify downloaded

# Recomputed checksums must not hide a changed ZIP or feed.
reject_rehashed() {
    (cd downloaded && shasum -a 256 "$archive" appcast.xml > SHA256SUMS)
    reject --verify downloaded
}
cp "dist/$archive" downloaded/
printf X | dd of="downloaded/$archive" conv=notrunc 2>/dev/null
reject_rehashed
cp "dist/$archive" downloaded/
sed 's/<sparkle:version>7.1/<sparkle:version>7.2/' dist/appcast.xml > downloaded/appcast.xml
printf '%s\n' "$seed" | target/sparkle/bin/sign_update --disable-signing-warning --ed-key-file - -p downloaded/appcast.xml
reject_rehashed
other=$(openssl rand -base64 64 | tr -d '\n')
sed "s|^edSignature: .*|edSignature: $other|" dist/appcast.xml > downloaded/appcast.xml
reject_rehashed
