# Desktop Shell

The desktop shell (`src-tauri/`) is the Tauri 2 program FormTray ships as on macOS, Windows and Linux. It owns the engine in-process, shows the views as panels on system glass, builds the tray or menu bar menu, registers the global hotkeys, keeps one running copy, starts at login when asked, and opens the Settings window.

## Layout

| Path | What lives there |
|---|---|
| `src-tauri/src/lib.rs` | Set-up, the Tauri commands the interface calls (`snapshot`, `open_app`, `quit_app`, `set_prefs`, `show`, `dismiss`, `engine`, `set_hotkey`, `pause_hotkeys`, `rescan`, `open_demo` and others), the tray menu, `--view` handling, single instance |
| `src-tauri/src/main.rs` | The program entry |
| `src-tauri/src/glass.rs`, `src-tauri/src/theme.rs` | macOS 26 glass, older macOS vibrancy, Windows acrylic, Linux solid panels; the theme handed to the window |
| `src-tauri/src/settings_window.rs`, `src-tauri/src/app_menu.rs` | The Settings window and the macOS global menu built from the interface's command list |
| `src-tauri/src/extensions.rs` | The tray's Extensions submenu and extension commands |
| `src-tauri/src/menu_icons.rs` | App icons in the tray menu, light and dark |
| `src-tauri/src/ui_scale.rs` | The interface size as the window's page zoom |
| `src-tauri/src/desktop_entry.rs`, `src-tauri/src/system_wayland.rs` | Linux AppImage: the applications menu entry, and the system's Wayland libraries |
| `src-tauri/src/keys.rs`, `src-tauri/src/reveal.rs`, `src-tauri/src/notices.rs` | Key handling, showing files, the third-party notices for Settings, About |
| `src-tauri/tauri.conf.json` | Version (FormCompiler's version source), windows, bundles |
| `src-tauri/capabilities/` | What the windows may call |

## How it works

**The tray menu** lists the Form apps open now (in launch order), then pinned apps that are not open, then Switcher, Stack, Apps, Windows and Widgets, the Extensions submenu, Demos, Interface Size (Zoom In, Zoom Out, Actual Size), Check for Updates..., Find Apps Again, Settings... (Cmd or Ctrl+,), Open at Login and Quit FormTray (Cmd or Ctrl+Q). It is rebuilt from the engine's snapshot.

**Hotkeys** are registered with the global shortcut plugin from the engine's table. On Wayland global hotkeys are not available; the person binds `formtray --view apps` (or another view) in the desktop's own shortcut settings, and the single-instance handler passes `--view` to the running copy.

**Panels** are shown at once on the hotkey and kept inside the screen's work area.

## The contract

1. The shell never decides anything the engine can decide; it calls the engine and redraws from the snapshot.
2. A new menu item in the windows comes from the interface's command list, not from Rust, except the tray menu, which must stay a summary of the same snapshot.
3. Keep `src-tauri/tauri.conf.json`'s version in step with the workspace (see [Releasing](Releasing)).

## Gotchas

- The Linux AppImage on Wayland uses the system's Wayland libraries; `FORMTRAY_BUNDLED_WAYLAND=1` keeps the bundled ones.
- On macOS no window draws a menu bar; Settings keeps the traffic lights.

## Related

[Architecture](Architecture) · [Interface](Interface) · [Manual: Menus and hotkeys](Manual-Menus-and-Hotkeys)
