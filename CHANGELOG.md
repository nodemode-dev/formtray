# Changelog

FormTray's releases. Earlier versions are recorded in the HASHOUT logs (`core`, `frontend`, `src-tauri`, `demo`, `demos/*`).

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
