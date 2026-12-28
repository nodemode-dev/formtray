# HASHOUT_LOG · shell · formtray

Living log of comment content and rationale for the Tauri shell. Source stays comment-free; read this first, then edit surgically.

Current build version: v0.22.2
Last updated: 2026-12-25 · v0.22.2, panels and Settings stay inside the screen (#within-screen), Open at Login follows the system (#login), a wrong name after --view is answered (#view-name); 2026-12-23 · v0.22.1, no browser menu on right-click inside an extension (#browser-menu); 2026-12-21 · v0.22.0, Settings is 900 by 640 (#settings-size); 2026-12-15 · v0.21.0, Settings built with its titlebar chosen before it paints, resizable on Linux and Windows, the engine command for providers, agents and the titlebar setting, the macOS global menu from the window's command list; 2026-12-11 · v0.20.0, the AppImage uses the system's Wayland libraries and writes its applications menu entry, the interface size (page zoom, panel and Settings sizes follow it, Interface Size in the tray menu); 2026-12-03 · v0.19.0, quit_app quits the app off the main thread without holding the engine lock; the notices command, and THIRD-PARTY-NOTICES.txt among the bundle resources; 2026-11-10 · v0.16.2 the poller picks up prefs.json and usage.json changed outside the app; 2026-11-09 · v0.16.0 open_demo and the Demos submenu, demo windows close for real; 2026-11-03 · v0.9.9 the bundle names the publisher and the licence; 2026-10-22 · no shell change; bundles are built by formcompiler, not this repository's desktop.yml

---

## Org-navi-map

```
src-tauri/
├── tauri.conf.json            two hidden windows (panel, prefs), withGlobalTauri, macOSPrivateApi, bundle
├── capabilities/default.json  core plus hide and drag for panel and prefs
├── icons/                     app icon set, tray.png (macOS template), tray_light.png and tray_dark.png
└── src/
    ├── main.rs                on Linux the system's Wayland libraries first, then formtray_shell::run
    ├── system_wayland.rs      AppImage: start again with the system's libwayland in LD_PRELOAD
    ├── lib.rs                 state, commands, show and place, hotkeys, tray menu and refresh, appicon scheme, run loop
    ├── browser_menu.rs        no browser menu on right-click inside an extension's frame
    ├── glass.rs               Liquid Glass, vibrancy, acrylic, css
    ├── keys.rs                is the Switcher's modifier still held
    └── theme.rs               taskbar light or dark, which tray image to use
```

## Table of contents

- [src/lib.rs](#lib)
- [src/glass.rs](#glass)
- [src/keys.rs](#keys)
- [src/theme.rs](#theme)
- [icons/](#icons)
- [tauri.conf.json](#conf)

---

## src/lib.rs {#lib}

- refers-to: src/reveal.rs, tauri.conf.json splash window, first_view, run, setup, capabilities/default.json, Cargo.toml objc2-app-kit features
- kind: rationale
- logged: v0.14.2 · 2026-11-07
- FormTray now opens with the same splash as formvis: a 360 x 200 transparent window (label splash, url splash.html, built hidden) holding the 16 px rounded card, the app icon, "Starting formtray" and the 2.6 s family-gradient bar. formtray has no main window, so the reveal differs from formvis in what it releases: the first launch no longer opens its default view 350 ms after setup; the panel page calls `app_ready` two frames after its first content is mounted (main.ts), and `reveal::show_main` waits until 2600 ms since `mark_launch`, runs `formtraySplashDone` so the bar completes in 220 ms, then runs `first_view` (the old handle_args(first = true), same default view) and destroys the splash in one main-thread step. Only the panel calls `app_ready`; Settings (prefs) does not. FALLBACK is 20 s from setup, so a panel page that never loads still gets its view. `REVEALED` makes all of it run once.
- The splash is destroyed, not closed, because this app's CloseRequested handler prevents close and hides the window. A launch with `--background` (open at login) shows no splash: `reveal::skip` marks the reveal done and destroys the window, and the old 350 ms start runs as before, so nothing pops up at login. No BUILD_VISIBLE, BACKGROUND or alpha-0 concealment: those guard formvis's main window, and the panel and Settings are already hidden, transparent and shown by `settle_view`. `round_splash` is formvis's: on macOS non-opaque, clear background, content layer radius 16 with masksToBounds, invalidateShadow, then show; elsewhere just show. objc2-app-kit gains NSWindow, NSView, NSColor, NSResponder and objc2-core-foundation. The splash page keeps its inline script, which Tauri hashes into the CSP at build; if it were blocked the bar would only stop at 92 percent before the window goes. `app_ready` needs no permission entry (build.rs has no app manifest); "splash" is listed in the capability windows as in formvis. Not compiled: cargo check was not run on this shared machine; the Rust was read against formvis's reveal.rs and main.rs.

- refers-to: show_menu_images, refresh_tray, build_tray, the poller thread, menu_icons::bytes, icons/menu
- kind: rationale
- logged: v0.13.0 · 2026-11-06
- macOS 27 hides menu item images unless each NSMenuItem has `preferredImageVisibility` set to Visible (raw NSInteger 1, macOS 27 only), and muda never sets it (electron/electron#54514, duckduckgo/apple-browsers#6816). `show_menu_images` runs after build_tray and after every `set_menu` in refresh_tray: it reads the status item through `with_inner_tray_icon`, walks the menu's `itemArray` and sends `setPreferredImageVisibility:` to each item that responds to it, so older macOS versions are untouched. It is a no-op off macOS and was not compiled here. The poller used to rebuild the menu only when its own `refresh_running` returned true, but the panel's snapshot polling usually refreshes running state first, so the menu never gained Open now. It now compares the ordered open ids on every tick and rebuilds when they differ, and still broadcasts to visible panels only when `refresh_running` reports a change. formcompiler is no longer an app here: it is gone from `menu_icons` and its two icons are deleted from `icons/menu`, because it is only the build and release pipeline and is never installed.

- refers-to: tray_menu, refresh_tray, build_tray, menu_icons::bytes, the poller thread
- kind: rationale
- logged: v0.12.0 · 2026-11-06
- The macOS menu bar icon broke because `icons/tray.png` was replaced by the colour app icon in e219727 while build_tray still draws it with `icon_as_template(true)`; the template PNGs were restored. build_tray and refresh_tray were checked: refresh_tray only calls `set_icon` off macOS, and nothing else sets the tray icon or a badge. The menu gains an "Open now" section (running, released, not hidden, ordered by `since`, each item using the existing `open-<id>` path), then the pinned apps not already listed, with separators only between non-empty sections. Items use the bundled pack icons in `icons/menu` (dark or light by the panel theme, rebuilt on ThemeChanged), falling back to the live bundle icon. The poller runs `refresh_running` always, not only while a panel is visible, every 1 s while a panel is visible and every 3 s otherwise. It rebuilds the menu on the main thread only when the ordered list of running, non-hidden app ids (the Open now section) changes, because `set_menu` can close an open macOS menu and a helper process count change must not trigger it; panel views are still notified on every running change. The "Open now" header is a disabled item with id `section-open` so it never matches the `open-` prefix. macOS arms not compiled here.

- refers-to: handle_args, RunEvent::Reopen
- kind: rationale
- logged: v0.9.9 · 2026-11-06
- Clicking the Dock icon, and any later launch while FormTray is already running, now opens the view the user last switched to (`Engine::last_view`, which falls back to the default view when the stored one is invalid). Both used a hard-coded "stack". The first launch still uses the default view preference. The tray menu's explicit view items and the `view-*` hotkeys name their view on purpose and are unchanged. The tray menu reads the engine snapshot, so it only lists the apps the engine exposes. Not compiled here: the Linux box lacks gdk-3.0.

- refers-to: show_view, panel_size, place
- kind: rationale
- logged: v0.4.0 · 2026-10-12
- The size comes from `panel_size`, not `outer_size`, because GTK reports 0 x 0 for a hidden window, which placed the first panel off-centre. Resizable is switched on just for `set_size`, because GTK ignores `set_size` on a non-resizable window. Under Xvfb with no window manager the Switcher still kept its configured width; macOS and Windows have not been checked.
- refers-to: on_window_event Focused(false)
- kind: warning-context
- Panels hide when they lose focus, except within 300 ms of being shown. Without that guard, a panel shown by a forwarded launch hid itself while focus settled.
- refers-to: on_window_event Focused(false), the 180 ms check
- kind: warning-context
- logged: v0.7.0 · 2026-10-20
- On X11 every global hotkey press activates a key grab, which sends the focused panel a focus-out and gives focus back on release. Hiding at once made each Alt+` tap hide and reopen the Switcher (the selection reset and jumped, traced as shown=None on every press), and any view hotkey pressed over a visible panel would blink it. The hide now waits 180 ms and happens only if the panel is still unfocused, and never while the Switcher's chord is held.
- refers-to: watch_switcher
- kind: rationale
- On macOS and Windows a thread polls the modifier every 25 ms while the Switcher is visible, and emits `switcher:commit` on release. On Linux the webview's keyup does it.
- refers-to: watch_switcher, keys::held (Linux)
- kind: rationale
- logged: v0.7.0 · 2026-10-20
- X11 now polls too, through XQueryPointer's modifier mask on its own short-lived display connection, because the release keyup did not reach the webview when the Switcher was opened by holding Alt+` (seen under Xvfb). The watch starts only when the modifier is held at that moment; it used to start whenever `held` was not None, so a Switcher opened from the menu, key 1 or a view hotkey committed at once on every OS. Wayland returns None and keeps the webview keyup fallback.
- refers-to: one panel window, show_view, settle_view, panel_size
- kind: rationale
- The five views share the `panel` window. Apps, Windows and Widgets are all 920 x 660, so switching among them only swaps panes and the panel stays where it is (including where it was dragged). When the size changes, or the panel is hidden, show_view sends `view:show` with `moving` and waits for the page's `settle` (200 ms fallback) before resizing, placing and showing. A visible GTK window only shrank when its min and max size hints were set to the new size; toggling resizable around set_size grew it but never shrank it.
- refers-to: raise (Linux)
- kind: warning-context
- tao 0.37's set_focus is dropped when called right after show (the window is not visible yet) and presents with timestamp 0, so openbox never gave the panel keyboard focus and the number keys, Esc and the search field did nothing until a click. raise presents on the GTK main thread with the X server time, then once more 120 ms later, after the window manager has mapped it; the first request alone was ignored. Other OSs keep set_focus.
- refers-to: tauri.conf.json window titles
- kind: rationale
- Both windows carry titles (FormTray, FormTray Settings); without them Linux and Windows show "Tauri App" in Alt+Tab and taskbars.
- refers-to: register_hotkeys
- kind: rationale
- `switcher-back` is the Switcher chord plus Shift, registered only when the chord has no Shift of its own.
- refers-to: set_hotkey, pause_hotkeys
- kind: rationale
- logged: v0.5.0 · 2026-10-12
- While Settings is recording a chord every global hotkey is unregistered. Otherwise pressing an existing chord would show a view instead of being recorded. Both commands end in a full re-registration.
- refers-to: run ExitRequested
- kind: rationale
- Exits that do not come from Quit are prevented, so FormTray idles in the menu bar.
- refers-to: setup handle_args delay
- kind: rationale
- The first view is shown 350 ms after setup so the webviews have loaded and are listening for `view:shown`.

## src/glass.rs {#glass}

- refers-to: apply (macOS)
- kind: rationale
- logged: v0.4.0 · 2026-10-12
- window-vibrancy 0.8.1 `apply_liquid_glass` moves the window's primary content view (the webview) into the NSGlassEffectView's contentView. It returns UnsupportedPlatformVersion before macOS 26, and then HudWindow vibrancy is used instead. Not yet run on a Mac.

## src/keys.rs {#keys}

- refers-to: held
- kind: rationale
- logged: v0.4.0 · 2026-10-12
- `NSEvent::modifierFlags_class()` takes no MainThreadMarker in objc2-app-kit 0.3.2, so it is safe to call from the polling thread. Shift is treated as held, so Shift+Tab backwards does not commit early.

## icons/ {#icons}

- refers-to: icons/icon.icns, icon.ico, icon.png, 32x32.png, 128x128.png, 128x128@2x.png; ../assets/formtray_icon.png, formtray_icon_macos.png; ../assets/icon_src/
- kind: rationale
- logged: v0.6.0 · 2026-10-20
- The nine flat squares were the one family icon outside the redrawn construction (FormDeck's fanned deck, formpdf's signed page, FormSurface's painted cube, FormDesign's spread). The new mark is a dock: the real sibling icons in a cover-flow arc on a frosted glass plate, formvis facing front in the centre, formpdf and FormDeck turned inward beside it, FormDesign and a "more apps" tile at the ends, with reflections and a family-gradient glow under the glass. Same tile, bloom, rim and drop shadow; the macOS .icns uses the 824 px tile inside a 1024 canvas with a 100 px margin, .ico and PNGs stay full bleed. Sizes 64 px and below show three icons. It is rendered in Chromium with CSS 3D (perspective, rotateY, box-reflect), because the turned cards need real perspective; a flat drawing of rows of gradient squares read as a bar chart. The reflection keeps only each icon's bottom edge, since a longer one mirrored the formvis roller handle as a blob under the centre. The formvis picture is the launcher's 256 px copy cropped to its tile, so a larger formvis master would sharpen the centre at 1024.

- refers-to: icons/tray.png, lib.rs TrayIconBuilder icon_as_template(true)
- kind: rationale
- logged: v0.6.0 · 2026-10-20
- tray.png is tray-v2 as a template image: pure black, with the reference greys turned into alpha (front faces lightest, back rows and side faces near solid), so macOS draws it dark or light with the menu bar. The greys are painted opaque in layer order first and converted per pixel afterwards; drawing each shape with its own alpha let overlapping rows add up into solid blobs. It is 190 x 44 px because tray-v2 is wide, so the status item is wide too. assets/icon_src/tray_template.svg is the vector source.

- refers-to: lib.rs tray_png, icon_as_template(cfg!(target_os = "macos"))
- kind: rationale
- logged: v0.6.0 · 2026-10-20
- Only the macOS menu bar takes the wide black template. Windows' notification area and the Linux appindicator draw tray icons square, so the 190 x 44 template came out squashed, and black on a dark taskbar is close to invisible. They get icons/32x32.png, the redesigned app icon's three-tile small size, in full colour and not as a template.

- refers-to: ../build_app, the Linux package report
- kind: warning-context
- logged: v0.6.0 · 2026-10-20
- Tauri leaves earlier bundles in target/release/bundle, so the report only names packages of the kinds just asked for and of the version in tauri.conf.json. Before that, a `--bundles deb,rpm` run listed a stale AppImage from an earlier version.

- refers-to: icons/tray.png, tray_light.png, tray_dark.png; ../assets/icon_src/tray_grid.svg; theme.rs tray_png
- kind: rationale
- logged: v0.9.0 · 2026-10-22
- Replaces the two v0.6.0 tray entries above. The owner's 3x3 grid (`tray_grid.svg`, kept as supplied) is the menu bar icon on every OS. macOS: a 36 x 36 px black template with each cell's opacity (1.0, and 0.67 for the three faded cells) as alpha, the glyph 32 px so it reads as 16 pt inside the 18 pt height tray-icon 0.25.1 fixes for status items; the status item is now square, not wide. Windows and Linux: 32 x 32 px, the glyph 30 px, white on a dark taskbar and black on a light one. Rendered with Pillow at 16x and scaled down, from the SVG's own rect geometry. `tray_template.svg` (tray-v2) is no longer used.

- refers-to: icons/icon.icns, icon.ico, icon.png, 32x32.png, 128x128.png, 128x128@2x.png; ../assets/formtray_icon.png, formtray_icon_macos.png
- kind: rationale
- logged: v0.9.0 · 2026-10-22
- Replaces the v0.6.0 dock art with the owner's new `formtray_icon_macos.png` (1024 px, from form-icons.zip), on the owner's word. The icns carries PNG payloads from 16 to 1024 px; the ico holds 16 to 256 px. The zip has only the macOS version, so `formtray_icon.png` and the Windows and Linux sizes use it too, with its transparent margin, instead of a full-bleed variant. `assets/icon_src/` (render.mjs, scene.py, sources/) built the old art and no longer matches the shipped icon.

## src/theme.rs {#theme}

- refers-to: taskbar_dark
- kind: warning-context
- logged: v0.9.0 · 2026-10-22
- Windows reads `SystemUsesLightTheme` under HKCU `...\Themes\Personalize`, the shell (taskbar) setting, not `AppsUseLightTheme`, the one the webview's theme follows. The key name comes from community answers, not a Microsoft reference page; confirm on a device. Linux asks GNOME's `color-scheme` through gsettings and treats anything but `prefer-light` (including no gsettings, KDE and others) as a dark panel, since most Linux panels are dark. macOS uses the template, so the answer is unused there.

## src/lib.rs · tray and appicon {#lib-tray}

- refers-to: tray_menu, refresh_tray
- kind: rationale
- logged: v0.9.0 · 2026-10-22
- The menu starts with the pinned apps that are installed and not hidden, each an IconMenuItem with the app's live name and its 36 px cached icon (no icon when the app only has an SVG or none). It is rebuilt with `set_menu` after a rescan (menu or command), after Settings saves prefs (pins change there), and the Windows and Linux tray image is swapped when the panel's theme changes. tray-icon's `set_icon` drops template mode, so the macOS icon is never swapped at runtime. Open at Login now flips the saved pref rather than reading the menu item, because the item is recreated with each rebuild.
- refers-to: icon_response, register_uri_scheme_protocol("appicon")
- kind: rationale
- Serves only files directly inside the engine's icon cache: the name must be letters, digits, `-`, `_` and `.` with no `..`, so no other path can be read. Responses are cacheable for a year because a changed icon gets a new file name. The webview reaches it as `appicon://localhost/<file>` on macOS and Linux and `http://appicon.localhost/<file>` on Windows (Tauri's custom-scheme origins); both are in the CSP `img-src`.

- refers-to: ../frontend/public/apps/formdeck.png, formpdf.png, formdesign.png
- kind: rationale
- logged: v0.6.0 · 2026-10-20
- The launcher's copies of the redrawn siblings are replaced with their new full-bleed icons at the same 256 px, so the views do not show the old marks next to the new ones.

## tauri.conf.json {#conf}

### tauri.conf.json, ../Cargo.toml · publisher, copyright, license, licenseFile, authors
- refers-to: src-tauri/tauri.conf.json :: bundle.publisher, bundle.copyright, bundle.license, bundle.licenseFile; Cargo.toml :: workspace.package.authors
- kind: decision
- logged: v0.9.9 · 2026-11-03

The launch punch list (2026-11-03): the About of a downloaded app says NodeAgentc, Inc., not nodemode-ai, and lists the licence. The bundle's copyright was "nodemode-ai, Apache-2.0"; it is now "Copyright 2026 NodeAgentc, Inc. Apache-2.0" as in formMCP and formskills, with `publisher`, `license` and `licenseFile` (`../LICENSE` from `src-tauri`) beside it. The macOS About panel reads the copyright, Tauri's default About metadata takes its authors from `bundle.publisher`, tauri-build writes `CompanyName` from it into the Windows version resource, and the workspace `authors` (the company now) is the .deb's Maintainer. Checked here: the JSON parses; no build was run.

## src/extensions.rs · the extension host 2026-11-07 {#extensions}

- refers-to: src/extensions.rs :: respond, split, decode, base; lib.rs :: register_uri_scheme_protocol("formext"); tauri.conf.json :: security.csp frame-src
- kind: decision
- logged: v0.15.0 · 2026-11-07
- formtray has no HTTP server, so extension files are served by the Tauri custom protocol the contract names: `formext://{id}/{version}/{path}` on macOS and Linux, `http://formext.localhost/{id}/{version}/{path}` on Windows (Tauri's custom-scheme form there); a request to `formext://localhost/{id}/...` is read the same way. The path is percent-decoded, then `formtray_core::extensions::file_for` decides; every answer, 404s included, carries nosniff, no-store, CORP cross-origin and ACAO `*`, and HTML gets the contract CSP with BASE set to the extension's own absolute prefix (`csp_for` takes the formext:// or http:// prefix as the source). Only GET and HEAD are served. The window's CSP gains `frame-src formext: http://formext.localhost`. The resolved list is cached against `stamp` (enabled.json and dev.json modification times) so a file request does not read every manifest.
- refers-to: src/extensions.rs :: poll, reload, current; lib.rs :: the poller thread
- kind: rationale
- The existing poller (1 s while a panel or Settings is visible, 3 s otherwise) calls `poll`: a stamp change re-resolves, rebuilds the tray menu on the main thread and emits `ext:changed` with the new listing only when the public rows differ; it also takes CLI requests from the mailbox and emits them to the panel as `ext:request`. The window also polls `extensions_stamp` every 2 s while focused, as the contract asks.
- refers-to: src/extensions.rs :: submenu, on_menu; lib.rs :: tray_menu, build_tray on_menu_event
- kind: decision
- formtray has no menu bar, so the contract's Extensions menu is a submenu of the tray menu, after the views: one `Name: Title` item per command of a ready extension (`ext-cmd:<id>:<command>`, both ids are `[a-z0-9-]` so the colon is safe), a separator, Extensions Panel, Reload Extensions, Manage in FormPortal (`formai://extensions?product=formtray` through `open`, `cmd /C start` or `xdg-open`). A command item and Extensions Panel first show the panel at the last view (reason `switch`, so a visible panel is not toggled away), then emit `ext:run` or `ext:sheet` to it, because consent, toasts and panels live in the panel window.
- Not compiled: this machine has no GTK, so `cargo check -p formtray` was not run; the Tauri calls (`register_uri_scheme_protocol`, `UriSchemeContext::app_handle`, `Submenu::with_id_and_items`) were read against tauri 2.12.5's source in the cargo registry. WebKit and WebView2 behaviour for module scripts and CORS from a sandboxed frame on a custom scheme is unverified on a device.

## In-app demos {#demos}

- refers-to: src/lib.rs :: DEMOS, DEMO_WINDOW, open_demo_window, open_demo, tray_menu (Demos submenu), on_menu_event `demo:`
- kind: decision
- logged: v0.16.0 · 2026-11-09
- The tray menu is formtray's only menu, so the demos are a Demos submenu after Extensions (`demo:overview`, `demo:switcher`, `demo:widgets`), and Settings has a Demos section that calls `open_demo {id}`. Both run `open_demo_window`: an unknown id is refused, the panel is hidden, and the demo opens in a normal decorated, resizable window `demo-{id}` (1280 by 800, at least 960 by 640) titled "FormTray demo: ..." on `demos/{id}.html` from the bundle (frontend HASHOUT_LOG). A second request shows and raises the open window. The command is async because creating a window from a synchronous command can deadlock on Windows.
- refers-to: capabilities/default.json, run :: CloseRequested
- kind: rationale
- The demo windows are not listed in the capability, so their pages get no command, and their own bridge never calls Tauri: a demo cannot launch, quit or change anything real. Panel, prefs and splash still hide on close; a `demo-*` window really closes, so the next open starts the demo fresh. Closing the last demo window does not quit FormTray (`ExitRequested` without a code is prevented).

## Settings changed outside the app 2026-11-10 {#reload}

- refers-to: src/lib.rs :: the poller thread (reload_changed, then register_hotkeys, broadcast, refresh_tray on the main thread)
- kind: fix
- logged: v0.16.2 · 2026-11-10
- The shell keeps one Engine for its whole life and never re-read prefs.json or usage.json, so `formtray-cli hotkey ...` (or a hand edit) did nothing in the running app and was then overwritten by the app's next save (every widget drag or setting toggle), and CLI opens were lost from Recent and the Switcher order. Each poller tick (1 s with a panel or Settings visible, 3 s otherwise) now calls the engine's `reload_changed` (core HASHOUT_LOG, #reload); when it reports a change, the hotkeys are registered again, the state is broadcast and the tray menu rebuilt on the main thread. Not compiled here (the shell needs WebKit); the code follows the poller's existing `run_on_main_thread` refresh. Not run in the app.

## Linux AppImage on Wayland 2026-12-11 {#wayland}

- refers-to: src/system_wayland.rs, src/main.rs :: main
- kind: fix
- logged: v0.20.0 · 2026-12-11
- The AppImage carries the build machine's libwayland-client, -cursor, -egl and -server, and on a newer system Mesa's EGL driver needs the newer libwayland-client, so WebKitGTK stopped at start with "Could not create default EGL display: EGL_BAD_PARAMETER". `system_wayland.rs` is the family file from FormVis 2.10.1 with the names changed: when APPDIR is set and the AppImage carries one of the four libraries, the program starts itself once more with the system's copies in LD_PRELOAD (the loader reads it only at start), and the web view's processes inherit it. `FORMTRAY_BUNDLED_WAYLAND=1` keeps the AppImage's own copies. It is called first in `main()`, before `formtray_shell::run` and so before `reveal::mark_launch`, because the restart replaces the process. The module lives in the binary crate (main.rs), not the library, as nothing else calls it. deb, rpm and Flatpak have no APPDIR and are not affected. Not run on a real Wayland desktop here; `cargo check -p formtray` compiles it on Linux.

## Applications menu entry (AppImage) 2026-12-11 {#menu-entry}

- refers-to: src/desktop_entry.rs, src/lib.rs :: DESKTOP, setup, desktop_entry_status, desktop_entry_set
- kind: decision
- logged: v0.20.0 · 2026-12-11
- `desktop_entry.rs` is the family file as it is. On Linux, setup manages `DesktopEntry` and runs `desktop_entry::sync` with `DESKTOP` (id `ai.nodemode.formtray`, the bundle identifier, so the icon name matches what the deb and rpm install; name FormTray; comment "One dock icon for every Form app", the catalogue summary; category Utility). It runs in setup, after main() has already done the Wayland restart. With no APPIMAGE it does nothing, so the deb and rpm keep their own entries. `desktop_entry_status` and `desktop_entry_set {on}` are Linux commands; elsewhere two stand-ins answer `{ outcome: none, appimage: false, enabled: false, path: "" }`. No capability entry is needed: build.rs has no app manifest, so the app's own commands are allowed as before. Not run from a real AppImage here.

## Interface size 2026-12-11 {#ui-scale}

- refers-to: src/ui_scale.rs, src/lib.rs :: on_page_load, invoke_handler (ui_scale_get, ui_scale_set), panel_size, fix_size, settle_view, open_prefs, place; capabilities/default.json
- kind: decision
- logged: v0.20.0 · 2026-12-11
- `ui_scale.rs` is the family file as it is: the scale is the web view's own page zoom (sharp text, the monitor's scaling still applies on top), saved as `ui-scale.json` in the config folder and set on every web view as its page loads, so a window never paints at the wrong size first. `on_page_load` applies it to every page except the splash, whose 360 x 200 card is drawn for one size and lives 2.6 s.
- FormTray's panels are fixed-size windows (`resizable: false`, sized by `panel_size` per view), so a zoom alone would cut the views at 110% and over and leave empty glass under 100%. `panel_size` now multiplies the view's size by the saved scale, so the window grows with its content; `settle_view` already resizes when the wanted size differs from the last one, so a new scale takes effect at the next show (the window asks to be shown again after a change, frontend HASHOUT_LOG #ui-scale). The resize lines of `settle_view` became `fix_size` so `open_prefs` can size Settings the same way (640 x 600 times the scale) each time it opens. `place` keeps a panel's left and top edge inside the work area, because a 150% Apps panel (1380 x 990) is taller than a 1080-line screen's work area and used to start above it.
- `core:webview:allow-set-webview-zoom` is listed for the three windows as the family asks; the shell sets the zoom from Rust, which needs no permission, and the two commands are the app's own (build.rs has no app manifest). Not run in a desktop build here.
- refers-to: src/lib.rs :: tray_menu (Interface Size submenu), build_tray on_menu_event zoom-in, zoom-out, zoom-reset, refit
- kind: decision
- logged: v0.20.0 · 2026-12-11
- The tray menu is FormTray's only menu, so Zoom In, Zoom Out and Actual Size are an Interface Size submenu after Demos (the family puts them in a View menu). They step the saved scale by 0.1 (rounded to hundredths, clamped by `ui_scale_set`) or set 1, then `refit` sizes a visible Settings window again and tells it to re-read the value (`view:shown`), and shows the panel's current view again so `settle_view` resizes it. The menu items carry no accelerator: tray menu accelerators are not global, and the windows handle Ctrl or Cmd with `+`, `-` and `0` themselves.

## Settings' titlebar, built before it paints 2026-12-15 {#settings-window}

- refers-to: src/settings_window.rs :: build, fit; src/lib.rs :: rebuild_prefs, engine (titlebar_set); capabilities/default.json; tauri.conf.json
- kind: decision
- logged: v0.21.0 · 2026-12-15
- Settings is no longer in tauri.conf.json; `settings_window::build` makes it at start with `decorations` from the saved setting and an initialization script that sets `__FORMTRAY_CHROME__` (os, own, desktop), which boot.js reads before the first paint. Linux with Use the desktop's titlebar gets `decorations: true` and no glass; Linux without it and Windows get `decorations: false`, transparency and the own titlebar; macOS keeps its traffic lights and draws no menus.
- A change to the setting saves it, destroys Settings and builds it again, because decorations chosen after load flash and do not move the menus; `rebuild_prefs` waits for the old window to be gone before it builds the new one.
- Settings resizes on Linux and Windows (smallest 520 x 420 at 100%); macOS keeps its fixed size. The window permissions gain minimise, toggle maximise and is-maximised for the titlebar buttons.

## Settings is 900 by 640 2026-12-21 {#settings-size}

- refers-to: src/settings_window.rs :: SIZE, SMALLEST
- kind: decision
- logged: v0.22.0 · 2026-12-21
- Settings has a rail of tabs beside its sections (frontend HASHOUT_LOG #prefs-rail), so it opens at 900 x 640 times the scale instead of 640 x 600, and its smallest size on Linux and Windows is 560 x 420.

## Windows stay inside the screen 2026-12-25 {#within-screen}

- refers-to: src/lib.rs :: cursor_monitor, within, within_screen, panel_size
- kind: fix
- logged: v0.22.2 · 2026-12-25
- A panel's size is its design size times the interface size, but never more than the work area less 10 px on each side, which is also the gap `place` keeps under the Stack. The panels cannot be resized by hand, so anything past the edge was out of reach. Inside a smaller panel the lists scroll and the Switcher shrinks its icons (frontend HASHOUT_LOG #switcher-fit). The floor of 320 x 180 only guards against a monitor that reports no size.
- refers-to: src/settings_window.rs :: fit, settle, TITLEBAR; src/lib.rs :: open_prefs
- kind: fix
- logged: v0.22.2 · 2026-12-25
- Settings follows the same limit on the monitor it is on, and so does its smallest size, or a small screen could not hold it at 200%. With the desktop's titlebar 48 px are kept for the bar, because the size set is the inside of the window.
- `settle` places Settings from the size it was just given instead of calling `center()`: on Linux a hidden window does not know its size yet, so `center()` put it down and to the right, partly off a 1366 x 768 screen even at 100%. An open Settings that grows with the interface size is moved only as far as needed.
- refers-to: tauri.conf.json :: the panel window's `resizable`
- kind: warning-context
- logged: v0.22.2 · 2026-12-25
- The panel is declared resizable though no one can resize it: `fix_size` sets its smallest and largest size to the wanted one before each show. Declared `resizable: false`, tao puts that back at the first configure event on Linux, and GTK keeps such a window at least as large as its declared 920 x 660, so a Switcher or Stack shown first after the start was that large and hung off the screen. This is the kept width the first entry of this log's `show_view, panel_size, place` saw under Xvfb.

## Open at Login shows the system's answer 2026-12-25 {#login}

- refers-to: src/lib.rs :: read_login, login_program, set_login, save_prefs, open_prefs, setup
- kind: decision
- logged: v0.22.2 · 2026-12-25
- The tick and the switch came from prefs.json, so they stayed on after the login item was removed or could not be written. The login item is now read at start and when Settings opens, and the preference follows it. FormTray never writes an item back that someone removed: removing it in the system's own settings is an answer too.
- On macOS and Linux an item whose program no longer exists is written again for the running app, since that is what moving the app leaves behind. One that points at another copy that is still there is left alone, or two copies would take it from each other at every start. Windows keeps the item in the registry and its path is not read here.
- `save_prefs` sets the login item first and the preferences after. When the item fails, the rest of the change is still saved with the old choice, and the message says why; when the file fails, the item goes back.

## A wrong name after --view 2026-12-25 {#view-name}

- refers-to: src/lib.rs :: unknown_view, handle_args, run
- kind: fix
- logged: v0.22.2 · 2026-12-25
- On Wayland the views are bound to keys as `formtray --view <name>`, so a typing mistake was a key that did nothing. The five names now go to the terminal and to the window's own message, and FormTray opens the view it would have opened without `--view`. The terminal line is printed at the top of `run`, before the single instance plugin hands the arguments to the running FormTray and ends this process.

## No browser menu inside an extension 2026-12-23 {#browser-menu}

- refers-to: src/browser_menu.rs :: FRAMES; src/lib.rs :: run, the `browser-menu` plugin
- kind: fix
- logged: v0.22.1 · 2026-12-23
- An extension's panel is a sandboxed frame that the page cannot reach, so `browser-menu.ts` (frontend HASHOUT_LOG #browser-menu) does nothing there. `browser_menu.rs` is the family file as it is, byte for byte: the same rule as a script for every frame of the window, which does nothing in the window's own page.
- The script hangs on a plugin and not on a window builder, because the panel, the only window that shows extensions, is made from tauri.conf.json and has no builder here. Tauri adds a plugin's script to every window it makes, those from the config file too. The plugin has no commands, so it needs no permission entry, and the extension's sandbox is as it was.
- A frame that may run no scripts keeps the browser's menu; FormTray's extension frames always may.

## the macOS global menu 2026-12-15 {#app-menu}

- refers-to: src/app_menu.rs :: build, app_menu, on_menu; src/lib.rs :: on_menu_event
- kind: decision
- logged: v0.21.0 · 2026-12-15
- `app_menu` takes the window's command list and, on macOS only, sets it as the app's menu: FormTray's own menu (About, Settings, Hide, Hide Others, Show All, Quit), then File, Edit, View, Apps, Go, Window and Help. Edit's items and Minimise and Zoom are the system's own, so text fields and windows behave as macOS expects. On Linux and Windows the command does nothing; their menus are in the window.
- Item ids are `cmd:<command id>`, which no tray item uses. Settings and Quit act in Rust (Settings stays enabled though Settings sends it disabled for itself); every other item is sent to Settings as `menu:command` and runs from the list there. Not run on a Mac here; `cargo check -p formtray` on Linux compiles it.
