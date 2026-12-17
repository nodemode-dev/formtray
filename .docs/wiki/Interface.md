# Interface

The interface (`frontend/`) is vanilla TypeScript built with Vite, with no runtime dependencies. It draws the five views (Switcher, Stack, Apps, Windows, Widgets) and Settings, the menus and the titlebar, and it is the same code in the desktop panels, the Android WebView and a browser preview. It holds no state of its own beyond what the engine's snapshot gives it.

## Layout

| Path | What lives there |
|---|---|
| `frontend/src/main.ts` | Start-up: picks the view from the window or `?view=`, mounts it |
| `frontend/src/bridge.ts` | The host bridge: Tauri commands on the desktop, `FormtrayAndroid.invoke` on Android, sample data in a browser; the `Snapshot`, `Prefs` and `Tile` types |
| `frontend/src/views/` | `frontend/src/views/switcher.ts`, `frontend/src/views/stack.ts`, `frontend/src/views/apps.ts`, `frontend/src/views/windows.ts`, `frontend/src/views/widgets.ts`, `frontend/src/views/prefs.ts` (Settings), `frontend/src/views/model.ts` (Language model, Agents, Assistant), `frontend/src/views/notices.ts` |
| `frontend/src/commands.ts` | The one command list: `register`, `run`, `MENUS` (File, Edit, View, Apps, Go, Window, Help) |
| `frontend/src/app-commands.ts` | FormTray's commands and the Settings sections; on macOS sends the list to the global menu bar |
| `frontend/src/menubar.ts`, `frontend/src/titlebar.ts` | The menu row and the titlebar drawn on Linux, Windows and Android |
| `frontend/src/platform.ts`, `frontend/src/android-host.ts` | Which system and form factor the window runs on |
| `frontend/src/theme.ts`, `frontend/src/family-themes.ts`, `frontend/src/ui-scale.ts` | The 26 family themes, the accent, the interface size |
| `frontend/src/ext/` | The extension host: sandboxed frames and the bridge to the engine |
| `frontend/src/demos.ts` | Help, Demo entries |
| `frontend/src/styles/tokens.css`, `frontend/src/styles/layers.css`, `frontend/src/styles/app.css` | Tokens, the z-index layer scale, the styles |
| `frontend/tests/unit/` | vitest tests for the views and the extension host |
| `frontend/vite.config.ts`, `frontend/vite-demos.ts`, `frontend/vite-ext.ts` | The dev server on 5610 and the demo and extension builds |

## How it works

Each view is built once and patched in place from the snapshot, so a panel appears in the frame the hotkey was pressed and never flickers. Every action goes through a command in `frontend/src/commands.ts`; the menus, the shortcuts, the Android menu row and the Assistant all read that list. On macOS the list becomes the system menu bar and no window draws one; on Linux and Windows the Settings window draws a titlebar with the menus; on Android the menu row sits at the top of every page and scrolls sideways.

## The contract

1. Never rebuild a view to change one node; patch it.
2. A new action is a command with an id, a label, a menu and, where useful, a shortcut. Mark it `assistant: false` when the Assistant must not run it.
3. Colours and sizes come from `frontend/src/styles/tokens.css`; every z-index from `frontend/src/styles/layers.css`.
4. The browser preview must keep working with sample data; the demos build from the same views.

## Related

[Architecture](Architecture) · [Desktop Shell](Desktop-Shell) · [Manual: The views](Manual-Views)
