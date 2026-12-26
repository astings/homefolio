#!/bin/bash
set -euo pipefail
cd "$(dirname "$0")/.."
export PATH="$PATH:/opt/homebrew/bin:/usr/local/bin"
command -v jq >/dev/null || { echo "Install jq before notarizing." >&2; exit 1; }

app=target/candidate/Homefolio.app
work=target/candidate/notary
codesign --verify --strict "$app"
signature=$(codesign -dvv "$app" 2>&1)
team=$(sed -nE 's/^TeamIdentifier=([A-Z0-9]{10})$/\1/p' <<< "$signature")
if [[ -z $team ]] || ! grep -Fxq 'Identifier=com.homefolio.app' <<< "$signature" ||
    ! grep -q '^Authority=Developer ID Application: ' <<< "$signature" ||
    ! grep -q '^Timestamp=' <<< "$signature" || ! grep -q 'flags=.*(runtime)' <<< "$signature"; then
    echo "Expected a timestamped Developer ID Application signature with hardened runtime." >&2
    exit 1
fi
if [[ -e dist || -e $work ]]; then
    echo "Previous output or submission found. Check its status before starting another run." >&2
    exit 1
fi

if [[ $# == 1 && $1 == --ci ]]; then
    [[ $team == "${APPLE_TEAM_ID:?}" ]] || exit 1
    auth=(--apple-id "${APPLE_ID:?}" --password "${APPLE_PASSWORD:?}" --team-id "$team")
elif [[ $# == 1 && $1 == --keychain ]]; then
    auth=(--keychain-profile Homefolio)
    xcrun notarytool history "${auth[@]}" >/dev/null
elif [[ $# == 0 && -t 0 ]]; then
    echo "Homefolio will send the signed app to Apple for notarization and keep the result locally."
    echo "Apple's secure prompt saves your app-specific password in the Homefolio Keychain profile."
    read -rs -p "Apple Account email (hidden, Return to reuse the existing Homefolio profile): " account
    echo
    auth=(--keychain-profile Homefolio)
    if [[ -n $account ]]; then
        [[ $account == ?*@?* ]] || { echo "Expected your Apple Account email." >&2; exit 1; }
        xcrun notarytool store-credentials Homefolio --apple-id "$account" --team-id "$team" --validate
    else
        xcrun notarytool history "${auth[@]}" >/dev/null
    fi
    read -r -p "Submit Homefolio.app to Apple now? [y/N] " answer
    [[ $answer == [yY] ]] || exit 0
else
    echo "Run this command in Terminal." >&2
    exit 2
fi

mkdir -m 700 "$work"
ditto -c -k --keepParent "$app" "$work/submit.zip"
xcrun notarytool submit "$work/submit.zip" "${auth[@]}" --output-format json > "$work/submission.json"
id=$(plutil -extract id raw "$work/submission.json")
echo "Notary submission recorded"
xcrun notarytool wait "$id" "${auth[@]}" --timeout 45m --output-format json > "$work/result.json"
xcrun notarytool log "$id" "${auth[@]}" "$work/log.json" >/dev/null
if [[ $(plutil -extract status raw "$work/result.json") != Accepted ]] ||
    ! jq -e '.status == "Accepted" and (.issues | length == 0)' "$work/log.json" >/dev/null; then
    echo "Review the Apple notary log before proceeding" >&2
    exit 1
fi
xcrun stapler staple "$app"
if [[ ${1:-} != --ci ]]; then
    ./mac/stage.sh
    echo "Verified. Your private ZIP, checksum and notes are in $PWD/dist/."
fi
