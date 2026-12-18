# Extensions

FormTray hosts extensions made to the Form Extension Contract, API 1, with product id `formtray`. An extension is a folder with a manifest.json and a web page. FormPortal installs it; form.ext runs one from a folder while you make it; FormTray loads it in a sandboxed frame. The full reference, with every call, permission and error code, is `docs/EXTENSIONS.md`; this page is the map.

## Layout

| Path | What lives there |
|---|---|
| `docs/EXTENSIONS.md` | The contract as FormTray implements it |
| `core/src/extensions.rs` | Finding extensions in FormPortal's folder (extensions/formtray/enabled.json and form.ext's dev.json there), reading and checking manifests |
| `src-tauri/src/extensions.rs` | The tray's Extensions submenu and running contributed commands |
| `frontend/src/ext/host.ts`, `frontend/src/ext/host-bridge.ts`, `frontend/src/ext/sheet.ts` | The sandboxed frames, the bridge to the engine, the Extensions panel |
| `frontend/vite-ext.ts` | The development routes `/api/extensions` served through `formtray-cli` |
| `core/tests/extensions_contract.rs`, `frontend/tests/unit/ext/` | Contract tests |

## How it works

FormTray has no document of its own; what a person arranges (the Widgets tiles, the Stack pins and the hidden apps) is the **board**. `document.read` returns the board with the list of Form apps around it, and `document.apply` changes it. Permissions are the contract's `document` and `files-read`, plus FormTray's own `apps` (open, quit and control other Form apps). The first run of an extension version shows a consent card.

Extensions appear in the tray's Extensions submenu (one item per command, then Extensions Panel, Reload Extensions and Manage in FormPortal), in the Extensions panel (also the button in the Widgets header), as tiles on the Widgets board for `dock` panels, as cards for `dialog` panels, in the Apps view's search for commands, and through `formtray-cli extension_command`.

Not available in this version: `files.save` and `net.fetch` (both answer -32003).

## The contract

1. Every call checks the permission the manifest declared and the person granted.
2. An extension never reaches the network through FormTray.
3. A manifest whose `product` is not `formtray` is not loaded.

## Gotchas

- FormTray re-reads the extension lists every second while its panel is open and every 3 seconds otherwise, and on Reload Extensions.

## Related

[Architecture](Architecture) · [Command Line](Command-Line)
