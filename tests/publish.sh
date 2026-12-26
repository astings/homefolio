#!/bin/bash
# Rehearse local promotion without a signing key, Apple services or a server.
set -euo pipefail
cd "$(dirname "$0")/.."
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
mkdir "$work"/{mac,bin,private,Homefolio.app}
cp mac/publish.sh "$work/mac/"
cd "$work"
export PATH="$PWD/bin:$PATH"

cat > mac/feed.sh <<'VERIFY'
#!/bin/bash
set -eu
[[ $1 == --verify ]] || exit 1
cd "$2"
shasum -a 256 -c SHA256SUMS
VERIFY
for tool in codesign syspolicy_check spctl; do ln -s /usr/bin/true "bin/$tool"; done
printf '#!/bin/bash\n[[ $1 == stapler && $2 == validate && -f $3/ticket ]] || exit 1\n' > bin/xcrun
chmod +x mac/feed.sh bin/xcrun

draft() {
    mkdir "$1"
    echo "$1" > "$1/appcast.xml"
    ditto -c -k --keepParent Homefolio.app "$1/$2"
    (cd "$1" && shasum -a 256 "$2" appcast.xml > SHA256SUMS)
}
publish() {
    ln -sfn "$1" dist
    ./mac/publish.sh "$PWD/private"
}
reject() {
    if publish "$1" >/dev/null 2>&1; then echo "Unexpected promotion of $1" >&2; exit 1; fi
    cmp A/appcast.xml private/appcast.xml
}

a=Homefolio-0.1.0-7.1-arm64.zip
b=Homefolio-0.1.0-8.1-arm64.zip
draft unstapled "$b"
touch Homefolio.app/ticket
draft A "$a"
echo B > Homefolio.app/version
draft B "$b"
draft conflict "$a"
publish A
reject unstapled
reject conflict
cmp "A/$a" "private/$a"
cp -R B damaged
echo damage >> "damaged/$b"
reject damaged
cp "B/$b" "damaged/$b"
echo damage >> damaged/appcast.xml
reject damaged
[[ ! -e private/$b ]] || exit 1

# Interrupt after the ZIP lands, then resume without overwriting it.
printf '#!/bin/bash\nexit 1\n' > bin/mv
chmod +x bin/mv
reject B
cmp "B/$b" "private/$b"
unlink bin/mv
publish B
cmp B/appcast.xml private/appcast.xml
publish A
cmp A/appcast.xml private/appcast.xml
cmp "A/$a" "private/$a"
cmp "B/$b" "private/$b"
