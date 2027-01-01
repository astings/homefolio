#!/bin/bash
set -euo pipefail
cd "$(dirname "$0")/.."
work=target/candidate
app="$work/Homefolio.app"
plist="$app/Contents/Info.plist"
version=$(plutil -extract CFBundleShortVersionString raw "$plist")
build=$(plutil -extract CFBundleVersion raw "$plist")
archive="Homefolio-$version-$build-arm64.zip"

# Verify a fresh extraction of the exact archive destined for S10.
mkdir "$work/output" "$work/unpacked"
ditto -c -k --keepParent "$app" "$work/output/$archive"
ditto -x -k "$work/output/$archive" "$work/unpacked"
copy="$work/unpacked/Homefolio.app"
codesign --verify --deep --strict "$copy"
xcrun stapler validate "$copy"
syspolicy_check distribution "$copy"
spctl --assess --type execute "$copy"
./mac/check-mcp.sh "$copy"

(
    cd "$work/output"
    shasum -a 256 "$archive" > SHA256SUMS
    shasum -a 256 -c SHA256SUMS
    {
        echo "# Homefolio $version ($build)"
        echo
        echo "Private rehearsal for Apple silicon on macOS 26+. Apply and Restore change the iPhone over USB."
        echo "Source commit $(git rev-parse HEAD)"
        echo
        git log -10 --no-merges --format='- %s (%h)'
    } > NOTES.md
)
mkdir dist
mv "$work/output/"* dist/
