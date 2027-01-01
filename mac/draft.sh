#!/bin/bash
set -euo pipefail
cd "$(dirname "$0")/.."
[[ ${GITHUB_REPOSITORY:-} == astings/homefolio && ${GITHUB_REF:-} == refs/heads/main &&
    ${GITHUB_EVENT_NAME:-} == workflow_dispatch && ${GITHUB_ACTOR:-} == astings &&
    ${GITHUB_TRIGGERING_ACTOR:-} == astings && $(git rev-parse HEAD) == "$GITHUB_SHA" ]] || exit 1

# Local and staging rehearsals used builds through 4.1.
build="$((GITHUB_RUN_NUMBER + 4)).$GITHUB_RUN_ATTEMPT"
version=$(sed -nE 's/^version = "([0-9]+\.[0-9]+\.[0-9]+)"$/\1/p' mac/Cargo.toml)
tag="v${version:?}-build.$build"
api="repos/$GITHUB_REPOSITORY/releases"
binary=target/release/homefolio-mac

check_draft() {
    [[ $DRAFT =~ ^[0-9]+$ ]] || exit 1
    gh api "$api/$DRAFT" | jq -e --arg sha "$GITHUB_SHA" --arg tag "$tag" '
        select(.draft and .target_commitish == $sha and .tag_name == $tag) | .assets'
}

upload() {
    local digest
    digest=$(shasum -a 256 "$1" | cut -d' ' -f1)
    gh api "https://uploads.github.com/$api/$DRAFT/assets?name=${1##*/}" \
        --method POST -H 'Content-Type: application/octet-stream' --input "$1" |
        jq -e --arg digest "sha256:$digest" '.state == "uploaded" and .digest == $digest' >/dev/null
}

case ${1:-} in
    prepare)
        DRAFT=$(gh api "$api" --method POST -f tag_name="$tag" -f target_commitish="$GITHUB_SHA" \
            -F draft=true -f name="Incomplete Homefolio build $build" --jq .id)
        check_draft | jq -e 'length == 0' >/dev/null
        upload "$binary"
        echo "draft=$DRAFT" >> "$GITHUB_OUTPUT"
        ;;
    receive)
        asset=$(check_draft | jq -e 'select(length == 1 and .[0].name == "homefolio-mac") | .[0]')
        id=$(jq -er '.id | numbers' <<< "$asset")
        digest=$(jq -er .digest <<< "$asset")
        [[ $digest =~ ^sha256:[0-9a-f]{64}$ ]] || exit 1
        mkdir -p target/release
        gh api "$api/assets/$id" -H 'Accept: application/octet-stream' > "$binary"
        echo "${digest#sha256:}  $binary" | shasum -a 256 -c -
        gh api "$api/assets/$id" --method DELETE
        ./mac/package.sh --candidate "$build"
        ;;
    finish)
        check_draft | jq -e 'length == 0' >/dev/null
        assets=3
        if [[ -n ${UPDATE_FEED_URL:-} || -e dist/appcast.xml ]]; then
            ./mac/feed.sh --verify
            assets=4
        fi
        (cd dist && shasum -a 256 -c SHA256SUMS)
        upload dist/NOTES.md
        upload dist/SHA256SUMS
        upload "dist/Homefolio-$version-$build-arm64.zip"
        if [[ $assets == 4 ]]; then
            upload dist/appcast.xml
        fi
        # GitHub resets the proposed tag when a draft edit omits it.
        gh api "$api/$DRAFT" --method PATCH -F draft=true -f tag_name="$tag" \
            -f target_commitish="$GITHUB_SHA" -f name="Homefolio $version ($build)" \
            -F body=@dist/NOTES.md --silent
        check_draft | jq -e --argjson count "$assets" 'length == $count' >/dev/null
        ;;
    *) exit 2 ;;
esac
