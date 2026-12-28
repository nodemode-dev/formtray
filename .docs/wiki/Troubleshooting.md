# Troubleshooting

Real failure modes from `CHANGELOG.md`, `README.md` and the HASHOUT logs, with their fixes.

| Symptom | Cause and fix |
|---|---|
| A Form app does not show in FormTray | Only released family apps show: its release time must have passed or FormPortal's catalogue must list it. If it is released but installed somewhere unusual, add the folder under Settings, Where to Look, then File, Find Apps Again. `./formtray cli list` shows what was found and where. |
| An app FormPortal installed will not open on Linux or Windows | FormTray starts a FormPortal-installed program only if it matches FormPortal's SHA-256 file list. If the file changed, is missing, or the list cannot be read, it refuses and says why: reinstall the app with FormPortal. macOS does not make this check. |
| The hotkeys do nothing on Linux | Global hotkeys work on X11 only. On Wayland bind `formtray --view apps` (or `switcher`, `stack`, `windows`, `widgets`) in the desktop's keyboard settings. |
| A new hotkey is refused | It clashes with a chord the system keeps (for example the system app switcher or Spotlight) or with another FormTray action, or it does not parse. Pick another; the message names the clash. Give modifiers and one key, for example `Control+Alt+Super+KeyF`. |
| Bringing an app forward on Windows only flashes its taskbar button | Windows' foreground lock refused the focus request. Click the button. |
| Opening a running app on Linux starts a second copy | Focusing a running app on Linux needs `xdotool` and X11; without them FormTray starts the app again. Install `xdotool`. |
| A hotkey set with `formtray-cli hotkey` was lost while FormTray ran (before 0.16.2) | Fixed in 0.16.2: the running app re-reads settings changed by another program before it saves. |
| Quit on Windows lost unsaved work (before 0.16.2) | Fixed in 0.16.2: Quit asks the app to close politely first. |
| The Linux AppImage crashed at start on Wayland (before 0.20.0) | Fixed in 0.20.0: it uses the system's Wayland libraries when present. `FORMTRAY_BUNDLED_WAYLAND=1` keeps the AppImage's own copies. |
| The AppImage added itself to the applications menu | It does so on first start. Use Remove on the notice, or turn off Settings, General, Add to the applications menu (AppImage). |
| A panel opened above the top of the screen at a large interface size | Fixed in 0.20.0: panels start inside the work area. |
| `formtray.bat` printed "Port 5610 is already in use" when run again in the same console (before 0.16.2) | The previous dev server still held port 5610. Fixed in 0.16.2: the launcher checks whether the interface already answers before starting another. |
| Quit does nothing on Android | Android does not let one app close another; FormTray says so. Close the app from Android's recent apps. |
| `./formtray` says "Run ./formtray_oc_install first." | The interface packages are missing. Run `./formtray_oc_install` (`formtray_oc_install.bat` on Windows). |
| `npm audit` fails in CI | A dev-tool advisory (Vite). Take the patched version in `frontend/package.json` and the lock file in a `fix(deps)` change. |

## Related

[Getting Started](Getting-Started) · [Engine](Engine)
