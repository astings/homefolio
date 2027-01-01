#!/bin/bash
set -euo pipefail
cd "$(dirname "$0")/.."
export CARGO_TARGET_DIR="$PWD/target"
updates=false
if [[ -n ${UPDATE_FEED_URL:-} || -n ${UPDATE_PUBLIC_KEY:-} ]]; then
    [[ ${1:-} == --candidate ]] || { echo "Update settings require --candidate" >&2; exit 2; }
    ./mac/feed.sh --check-config
    updates=true
fi
if [[ $# == 0 ]]; then
    cargo build --locked -p homefolio-mac
    app=target/Homefolio.app
    binary=target/debug/homefolio-mac
elif [[ $# == 2 && $1 == --candidate && $2 =~ ^[1-9][0-9]{0,3}\.[1-9][0-9]?$ ]]; then
    # The signing runner gets just the executable from the credential-free build.
    binary=target/release/homefolio-mac
    if [[ $(lipo -archs "$binary") != arm64 ]] ||
        ! vtool -show-build "$binary" | grep -Eq '^[[:space:]]*minos 26\.0$'; then
        echo "Expected an arm64 build targeting macOS 26.0" >&2
        exit 1
    fi
    links=$(otool -L "$binary")
    if [[ $updates == true ]]; then
        if [[ $links != *"@rpath/Sparkle.framework/Versions/B/Sparkle "* ]] ||
            ! otool -l "$binary" | grep -F 'path @executable_path/../Frameworks ' >/dev/null; then
            echo "Rebuild homefolio-mac with --features updates" >&2
            exit 1
        fi
        ./mac/sparkle.sh
    elif [[ $links == *Sparkle.framework/* ]]; then
        echo "Sparkle requires UPDATE_FEED_URL and UPDATE_PUBLIC_KEY" >&2
        exit 1
    fi
    app=target/candidate/Homefolio.app
    mkdir target/candidate
else
    echo "Usage: $0 [--candidate RUN.ATTEMPT]" >&2
    exit 2
fi
mkdir -p "$app/Contents/MacOS"
plist="$app/Contents/Info.plist"
cp mac/Info.plist "$plist"
install -m 755 "$binary" "$app/Contents/MacOS/Homefolio"
# Every build gets the icon. Resources are sealed by the signature, so copy before signing.
mkdir -p "$app/Contents/Resources"
cp mac/icon/AppIcon.icns "$app/Contents/Resources/AppIcon.icns"
cp mac/notices.txt "$app/Contents/Resources/Third-Party Notices.txt"
version=$(sed -nE 's/^version = "([0-9]+\.[0-9]+\.[0-9]+)"$/\1/p' mac/Cargo.toml)
: "${version:?Expected a numeric version in mac/Cargo.toml}"
plutil -replace CFBundleShortVersionString -string "$version" "$plist"
if [[ $# == 0 ]]; then
    codesign --force --sign - "$app"
else
    plutil -replace CFBundleIdentifier -string com.homefolio.app "$plist"
    plutil -replace CFBundleVersion -string "$2" "$plist"
    plutil -insert LSMinimumSystemVersion -string 26.0 "$plist"
    if [[ $updates == true ]]; then
        ditto target/sparkle/Sparkle.framework "$app/Contents/Frameworks/Sparkle.framework"
        mkdir -p "$app/Contents/Resources"
        cp target/sparkle/LICENSE "$app/Contents/Resources/Sparkle-LICENSE.txt"
        plutil -insert SUFeedURL -string "$UPDATE_FEED_URL" "$plist"
        plutil -insert SUPublicEDKey -string "$UPDATE_PUBLIC_KEY" "$plist"
        plutil -insert SURequireSignedFeed -bool true "$plist"
        plutil -insert SUVerifyUpdateBeforeExtraction -bool true "$plist"
        plutil -insert SURequireFeedBundleIdentifier -bool true "$plist"
        plutil -insert SUSignedFeedFailureExpirationInterval -integer 0 "$plist"
        plutil -insert SUAllowsPackageUpdates -bool false "$plist"
        plutil -insert SUEnableAutomaticChecks -bool false "$plist"
        plutil -insert SUAllowsAutomaticUpdates -bool false "$plist"
        # Ad hoc signatures have no team for library validation. sign.sh enables runtime.
        codesign --force --sign - "$app"
    else
        codesign --force --options runtime --sign - "$app"
    fi
fi
plutil -lint "$plist"
codesign --verify --deep --strict "$app"
