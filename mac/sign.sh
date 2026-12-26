#!/bin/bash
set -euo pipefail
cd "$(dirname "$0")/.."
: "${APPLE_CERTIFICATE:?Missing APPLE_CERTIFICATE}"
: "${APPLE_CERTIFICATE_PASSWORD:?Missing APPLE_CERTIFICATE_PASSWORD}"
: "${APPLE_ID:?Missing APPLE_ID}"
: "${APPLE_PASSWORD:?Missing APPLE_PASSWORD}"
: "${APPLE_TEAM_ID:?Missing APPLE_TEAM_ID}"

app=target/candidate/Homefolio.app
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

identity=$(security find-identity -v -p codesigning "$keychain" |
    awk -v team="$APPLE_TEAM_ID" '/"Developer ID Application: / && index($0, "(" team ")") {print $2}')
if ! [[ $identity =~ ^[[:xdigit:]]{40}$ ]]; then
    echo "Expected one Developer ID Application identity for the configured team" >&2
    exit 1
fi
codesign --force --keychain "$keychain" --sign "$identity" --timestamp --options runtime "$app"
codesign --verify --strict "$app"
signature=$(codesign -dvv "$app" 2>&1)
grep -Fxq "TeamIdentifier=$APPLE_TEAM_ID" <<< "$signature"
grep -q '^Timestamp=' <<< "$signature"
grep -q 'flags=.*(runtime)' <<< "$signature"

ditto -c -k --keepParent "$app" "$work/submit.zip"
auth=(--apple-id "$APPLE_ID" --password "$APPLE_PASSWORD" --team-id "$APPLE_TEAM_ID")
xcrun notarytool submit "$work/submit.zip" "${auth[@]}" --wait --timeout 45m \
    --output-format json > "$work/result.json"
id=$(plutil -extract id raw "$work/result.json")
echo "Notary submission $id"
xcrun notarytool log "$id" "${auth[@]}" "$work/log.json"
if [[ $(plutil -extract status raw "$work/result.json") != Accepted ]] ||
    ! jq -e '.status == "Accepted" and (.issues | length == 0)' "$work/log.json" >/dev/null; then
    echo "Review the Apple notary log for $id before proceeding" >&2
    exit 1
fi
xcrun stapler staple "$app"
