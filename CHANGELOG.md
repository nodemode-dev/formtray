# Changelog

FormTray's releases. Earlier versions are recorded in the HASHOUT logs (`core`, `frontend`, `src-tauri`, `demo`, `demos/*`).

## 0.22.2 · 2026-12-25

### New

- FormTray lists twelve more Form apps: FormLedger, FormCite, FormBlocks, FormChem, FormShot, FormAvatar, FormDepth, FormSocial, FormLingo, FormMark, FormAnything and form.ext.

### Improved

- When Open at Login cannot be turned on or off, a message says why.
- `formtray --view` with a name that is not a view names the five views and opens FormTray, instead of doing nothing.
- The documents say exactly when FormTray goes on the network, including its check for Ollama when it starts and when Settings opens.

### Fixed

- Linux: an app that was quit no longer stays shown as open, and opening it again starts one copy.
- Linux: an AppImage in any folder is found through its applications menu entry, also with a version in its file name or a space in its path.
- Panels and Settings stay inside the screen at every interface size. In a smaller panel the lists scroll and the Switcher draws its icons smaller.
- Linux: Settings opens in the middle of the screen, and the Switcher and the Stack have their right size the first time they are shown.
- Open at Login shows what the system does. It no longer stays ticked after the login item was removed, and on macOS and Linux it is written again after FormTray was moved.

## 0.22.1 · 2026-12-23

### Fixed

- Right-clicking a FormTray window, or an extension's panel in it, no longer opens the browser's menu (Back, Refresh, Save as, Print). Text fields keep Cut, Copy and Paste.

## 0.22.0 · 2026-12-21

### Improved

- Settings has a rail of tabs beside its sections, joined by a wire, like the other Form apps. The arrow under the tabs folds them to icons. The window opens larger to fit both.
- Menus work from the keyboard on Windows and Linux: Alt or F10 reaches them, Alt with a first letter opens one, and Home, End and first letters move in it. A long menu shows that there is more below.
- Drop-down lists follow the theme, and long ones can be searched.
- The settings button is the family's gear.
- Opening Settings no longer reads your keys from the system keychain, so it does not ask for them. It shows the last four characters of a key once that key has been used.

## 0.21.0 · 2026-12-15

FormTray comes to Android, and Settings gains menus, language models and agents.

### New

- Android: FormTray for Android 14 and newer, the same window and engine as on a computer. With no tray on Android, a notification keeps your first two pinned apps and the Switcher one tap away, a Quick Settings tile opens the Switcher, and a Home screen widget holds four pinned apps.
- Android: Form apps on the device are found and opened from every view, the notification and the widget, and count as used. Quit says plainly that Android does not let one app close another.
- Menus: File, Edit, View, Apps, Go, Window and Help, from one list of commands with the same shortcuts everywhere. On macOS they are only in the menu bar at the top of the screen; on Linux and Windows Settings draws its own titlebar with the menus and the window buttons; on Android the full menu row sits at the top of every page.
- Linux: Settings, General, Use the desktop's titlebar gives Settings the desktop's titlebar with the menus in a row under it.
- Settings, Language model: OpenCode, OpenCode Go, Anthropic, OpenAI, xAI, Google, OpenRouter, Ollama, LM Studio or your own OpenAI-compatible address, with its model list and key.
- Assistant: off by default. Turned on, it opens apps, views and Settings sections for you through FormTray's own menu commands and says what it did.
- Settings, Agents: Claude Code, Codex, OpenCode, Grok Build, Cursor, Antigravity and Ollama start in a terminal in your home folder; missing ones are listed under Not found with how to install them. Window, Open Terminal opens a terminal. On Android the list is the providers, Ollama by its address, and the agents Termux reports.

### Improved

- Keys are kept in the system keychain, or in an encrypted file whose key lives apart from it when there is no keychain, and on Android in a file sealed by the Android Keystore. A key is sent only to its provider.
- An app installed by FormPortal into a custom apps folder is found even when FormPortal has no record of it.
- Settings resizes on Linux and Windows.

### Under the hood

- The engine is built for Android as `libformtray_android.so`; `setup/build_android` makes the APK.

## 0.20.0 · 2026-12-11

### Added

- Themes: Settings > Appearance offers the 26 Form family themes, six of them light, with FORM-DARK and AMOLED Black in true black. New people start on FORM-DARK with FormTray's accent, `#e08bd8`. People who used FormTray before keep their saved look (light or dark with the system) until they pick a theme, and can switch at any time.
- Accent colour in Settings > Appearance, used on switches and the selected category in Apps. Text and knobs on the accent turn black or white by contrast, so they stay readable.
- Interface size: Settings > General offers 75, 90, 100, 110, 125 and 150%, or any size from 50 to 200%. Ctrl or Cmd with `+`, `-` and `0` change it in the panel and Settings, and the menu bar menu has Interface Size with Zoom In, Zoom Out and Actual Size. The panels and Settings grow and shrink with it, and the size is applied before a window paints.
- Linux AppImage: FormTray adds itself to the applications menu, with its icons, the first time it starts. A notice says so and offers Remove, and Settings > General has "Add to the applications menu (AppImage)" to turn it off at any time. The deb and rpm keep their own entries.
- Settings > About opens with the FormTray icon, its name and "by nodemode.ai" above the version.

### Fixed

- Linux AppImage no longer crashes at start on Wayland desktops; it uses the system's Wayland libraries when present; FORMTRAY_BUNDLED_WAYLAND=1 keeps the AppImage's own copies; deb, rpm and Flatpak are not affected.
- A panel larger than the screen's work area (the Apps view at a large interface size) starts inside it instead of above the top edge.

### Not changed

- FormTray starts no agent programs and has no shared finder or dock, so the family's agent, Grok and Windows launch changes do not apply. Its development port stays 5610.
