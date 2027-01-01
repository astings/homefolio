#!/bin/bash
# Writes mac/notices.txt, the third-party notices copied into Homefolio.app: every crate
# resolved for the Apple silicon build with its license, then each distinct license text once.
# Over-inclusive on purpose: build and test-only crates are listed too.
# With --check, fails when the committed file is out of date.
set -euo pipefail
export LC_ALL=C
cd "$(dirname "$0")/.."
work=$(mktemp -d)
trap 'rm -r "$work"' EXIT
out="$work/notices.txt"

cargo metadata --locked --format-version 1 --filter-platform aarch64-apple-darwin |
    jq -r '[.resolve.nodes[].id] as $ids
        | .packages[]
        | select(.source != null and (.id as $id | $ids | index($id)))
        | [.name, .version, (.license // "see its license file"), (.manifest_path | rtrimstr("/Cargo.toml"))]
        | @tsv' |
    sort >"$work/crates.tsv"
[[ -s $work/crates.tsv ]] || { echo "No crates found" >&2; exit 1; }

{
    echo "Homefolio includes the following third-party software."
    echo "A crate that ships no license file is covered by the license named beside it."
    echo
    while IFS=$'\t' read -r name version license dir; do
        echo "$name $version · $license"
        # One file per distinct text, named by its digest, plus the crates that ship it.
        while read -r file; do
            digest=$(shasum -a 256 <"$file" | cut -c1-64)
            [[ -e $work/$digest.text ]] || cp "$file" "$work/$digest.text"
            echo "$name $version" >>"$work/$digest.users"
            echo "$digest" >>"$work/order"
        done < <(find "$dir" -maxdepth 1 -type f \( -iname 'LICEN[SC]E*' -o -iname 'COPYING*' \
            -o -iname 'NOTICE*' -o -iname 'UNLICENSE*' \) | sort)
    done <"$work/crates.tsv"
    while read -r digest; do
        echo
        echo "------------------------------------------------------------"
        echo "License text shipped with: $(sort -u "$work/$digest.users" | paste -sd, - | sed 's/,/, /g')"
        echo
        cat "$work/$digest.text"
    done < <(awk '!seen[$0]++' "$work/order")
} >"$out"

if [[ ${1:-} == --check ]]; then
    cmp -s "$out" mac/notices.txt || { echo "Run ./mac/notices.sh and commit mac/notices.txt" >&2; exit 1; }
else
    cp "$out" mac/notices.txt
fi
