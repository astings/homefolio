#!/bin/bash
# Finish a private CI run from a reviewed checkout using this Mac's Keychain.
set -euo pipefail
cd "$(dirname "$0")/.."
[[ $# == 1 && $1 =~ ^[0-9]+$ ]] || { echo "Usage: $0 RUN_ID" >&2; exit 2; }
run=$1
sha=$(git rev-parse HEAD)
remote=$(git remote get-url staging)
[[ ${remote%.git} =~ [:/]([A-Za-z0-9-]+/[A-Za-z0-9_.-]+)$ ]] || exit 1
repo=${BASH_REMATCH[1]}
api="repos/$repo/actions/runs/$run"
owner=${repo%%/*}
export GH_HOST=github.com
GH_TOKEN=$(gh auth token --hostname github.com --user "$owner")
export GH_TOKEN
[[ $(gh api user --jq .login) == "$owner" ]] || exit 1

metadata=$(gh api "$api")
if ! jq -e --arg sha "$sha" --arg repo "$repo" '
    .repository.full_name == $repo and .repository.private == true and
    .repository.id == .head_repository.id and .head_branch == "main" and
    .path == ".github/workflows/ci.yml" and .event == "workflow_dispatch" and
    .head_sha == $sha and .conclusion == "success" and .status == "completed"
' <<< "$metadata" >/dev/null; then
    echo "Expected a successful manual private main build of the checked-out commit." >&2
    exit 1
fi
attempt=$(jq -er .run_attempt <<< "$metadata")
build=$(jq -er '"\(.run_number + 1).\(.run_attempt)"' <<< "$metadata")
artifact=$(gh api "$api/artifacts" | jq -ce --arg name "unsigned-$attempt" '
    [.artifacts[] | select(.name == $name and .expired == false)] | select(length == 1) | .[0]')
id=$(jq -er .id <<< "$artifact")
digest=$(jq -er .digest <<< "$artifact")
[[ $id =~ ^[0-9]+$ && $attempt =~ ^[0-9]+$ && $digest =~ ^sha256:[0-9a-f]{64}$ ]] || exit 1
work="target/rehearsals/$run-$attempt"
mkdir -p target/rehearsals
mkdir -m 700 "$work"
gh api "repos/$repo/actions/artifacts/$id/zip" > "$work/unsigned.zip"
unset GH_TOKEN
echo "${digest#sha256:}  $work/unsigned.zip" | shasum -a 256 -c -

# Use only the executable from CI. Keep scripts and previous candidates local.
git clone --quiet --no-checkout . "$work/source"
cd "$work/source"
git checkout --quiet --detach "$sha"
mkdir -p target/release
unzip -p ../unsigned.zip homefolio-mac > target/release/homefolio-mac
./mac/package.sh --candidate "$build"
./mac/sign.sh --local
./mac/notarize.command --keychain
