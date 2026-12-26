#!/bin/bash
set -euo pipefail
cd "$(dirname "$0")/.."
mkdir -p target
cd target

# SHA-256 from https://api.github.com/repos/sparkle-project/Sparkle/releases/tags/2.11.1
version=2.11.1
archive=Sparkle-$version.tar.xz
digest=d1ab0b72bb04127d1bc3c530a65521a69399149c772d18937e4b5a18a73ade98
if [[ ! -f $archive ]]; then
    curl -fsSL --proto '=https' --remove-on-error \
        "https://github.com/sparkle-project/Sparkle/releases/download/$version/$archive" -o "$archive"
fi
echo "$digest  $archive" | shasum -a 256 -c -

# Trust only a fresh extraction of the verified archive, even on a cache hit.
if [[ -f sparkle/.homefolio-cache ]]; then
    rm -rf sparkle
fi
mkdir sparkle
touch sparkle/.homefolio-cache
tar -xf "$archive" -C sparkle ./LICENSE ./Sparkle.framework ./bin
codesign --verify --deep --strict sparkle/Sparkle.framework
