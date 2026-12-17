# Demos

Three browser demos run FormTray's real views with no install, no backend and no network: open each folder's index.html (`demo/index.html`, `demos/switcher/index.html`, `demos/widgets/index.html`). They are built from the same `frontend/src` code over the real registry `core/data/apps.json`, so they show exactly what the app shows. Help, Demo in the app opens them too.

## Layout

| Path | What lives there |
|---|---|
| `demo/` | The overview: the six views (Switcher, Stack, Apps, Windows, Widgets, Settings) over a desktop picture, a built-in sample FormPortal record, and your own FormPortal installed.json and catalog/apps.json when you give them; launches and quits apps in the page, rebinds hotkeys and answers `formtray cli` commands (`demo/src/`, `demo/README.md`) |
| `demos/switcher/` | Keyboard first: hotkey tables for macOS, Windows and Linux, rebinding with the engine's refusals, a keystroke strip and five keyboard flows (`demos/switcher/README.md`) |
| `demos/widgets/` | Widgets and layout: a workday of four boards (09:00 to 17:30) setting tiles, sizes, groups and open apps, with Edit mode, Stack and Windows following (`demos/widgets/README.md`) |
| `frontend/vite-demos.ts`, `frontend/src/demos.ts` | The demo build and the Help menu entries |

## How it works

`npm run build:demo` in `frontend/` rebuilds `demo/` from the tree. Only the bridge is replaced: `demo/src/bridge.ts` and `demo/src/engine.ts` answer the views with an in-page engine instead of Tauri. The release commit rebuilds all three so they embed the new version.

## The contract

1. A demo must keep working opened from disk (file://) with no server and no network.
2. Rebuild the demos when the views change, and in every release commit.
3. Each demo has its own HASHOUT log (`demo/HASHOUT_LOG.md`, `demos/switcher/HASHOUT_LOG.md`, `demos/widgets/HASHOUT_LOG.md`) and credits file.

## Related

[Interface](Interface) · [Releasing](Releasing)
