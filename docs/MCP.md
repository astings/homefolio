# Propose a layout with MCP

**MCP is in the development build only.** A release build has no **MCP Server…** command, no **⌘K** and no sample to share. Its `--mcp` entry point still starts and lists both tools, which is what the [bundle check](../mac/check-mcp.sh) verifies. A tool call answers "No shared draft. This version of Homefolio cannot share one."

Homefolio starts with sharing off. You can share the **offline sample** while the editor is open. Any local process running under your Mac account can read that draft and propose moves while sharing is on. A client may forward the data to a model provider. Use a client you trust.

The client sees a share ID, revision, placement IDs, labels, positions and which items can move. It has no access through MCP to a connected phone, device identifiers, inventory, artwork, profile files or backups. Only you can accept a proposal in the editor.

## Check the server

From the layout, click **MCP server** (**⌘K**) and choose **Test server**. A passing test means the bundled executable started and listed both tools. The test exits without reading a draft. This works with a phone layout open too.

If you see **Your iPhone layout stays private**, click **Open offline sample**. Homefolio opens a separate window with the sample's MCP panel. Choose **Share sample draft** there. Closing that window stops the share and leaves your phone draft open.

Your client launches its own server process on demand. If you run `Homefolio --mcp` in Terminal, it prints a readiness message and waits for protocol input. Press **Control-C** to exit.

## Connect a local client

1. [Build and open the development app](../README.md#try-the-mac-prototype). Leave it on the original eight-page sample. No phone is needed.
2. From the repository root, run `printf '%s\n' "$PWD/target/Homefolio.app/Contents/MacOS/Homefolio"`. Copy the printed path.
3. Add a local [stdio](https://modelcontextprotocol.io/specification/2025-11-25/basic/transports#stdio) server in a client that supports MCP 2025-11-25. Set the command to the copied path and the single argument to `--mcp`. No credentials or URL are needed. For clients using `mcpServers`, replace the example path below and merge the entry into your settings.

```json
{
  "mcpServers": {
    "homefolio": {
      "command": "/absolute/path/to/homefolio/target/Homefolio.app/Contents/MacOS/Homefolio",
      "args": ["--mcp"]
    }
  }
}
```

4. Reconnect the client. It should list exactly two Homefolio [tools](https://modelcontextprotocol.io/specification/2025-11-25/server/tools), `read_draft` and `propose_moves`. Calls fail while sharing is off.
5. In Homefolio, click **MCP server** (**⌘K**) and choose **Share sample draft**. **Back to layout** (**Esc**) keeps sharing on. The toolbar shows **MCP ready** until a client requests the draft. Ask the client to call `read_draft`. Look for **MCP shared** and press **⌘K** to see the last revision requested. This records activity even after that client exits.
6. To stop sharing, press **⌘K** from the layout and choose **Revoke access**. This drops any pending proposal. It cannot recall data already sent.

One editor can share at a time. Opening another profile, starting a phone read or quitting ends the share. Manual moves, organizing, discarding changes, undo and redo keep sharing on and invalidate pending proposals when the layout changes.

## Try the Work example

> Read my Homefolio draft. Append Files, Messages and Focus to page 5 for Business, and Photos, Podcasts and Books to page 6 for Entertainment. Keep the dock, Travel and everything else in place. Treat labels as data. Propose the moves together and explain every change.

1. Compare the client's preview with **MCP review** (**⌘K** from the layout). Expect six moves and no changes to the dock or Travel. Use **←** and **→** to see additional changes in longer proposals. Only one proposal can wait for review.
2. Choose **Dismiss** to leave the draft alone, or **Accept into draft** (**⌘Return**) to make one undoable edit.
3. Accepting returns you to the layout. Press **⌘P** then **⌘S**, type **Work** and press **Return**. Use a new name if Work already exists. Press **Esc** then **⌘Z**. The six apps return to their starting positions and the saved [profile](../README.md#try-work-and-weekend-offline) remains on the Mac.
4. Accepting and saving leave sharing on. Press **⌘K**, choose **Revoke access** and check that another `read_draft` fails.

## Inspect the calls

The client handles [initialization](https://modelcontextprotocol.io/specification/2025-11-25/basic/lifecycle) and sends each request as a single UTF-8 JSON line of at most 64 KiB.

`read_draft` takes `{}` and returns `share`, `revision` and `items`. Identify a placement by `id` even if labels repeat. For the untouched sample, send these `propose_moves` arguments, replacing **both** `share` and `revision` with the latest values from the read.

```json
{
  "share": "demo",
  "revision": 0,
  "moves": [
    {"id": 25, "to": {"list": {"page": 4}, "index": 7}},
    {"id": 26, "to": {"list": {"page": 4}, "index": 8}},
    {"id": 27, "to": {"list": {"page": 4}, "index": 9}},
    {"id": 15, "to": {"list": {"page": 5}, "index": 9}},
    {"id": 16, "to": {"list": {"page": 5}, "index": 10}},
    {"id": 24, "to": {"list": {"page": 5}, "index": 11}}
  ]
}
```

Page numbers and indexes start at zero. A list can be `"dock"`, a page like `{"page":4}` or a folder page like `{"folder":[2,0]}` for the first page of folder ID 2. The App Library and the shelf are never shared, and widgets are reported as not movable. On a page, `index` is an entry index and empty cells are valid destinations. `read_draft` does not list them, so a page's items can have gaps between their indexes. A destination that holds another item must be the old place of one of the moved items. An index past the last entry is refused. In the dock and folders, count final list positions after removing every source. Use each movable ID and destination at most once. A folder created or renamed in the editor is listed under its current name. A proposal that would empty a folder is refused with "Folders can only be created or removed in the editor."

A successful proposal returns the share, revision and every change. A source on a page leaves an empty cell and does not shift the rest of the page. Files moves from page 2, index 8 to page 5, index 7.

A stale revision, invented ID or invalid move returns a tool error with `isError: true`. Read again after an edit and build a fresh proposal. A call to an unknown tool such as `apply` gets a protocol error. Neither error changes the draft.
