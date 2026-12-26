#!/bin/bash
set -euo pipefail
unset UPDATE_PRIVATE_KEY
cd "$(dirname "$0")/.."
if [[ $# != 1 || $1 != /* || ! -d $1 || $1 -ef dist || $1 -ef / ]]; then
    echo "Usage: $0 ABSOLUTE_PRIVATE_FEED_DIRECTORY" >&2
    exit 2
fi
target=$1
feed=$target/appcast.xml
if [[ -L $feed || ( -e $feed && ! -f $feed ) ]]; then
    echo "Expected a regular appcast.xml" >&2
    exit 1
fi

# Verify a private snapshot so changes in dist/ cannot bypass verification.
umask 077
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
archives=(dist/Homefolio-*-arm64.zip)
[[ ${#archives[@]} == 1 ]] || { echo "Expected one draft ZIP" >&2; exit 1; }
archive=${archives[0]##*/}
for file in "dist/$archive" dist/appcast.xml dist/SHA256SUMS; do
    [[ -f $file && ! -L $file ]] || { echo "Expected a regular file at $file" >&2; exit 1; }
    cp "$file" "$work/"
done
./mac/feed.sh --verify "$work"
ditto -x -k "$work/$archive" "$work/unpacked"
app=$work/unpacked/Homefolio.app
codesign --verify --deep --strict "$app"
xcrun stapler validate "$app"
syspolicy_check distribution "$app"
spctl --assess --type execute "$app"

# Keep old archives for cached feeds. A retry or withdrawal may reuse the same bytes.
stage=$(mktemp -d "$target/.homefolio.XXXXXXXX")
trap 'rm -rf "$work" "$stage"' EXIT
cp "$work/$archive" "$work/appcast.xml" "$stage/"
cmp "$work/$archive" "$stage/$archive"
cmp "$work/appcast.xml" "$stage/appcast.xml"
if [[ -f $target/$archive && ! -L $target/$archive ]]; then
    cmp "$stage/$archive" "$target/$archive"
else
    link "$stage/$archive" "$target/$archive"
fi
mv -f "$stage/appcast.xml" "$feed"
