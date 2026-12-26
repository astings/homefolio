#!/bin/bash
set -euo pipefail
app=${1:?Provide the Homefolio.app path}
version=$(plutil -extract CFBundleShortVersionString raw "$app/Contents/Info.plist")
replies=$("$app/Contents/MacOS/Homefolio" --mcp <<'EOF'
{"jsonrpc":"2.0","id":0,"method":"initialize","params":{"protocolVersion":"2025-11-25","capabilities":{},"clientInfo":{"name":"Bundle check","version":"1"}}}
{"jsonrpc":"2.0","method":"notifications/initialized"}
{"jsonrpc":"2.0","id":1,"method":"tools/list"}
EOF
)
jq -se --arg version "$version" '
    length == 2 and .[0].id == 0 and
    .[0].result.serverInfo == {name:"Homefolio",version:$version} and
    .[1].id == 1 and ([.[1].result.tools[].name] | sort) == ["propose_moves","read_draft"]
' <<< "$replies" >/dev/null
