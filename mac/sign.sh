#!/bin/bash
set -euo pipefail
cd "$(dirname "$0")/.."
app=target/candidate/Homefolio.app

sign_app() {
    local sign=(codesign --force --sign "$identity" --timestamp --options runtime)
    local framework="$app/Contents/Frameworks/Sparkle.framework"
    local tools="$framework/Versions/B"
    codesign --verify --deep --strict "$app"
    if [[ -d $framework ]]; then
        # https://sparkle-project.org/documentation/sandboxing/#code-signing
        "${sign[@]}" "$tools/XPCServices/Installer.xpc"
        "${sign[@]}" --preserve-metadata=entitlements "$tools/XPCServices/Downloader.xpc"
        "${sign[@]}" "$tools/Autoupdate"
        "${sign[@]}" "$tools/Updater.app"
        "${sign[@]}" "$framework"
    fi
    "${sign[@]}" "$app"
    codesign --verify --deep --strict "$app"
}

if [[ $# == 1 && $1 == --local ]]; then
    if [[ -e target/candidate/notary || -e dist ]]; then
        echo "Preserve the previous submission and start with a fresh build before signing." >&2
        exit 1
    fi
    [[ $(plutil -extract CFBundleIdentifier raw "$app/Contents/Info.plist") == com.homefolio.app ]] || exit 1
    identity=$(security find-identity -v -p codesigning |
        awk '/"Developer ID Application: / {print $2}' | sort -u)
    if ! [[ $identity =~ ^[[:xdigit:]]{40}$ ]]; then
        echo "Expected one distinct Developer ID Application identity in Keychain" >&2
        exit 1
    fi
    sign_app
    echo "Local Developer ID signature verified."
    exit 0
fi
[[ $# == 0 ]] || exit 2
: "${APPLE_CERTIFICATE:?Missing APPLE_CERTIFICATE}"
: "${APPLE_CERTIFICATE_PASSWORD:?Missing APPLE_CERTIFICATE_PASSWORD}"
: "${APPLE_ID:?Missing APPLE_ID}"
: "${APPLE_PASSWORD:?Missing APPLE_PASSWORD}"
: "${APPLE_TEAM_ID:?Missing APPLE_TEAM_ID}"
[[ ${GITHUB_ACTIONS:-} == true && ${RUNNER_ENVIRONMENT:-} == github-hosted ]] || exit 1

umask 077
work=$(mktemp -d "${RUNNER_TEMP:?}/sign.XXXXXXXX")
keychain="$work/sign.keychain-db"
cleanup() {
    security delete-keychain "$keychain" >/dev/null 2>&1 || true
    rm -rf "$work"
}
trap cleanup EXIT
password=$(openssl rand -hex 32)
security create-keychain -p "$password" "$keychain"
security unlock-keychain -p "$password" "$keychain"
printf '%s' "$APPLE_CERTIFICATE" | base64 -D > "$work/sign.p12"
security import "$work/sign.p12" -k "$keychain" -P "$APPLE_CERTIFICATE_PASSWORD" -T /usr/bin/codesign
security set-key-partition-list -S apple-tool:,apple: -s -k "$password" "$keychain" >/dev/null
# On this disposable runner, codesign must be able to discover the imported identity.
security list-keychains -d user -s "$keychain"

identity=$(security find-identity -v -p codesigning |
    awk -v team="$APPLE_TEAM_ID" '/"Developer ID Application: / && index($0, "(" team ")") {print $2}')
if ! [[ $identity =~ ^[[:xdigit:]]{40}$ ]]; then
    echo "Expected one Developer ID Application identity for the configured team" >&2
    exit 1
fi
sign_app
./mac/notarize.command --ci
