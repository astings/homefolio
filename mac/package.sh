#!/bin/sh
set -eu
cd "$(dirname "$0")/.."
export CARGO_TARGET_DIR="$PWD/target"
cargo build --locked -p homefolio-mac
app="$CARGO_TARGET_DIR/Homefolio.app"
mkdir -p "$app/Contents/MacOS"
cp mac/Info.plist "$app/Contents/"
cp "$CARGO_TARGET_DIR/debug/homefolio-mac" "$app/Contents/MacOS/Homefolio"
plutil -lint "$app/Contents/Info.plist"
codesign --force --sign - "$app"
codesign --verify --strict "$app"
