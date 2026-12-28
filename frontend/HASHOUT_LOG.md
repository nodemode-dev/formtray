# HASHOUT_LOG · frontend · formtray

Living log of comment content and rationale for the interface. Source stays comment-free; read this first, then edit surgically.

Current build version: v0.22.2
Last updated: 2026-12-25 · v0.22.2, the Switcher and the Apps grid fit a smaller panel (#switcher-fit), the login switch takes the shell's answer (#login-switch); 2026-12-23 · v0.22.1, no browser menu on right-click (#browser-menu); 2026-12-21 · v0.22.0, Settings in two panels and the family's menus (#prefs-rail); 2026-12-17 · after v0.21.0, Vite 8.3.8 for GHSA-p4f5-76q4-ffq7 (#vite-pin), no version change; 2026-12-15 · v0.21.0, one command list for the menus, shortcuts and assistant, the own titlebar and menu row decided by boot.js before the first paint, the macOS global menu from the list, Settings' Language model, Agents and Assistant, the Android host; 2026-12-11 · v0.20.0, the 26 family themes and the accent (Settings > Appearance), the interface size (Settings, Ctrl or Cmd with + - 0), the applications menu notice and switch for the AppImage, the About header; 2026-12-03 · v0.19.0, an extension that runs app.quit asks the person first (Not Now fails with -32002) and asks one quit question at a time (-32004); the `apps` permission for the action commands of app.run; Settings > About shows the third-party notices (views/notices.ts); 2026-11-10 · v0.16.2 the Switcher works again after a failed open; leaving Settings ends a hotkey recording and restores the hotkeys; 2026-11-09 · v0.16.0 the Demos section in Settings and the demo pages in the bundle (vite-demos.ts); 2026-11-03 · v0.9.9 Copyright 2026 NodeAgentc, Inc. and the licence in Settings, About; 2026-10-24 · by nodemode.ai in Settings, About; 2026-10-23 · Preferences' About line says Glass for the macOS 26 material; before it, checks only in the repository, releases through formcompiler, formsculpt fallback icon

---

## Org-navi-map

```
frontend/
├── index.html                 one panel root and the toast
├── vite.config.ts             port 5610, host false, fs allows core/data for preview
├── public/apps/               fallback app icons, 256 px webp, named by family id
└── src/
    ├── main.ts                one pane per view in the panel (prefs alone), activate, the move handshake, keys, events
    ├── bridge.ts              types, invoke and listen, browser preview data
    ├── ui.ts                  el, appIcon, appName, iconSrc, syncIdentity, viewBar, time words, chord words
    ├── icons.ts               inline currentColor svg
    ├── browser-menu.ts        no browser menu on right-click, except where text is typed
    ├── styles/                tokens.css, layers.css, app.css
    └── views/                 switcher, stack, apps, windows, widgets, prefs, types
```

## Table of contents

- [src/main.ts](#main)
- [src/bridge.ts](#bridge)
- [src/ui.ts](#ui)
- [src/views](#views)
- [src/styles/app.css](#css)

---

## src/main.ts {#main}

- refers-to: start (last lines), public/splash.html, public/favicon.png
- kind: rationale
- logged: v0.14.2 · 2026-11-07
- When the panel is native, start() ends by calling `app_ready` once through afterPaint (two frames, 60 ms timer as the fallback because a hidden webview may not run animation frames), after `is-ready` is set and every view is mounted. The shell holds the splash until then and for at least 2.6 s. Settings does not call it. `public/splash.html` is formvis's card with the app name, `favicon.png` (the 256 px app icon from assets/app-icon) and the done hook `formtraySplashDone`; the commented SVG in the reference is not copied.

- refers-to: panes, activate
- kind: rationale
- logged: v0.7.0 · 2026-10-20
- All five views live in one window (`panel`) as sibling panes mounted once at load; Settings keeps its own window with one module. Switching hides one pane and shows another, sets `data-view` on html, and calls `shown`. Before this each view was its own window, and a switch hid one window and mapped another: under Xvfb with openbox and xcompmgr the recording showed a black or empty frame between them, the panel jumping to a new size and place, and the new window never getting keyboard focus, so the next number key went nowhere.
- refers-to: view:show moving, afterPaint, settle, view:placed
- kind: rationale
- When the shell must resize, move or show the window, the event carries `moving`: html gets `is-moving` (panel hidden), the pane swaps, and only after a paint does the page call `settle`, which resizes, places and shows. `view:placed` is followed by two paints before `is-moving` is removed. Without it the recording showed the old view clipped to the new size, the panel moving before resizing, and a white strip. `afterPaint` races two rAFs against a 60 ms timer because a hidden WebKitGTK window may not run rAF; the shell settles on its own after 200 ms in case the call never comes.
- refers-to: current_view on start
- kind: warning-context
- The launch `view:show` can arrive before the listeners are registered, so the page asks the shell which view it is showing once the listeners exist.
- refers-to: holding, keyup
- kind: rationale
- The webview keyup commit is now only a fallback for Wayland, and only when the Switcher was opened by holding its chord. Before, tapping Alt in a Switcher opened from the menu or key 1 opened an app. On X11 the shell polls the modifier instead (src-tauri keys.rs).

## src/bridge.ts {#bridge}

- refers-to: previewSnapshot
- kind: rationale
- logged: v0.4.0 · 2026-10-12
- Without `window.__TAURI__` the page uses preview data built from core/data/apps.json, so the views can be developed and checked in a browser. It is loaded by dynamic import, so the app bundle only carries it as a separate chunk.

## src/views {#views}

### src/views/prefs.ts · NodeAgentc, Inc. and the licence under the About line
- refers-to: src/views/prefs.ts :: credit, section("About", ...)
- kind: decision
- logged: v0.9.9 · 2026-11-03

The launch punch list (2026-11-03): the About of a downloaded app says NodeAgentc, Inc., not nodemode-ai, and lists the licence. The credit paragraph under the About line now reads "Copyright 2026 NodeAgentc, Inc. Apache License 2.0; the LICENSE file is beside the app." (still `translate = false`, still built once in mount()). It is text, not a link: the bridge has no command that opens an address, and a plain anchor opens nothing in the window.

### src/views/prefs.ts · by nodemode.ai under the About line
- refers-to: src/views/prefs.ts :: credit, section("About", ...)
- kind: decision
- logged: v0.9.4 · 2026-10-24

Owner decision of 2026-10-23 for the form family: an app's About carries "by nodemode.ai". Settings' About section already holds the version line, so the credit is a second `pf-hint` paragraph under it, built once in mount() with the other nodes and never touched by update(), and marked `translate = false`. Checked in the preview build in Chromium at 4x CPU and a slow network: the line shows above the FormPortal button, CLS 0, no page error.

### src/views/prefs.ts · the About line's material name
- refers-to: src/views/prefs.ts :: the about text built from info.glass
- kind: rationale
- logged: v0.9.2 · 2026-10-23

The owner's approved rename table (2026-10-23) uses FormTray's own word for Apple's macOS 26 material: the About line says "Glass" where it said "Liquid Glass". The value `info.glass === "liquid"` from the shell is unchanged; "macOS vibrancy", "Windows acrylic" and "solid panels" stay.

- refers-to: every view, update()
- kind: rationale
- logged: v0.4.0 · 2026-10-12
- Nodes are keyed by app id and built once. update() only toggles classes and text, and build() only moves or removes existing nodes (law two).
- refers-to: switcher.ts shown()
- kind: rationale
- The order is computed when the Switcher is shown and not on state updates, so a running-state change never reshuffles the strip mid-cycle. A hotkey launch starts on the second app, as Cmd+Tab does.
- refers-to: switcher.ts commit; main.ts :: ctx.open; views/types.ts :: Ctx.open
- kind: fix
- logged: v0.16.2 · 2026-11-10
- After a failed open the Switcher stayed dead: `commit` set `committed` before `ctx.open` and only `shown()` cleared it, so with the panel still open (a toast says the app is not installed) every later Enter, click or modifier release did nothing. Trigger: no Form app installed (the strip falls back to not-installed apps), or any launch that fails. The app's `ctx.open` now returns a promise that resolves true, or false after the toast when `open_app` fails, and `commit` clears `committed` on false so another pick works. `Ctx.open` is typed `void | Promise<boolean>` so the three demo stages, whose `open` returns nothing, stay valid unchanged; every other caller still ignores the result. Checked: `tsc --noEmit` for frontend, demo, demos/switcher and demos/widgets passes; not run in the app or the preview.
- refers-to: windows.ts quit
- kind: rationale
- Quit needs two clicks within 3 s; the button turns red when armed.
- refers-to: widgets.ts
- kind: todo
- logged: v0.5.0 · 2026-10-12
- There are app, group and updates tiles. Recent-files and quick-action tiles still need the apps to expose recents and a new-project entry point (see DEV_PLAN Phase 6).
- refers-to: widgets.ts tiles map
- kind: rationale
- An app tile is keyed by its app id, a group by `group-<base36 time>` and the updates tile by `updates`; `order()` reads the keys back from `data-id` in DOM order. Changing a group rebuilds only that tile's mini-icon row, and opening a group fills only the pop-over list.
- refers-to: prefs.ts renderKeys
- kind: rationale
- The hotkey list is rebuilt only when a signature of the effective hotkeys, the overrides, the registration issues and the capture state changes. Before v0.5.0 it was rebuilt on every state broadcast, which happens once a second while Settings is open.
- refers-to: prefs.ts onCapture
- kind: rationale
- It listens in the capture phase and stops propagation, so the shared keys in main.ts (1 to 5, Esc) do not act while a chord is being recorded. The chord is built from `e.code`, so Option on macOS does not turn the letter into a symbol.
- refers-to: prefs.ts :: mount (close button, window blur), shown, finishCapture
- kind: fix
- logged: v0.16.2 · 2026-11-10
- Leaving Settings while a hotkey was being recorded left every global hotkey unregistered: `capture` calls `pause_hotkeys(true)`, and only Escape or a finished chord called `finishCapture`. Trigger: click a hotkey button, then close Settings with its X, click another app, or close it from the taskbar. The Switcher, summon and view hotkeys stayed dead until a restart, and `capturing` stayed set, so a later key press in Settings was saved as that action's chord. Now the close button, a window `blur` and `shown()` each end a capture in progress through `finishCapture` (which re-registers the hotkeys and redraws the list). Checked: `tsc --noEmit` passes; not run in the app (no WebKit on the build host).
- refers-to: widgets.ts wireReorder, reposition, shift, .wg-ph, .wg-hint, .wg-board
- kind: removed-code
- logged: v0.13.0 · 2026-11-06
- The owner could not reorder widgets in v0.12.0. HTML5 drag and drop (draggable, dragstart, dragover) is fragile in the macOS WKWebView and was replaced by pointer events. In edit mode, a press that moves more than 4 px lifts the tile: it follows the pointer by transform while a `.wg-ph` placeholder with the same grid span keeps its slot. The placeholder moves by insertBefore using a 2D reading-order test, with hysteresis (8 px or leaving the tile) so dense-grid reflow cannot make it flip-flop. The board autoscrolls within 40 px of its edges. The drop saves once, only if the order changed. Escape, pointercancel, lost capture or leaving edit mode restore the order. Alt+Arrow moves a focused tile, except during a drag. The dragged tile sits on `--z-drag` above the tool pills. The edit hint moved into the fixed-height header, so view mode no longer keeps an empty band above the board. The board has padding on every side, larger at the bottom.

## src/ui.ts {#ui}

- refers-to: iconSrc, appIcon, iconImg
- kind: rationale
- logged: v0.9.0 · 2026-10-22
- An installed app's own icon (`live_icon`, from the engine's cache through the appicon scheme) comes first, the bundled `/apps/<icon>` second, initials last. If the live image fails to load it falls back to the bundled file, then to initials, inside the same fixed-size box, so nothing moves. In the browser preview a `live_icon` is read from `/apps/`, which lets the swap be exercised without the shell.
- refers-to: appName, syncIdentity, data-icon-app, data-name-app
- kind: rationale
- Law two. Views build their cells once, so a new name or icon after Find Apps Again is patched, not rebuilt: syncIdentity keeps the last src and name per app, changes the text of `[data-name-app]` nodes, and swaps the `src` of `[data-icon-app]` images only after the new image has decoded off-screen, so the old icon shows until the new one is ready. Seeded with the first snapshot in main.ts before the views mount. Verified under Xvfb with the app on one core shared with four busy loops: a fallback icon became the live one, and later a renamed and redrawn app changed name then icon two frames apart, with no blank or shifted frame.
- refers-to: persistent name nodes
- kind: warning-context
- Only cells that live for the session carry `data-name-app`: Apps grid, Stack, Widgets app tiles, Windows cards and Settings rows. Pop-overs and the add menu are rebuilt each time they open, so they read the current name anyway. Titles and aria-labels keep the name from when the cell was built. An app discovered for the first time by a rescan appears in the views after FormTray restarts, because cells are not added mid-session.

## public/apps/ {#apps}

- refers-to: format.png, formcut.png, formdam.png, formdeck.png, formdesign.png, formencoder.png, formlit.png, formmd.svg, formpath.png, formpdf.png, formportal.png, formref.png, formsculpt.png, formvfx.png, formvis.png, formwav.png, formweb.png
- kind: removed-code
- logged: v0.9.0 · 2026-10-22
- The 17 v0.1.0 to v0.8.0 fallback icons (256 px png and one svg), copied from each app's repo at the time, removed because every one differed from the owner's current icon. Replaced by 23 webp files at 256 px with alpha, resized from the owner's 1024 px form-icons.zip with the aspect ratio kept; the zip's `form-md`, `formDAM`, `formMCP` and `formpth` files are named `formmd`, `formdam`, `formmcp` and `formpath` here. formhub is left out until it launches (see core/HASHOUT_LOG.md, apps.json).

- refers-to: ai-dark, ai-light, iconLightSrc, brandMark, .ap-mark
- kind: rationale
- logged: v0.9.9 · 2026-11-06
- The owner's icon pack (35 apps, dark `<id>.webp` and light `<id>-light.webp`, 256 px, 70 files) replaces the 23 earlier files; formranker.webp is gone. An app with an `icon` now renders both images in its fixed box and CSS shows one by `prefers-color-scheme`, the same signal tokens.css uses, so a system appearance change swaps them with no script, no re-render and no flash. The bundled pack icon is preferred over `live_icon`; the live icon is the fallback only when `icon` is empty, or when the pack file fails to load. syncIdentity still patches `src` in place on the existing images. The search bar mark in the Apps view is the FormTray icon in the same pair technique at 26 px, and the old triangle glyph (`icons.launcher`) was unused elsewhere and removed.

- refers-to: .ap-mark, icons.search, brandMark
- kind: removed-code
- logged: v0.12.0 · 2026-11-06
- The owner disliked the FormTray icon as the search mark; it is the magnifying glass glyph (`icons.search`, currentColor, `--ink-faint`) and clicking it focuses the field. `brandMark()` and the `.ap-mark img` light/dark rules had no other user and were removed.

## src/styles/app.css {#css}

- refers-to: .panel
- kind: rationale
- logged: v0.4.0 · 2026-10-12
- With native glass, the panel is a near-clear fill with an inset sheen line, so the system material does the blur and adapts to light and dark. With `data-glass="css"` (Linux) it uses `--glass-solid`, because blur cannot reach the desktop through a transparent webview.

## package.json {#vite-pin}

- refers-to: vite, package-lock.json
- kind: fix
- logged: after v0.21.0 · 2026-12-17 · no version change
- GHSA-p4f5-76q4-ffq7 (critical): Vite 8.3.0 to 8.3.6 lets a dev server exposed to the network run code sent to it, and `npm audit` failed CI on 8.3.5. Vite moves to 8.3.8, still an exact pin (`npm install --save-exact vite@8.3.8`); 8.3.8 is the newest 8.3 release, so the window stays on the minor it was built and checked with. The dev server was never exposed (`server.host` is false) and Vite does not ship in the app. The lockfile is npm's output; it also moves rolldown 1.2.15 to 1.2.19 and @rolldown/pluginutils 1.0.1 to 1.1.2. THIRD-PARTY-NOTICES.txt was regenerated with `python3 setup/notices.py` (only the Vite version and source line change). Checked: `npm ci`, `npm audit --audit-level=low` (0 vulnerabilities), `npm run typecheck`, `npm run build`, `./formtray test notices`.

- refers-to: vite
- kind: rationale
- logged: v0.9.5 · 2026-10-25
- Family rule from `FAMILY_DEV_PLAN.md` v0.4.x Phase 2b (formai_dev sidecar): every frontend installs with zero `npm audit` findings. Vite 8.3.2 carries a `launch-editor` with two command-injection advisories in the dev server (ledger FB-004); 8.3.5 clears them. Dev dependency only, nothing in the shipped bundle changed. Verified: `npm install` then `npm audit` reports 0 vulnerabilities, `npm run typecheck` passes, `vite build` succeeds, and `vite` serves 200 on localhost with no Network address printed.

## extension host 2026-11-07 {#extensions}

- refers-to: src/ext/host-bridge.ts
- kind: decision
- logged: v0.15.0 · 2026-11-07
- The Form Extension Contract kit's host bridge, copied unchanged (NOTICE row). formtray adapts it only from outside, in ext/host.ts.
- refers-to: src/ext/host-bridge.ts :: Permission, NEEDS, HostHandlers.runNeeds, dispatch, PERMISSION_WORDS; src/ext/host.ts :: runNeeds
- kind: decision
- logged: v0.18.0 · 2026-11-29
- The one local change to the kit's bridge: a formtray permission `apps` ("Open, quit and control other Form apps"). The owner asked for the action commands of `app.run` (open, quit, view, rescan, updates) to have their own permission apart from `document`, since they act on other apps rather than on the board. The bridge checks a permission per method, so `app.run` asks the optional `runNeeds(command)` handler which one the command needs (host.ts: ACTIONS need `apps`, everything else `document`); without the handler the kit's rule stands. A NEEDS entry may be a list meaning any of them: `app.commands` is `['document', 'apps']`, because either kind of extension needs the catalogue. The grant key already holds the permission set, so a version that adds `apps` is asked again. core/src/extensions.rs lists `apps` among the permissions a manifest may ask for.
- refers-to: src/ext/host.ts :: createExtensions, CATALOGUE, BOARD, ACTIONS, change, act, read, loadListing
- kind: decision
- formtray has no document, so `document.read` returns the board (Widgets tiles), the Stack pins, hidden apps, the app list, the view and FormPortal's updates (docs/EXTENSIONS.md has the shape). The commands are formtray's own board and app actions. `document.apply` takes only board commands: each op is applied to a copy of the prefs and the copy is saved once through `set_prefs`, so the call lands whole or not at all; there is no undo history in formtray to group it into (contract-issues.md). Action commands (open, quit, view, rescan, updates) run only through `app.run`. Theme tokens map `--ground --pane --ink --ink-soft --focus --edge-strong --radius-m` onto the contract names, and a `prefers-color-scheme` change calls `setTheme`. `files.open` uses a hidden file input (the iframe click's user activation reaches the parent); `files.save` and `net.fetch` are left out (-32003). Events: `document.changed` from `observe` on every state broadcast and after an extension's own save, `selection.changed` from main.ts activate, `apps.changed` when the running set changes.
- refers-to: src/ext/sheet.ts :: buildSheet, consentCard, dialogCard, trap
- kind: rationale
- The Extensions panel is a glass sheet over the panel window (formtray has no dock), built hidden with the layer before the first paint; rows are keyed by id, patched in place, and only their chips and buttons are rebuilt when state, version, permissions or panels change. Consent and dialog panels use the same card as the group pop-over. Escape is caught in the capture phase by the topmost open sheet or card, so it does not reach main.ts and hide the whole panel.
- refers-to: src/views/widgets.ts :: makeExt, dock, extChanged, adopt, sigOf, boardSig; Tile kind "extension"
- kind: decision
- Contributed dock panels live on the Widgets board as tiles of kind `extension` (id `ext:<extension>:<panel>`, `app` the extension id, `name` the panel id), saved in prefs.widgets like any tile, so they can be resized, moved and removed in Edit mode; the frame stops taking the pointer in Edit mode so drag still works. A tile whose extension is gone or refused moves to `pending` and comes back when it is ready again; a new version remounts the frame in place. The add bar lists extension panels not yet on the board. Because an extension can now change the board, `update` compares a signature of `snap.prefs.widgets` with the last one the view saved or adopted and, when they differ, adopts the list by moving, resizing or removing existing tiles (no rebuild of tiles that stay).
- refers-to: src/views/apps.ts :: cmdWrap, cmdRow, cmdCells
- kind: rationale
- formtray has no command palette; the Apps search is the nearest, so typing there also lists matching extension commands (`Name: Title`) above the grid. Buttons are kept by key between keystrokes.
- refers-to: vite-ext.ts, vite.config.ts plugins
- kind: rationale
- In the browser preview the Vite server answers `GET /api/extensions` and `GET /api/extensions/files/{id}/{version}/{path}` by running `formtray-cli extensions_list --json` and `extension_file` (target/debug, or FORMTRAY_CLI), so the preview uses the same Rust resolver as the app. The config imports `./vite-ext.ts` with its extension (tsconfig `allowImportingTsExtensions`, fine with `noEmit`), so Vite's future native config loader has nothing to warn about. The middleware reads the raw request path (only `?` and `#` split off), not `new URL(...).pathname`: the WHATWG parser folds `..`, `%2e%2e` and `\` before the resolver sees them, so `ui/../manifest.json` was served and `../../etc/passwd` fell through to the page. Now the raw segments reach `extension_file` and are refused with 404 as the kit does.
- refers-to: src/views/widgets.ts :: Extensions header button
- kind: rationale
- The puzzle button is built only when `ctx.ext` exists (the panel window), so the browser demos, which mount the same view without a host, show no dead button.
- refers-to: src/ext/host.ts :: mountPanel, openPanel, starting; src/ext/sheet.ts :: dialogCard
- kind: decision
- Panels open through the kit's `open()` (contract 07:47: consent before the frame exists), not `mount()`. A docked tile keeps the pending `open()` in `starting` so a command with a panel can wait for that frame; a tile disposed before `open()` settles disposes the late frame. `dialogCard` awaits its mount and closes itself when `open()` gives no frame.

## In-app demos {#demos}

- refers-to: src/demos.ts, src/views/prefs.ts :: the Demos section, styles/app.css :: .pf-demos, .pf-demo
- kind: decision
- logged: v0.16.0 · 2026-11-09
- formtray has no start page and no document. Its home surface for things that are not the board is Settings, so the three demos are a Demos section there, after General: one card per demo (`data-demo` = overview, switcher, widgets) with an inline currentColor SVG preview, the title and one line, and a note that the demo is a sample, launches nothing and leaves the person's apps and settings alone. A card calls `open_demo {id}`; the shell opens the demo in its own window. The tray menu has the same three items under Demos (src-tauri HASHOUT_LOG).
- refers-to: vite-demos.ts, vite.config.ts plugins
- kind: rationale
- A FormTray demo is the real views on `demo/src/engine.ts`, the TypeScript port of formtray-core, over a desktop of sample apps. Running that inside the real panel would swap the bridge under live state; a separate window on the committed demo builds shows exactly the browser demo and is sandboxed by construction: the page's bridge is the demo engine, it never calls Tauri, and the `demo-*` windows are in no capability, so they could not invoke a command if they tried. Its only storage is the demo's own `formtray-demo-*` localStorage keys, which the app does not use. `vite-demos.ts` emits `demos/{overview,switcher,widgets}.html` and one shared `demos/assets/` (the three scripts and stylesheets, the wallpaper and nine screenshots once, identical in all three demos, checked byte for byte at build), and points the icons at the app's own `/apps/` pack (`../apps/`), so no media file is shipped twice. Every rewrite throws if its target string is missing, so a demo rebuilt in a new shape fails the app build instead of shipping a broken page. The dev server answers the same paths from the same map.
- refers-to: bridge.ts :: open_demo in the preview branch; demo/src/bridge.ts :: open_demo
- kind: decision
- The browser preview opens `/demos/{id}.html` in a new tab. The browser demos mount the same Settings view, so their bridge answers `open_demo` by following the page's own demo link (`.demo-links a[data-demo]`), which is right on file://, in the repository and in the app's copies.

## Applications menu entry (AppImage) 2026-12-11 {#menu-entry}

- refers-to: src/main.ts :: toast (action), menuEntryNotice, the first view:placed; src/views/prefs.ts :: menuField; bridge.ts :: DesktopEntryStatus and the preview answer; styles/app.css :: .toast.has-action, .toast-action
- kind: decision
- logged: v0.20.0 · 2026-12-11
- The shell writes the AppImage's applications menu entry at start (src-tauri HASHOUT_LOG, #menu-entry) and remembers the outcome. The panel asks `desktop_entry_status` once, on its first `view:placed`, because the panel window is built hidden and a notice raised at page load would time out before anyone sees it; Settings never asks for the notice. When the outcome is `added` it shows one notice through the app's own toast, which now takes an optional action: the button is appended to the toast node, the toast gets `has-action` (pointer events on, a 14 px radius for two lines) and stays 15 s instead of 3.2 s. Remove calls `desktop_entry_set {on: false}`. The toast is fixed and already reserved on the z-toast layer, so nothing moves under it.
- Settings > General gets the switch "Add to the applications menu (AppImage)", built hidden and shown only when the status says `appimage`; the Settings window is hidden while the answer arrives, so no row appears under the person's eyes. The switch shows the answer of `desktop_entry_set`, not the click. The browser preview answers `outcome: none, appimage: false`.

## Interface size 2026-12-11 {#ui-scale}

- refers-to: src/ui-scale.ts, src/main.ts :: bootScale
- kind: decision
- logged: v0.20.0 · 2026-12-11
- `ui-scale.ts` is the family file as it is (its single quotes included, so it stays byte for byte the family's). In the app the shell sets the page zoom before the page paints (src-tauri HASHOUT_LOG, #ui-scale) and `bootScale` does nothing; in the browser preview `bootScale`, the first statement of main.ts, sets CSS zoom on the root from `formai.uiScale` in localStorage.
- refers-to: src/views/prefs.ts :: sizePreset, sizeCustom, showScale, shown; src/main.ts :: scaleChord in the keydown handler, the UI_SCALE_EVENT listener; styles/app.css :: .pf-size, .pf-number, .pf-unit
- kind: decision
- logged: v0.20.0 · 2026-12-11
- Settings > General has "Interface size": a select with the family presets (75, 90, 100, 110, 125, 150%) and Custom, and beside it a number field (50 to 200, step 5) that always shows the current percent, so no control appears or disappears when Custom is picked; Custom only moves the focus to the field. `showScale` writes only the select value and the field text that changed and leaves the field alone while it has the focus. The controls read the shell's value with `syncScale` on mount and each time Settings is shown, because the tray menu can change the scale while Settings is closed.
- Ctrl or Cmd with `+` (or `=`), `-` and `0` go through `scaleChord` in the window's keydown handler, after the view's own keys; none of the views use those chords (the Apps search takes plain letters only, and Windows uses Cmd or Ctrl+Q), and a hotkey being recorded in Settings still catches every key first. After any change the window asks the shell to show itself again (`show` with the active view, or `prefs`), which resizes the fixed panel or Settings window to the new scale (src-tauri HASHOUT_LOG, #ui-scale).
- Checked in the browser preview at 75% and 150% (Settings, Widgets, Apps): no clipped or overlapping element; the panels scale as a whole.

## Themes and accent 2026-12-11 {#themes}

- refers-to: src/family-themes.ts, src/theme.ts, src/main.ts :: bootTheme, applyTheme on start, on state and after savePrefs; src/views/prefs.ts :: the Appearance section; src/ext/host.ts :: theme(), THEME_EVENT; styles/app.css :: data-tone icon rules, html[data-form-theme] accent rules, .pf-theme, .pf-color; demo/src/engine.ts
- kind: decision
- logged: v0.20.0 · 2026-12-11
- FormTray had no themes: tokens.css follows the system's light or dark. It now offers exactly the 26 family themes, all of `family-themes.ts` (copied whole from the family reference; FormTray has no themes of its own to keep), six of them light, FORM-DARK and AMOLED Black among them. `theme.ts` maps a family theme onto FormTray's tokens: ground, pane and float from the three backgrounds, ink, ink-soft and ink-faint from the three text colours, edge and edge-strong from the two borders, focus from the main text, and control, select, sheen and shadow from the theme's tone. The panels sit on native glass (Liquid Glass, vibrancy, acrylic) that follows the system, not the theme, so a themed panel's glass fill is the theme's panel colour at 86% (96% for the solid CSS panel), enough that a dark theme stays readable on a light system's glass; FORM-DARK and AMOLED Black use `#000000` for both, true black everywhere. Values are written to the root's inline style only when they differ, so a broadcast that changes nothing touches nothing.
- `system` (core HASHOUT_LOG, #prefs) is the look of 0.19 and earlier: no inline tokens, no `data-form-theme`, tokens.css and its media query as before. Settings lists it as "Light or dark with the system (earlier look)" only while it is the saved choice (the option is hidden otherwise), so a person who never chose keeps it, and the picker otherwise offers the 26.
- The accent is used where a selection should read as chosen: checked switches and the selected category pill in Apps. `--accent-ink` (`accentInk` of the family file, black or white by contrast) is the switch knob and the pill text. Both rules are under `html[data-form-theme]`, so the earlier look keeps its green switches and grey pill. An empty saved accent means FormTray's hue under a family theme. The accent control saves only when it changes, so other settings never write an accent the person did not pick; Default sets FormTray's hue.
- Light and dark app icons followed `prefers-color-scheme`; they now follow `data-tone` (light or dark from the theme) and fall back to the media query only for the earlier look. The extension host reports `mode` from `data-tone` the same way and sends the theme again on `formtray:theme`, which `applyTheme` raises when a token changed.
- No flash: the panel and Settings windows are built hidden, `bootTheme` (main.ts, before anything is built) applies the last choice from `formtray.theme` in localStorage, and the snapshot then applies the saved one. The three browser demos keep their own Dark and Light stage switch (`data-theme` on the root, demo.css), which is why FormTray's own attribute is `data-form-theme`: the demos' `data-theme="dark"` must not switch on the accent rules. The demo engine keeps `theme` and `accent` in its prefs, so the overview demo's Settings saves the choice and its exported prefs.json carries it to the app, but the demo pages do not apply family themes over their stage switch.

## About and the home header 2026-12-11 {#about}

- refers-to: src/views/prefs.ts :: brand (the About section); styles/app.css :: .pf-brand, .pf-brand-icon, .pf-brand-by
- kind: decision
- logged: v0.20.0 · 2026-12-11
- The family gives every app with a home screen FormDeck's side panel header (app icon, name, "by nodemode.ai"). FormTray has no home or start screen: its views are the panel's Switcher, Stack, Apps, Windows and Widgets, and Settings is the only page of its own. So the header goes where FormTray's About is, at the top of Settings > About: the FormTray icon from the app's own pack (dark and light files in a fixed 28 px box, switched by the theme's tone like every app icon, so nothing moves while they decode), the name, and "by nodemode.ai" (`translate = false`), which the 2026-11-03 credit line had replaced. The version line under it is unchanged: `FormTray <version>` from `shell_info`, the shell's package version, which the release bump sets.
- refers-to: src/theme.ts :: applyTheme (data-form-theme); styles/app.css :: the accent rules; src/views/prefs.ts :: the desktop_entry_status answer; demo/src/main.ts
- kind: fix
- logged: v0.20.0 · 2026-12-11
- Found while rebuilding the demos: the first cut wrote the theme id to `data-theme`, which the three demos already use for their stage's Dark and Light switch, so the demos' `data-theme="dark"` switched on the accent rules with no accent set (switches lost their colour) and the overview demo's theme fought its own switch. The attribute is now `data-form-theme` and the overview demo no longer applies the app theme. The demos' bridges answer commands they do not know with nothing, so Settings' `desktop_entry_status` answer is checked before it is read (it threw "Cannot read properties of undefined (reading 'enabled')" on every demo page).

## the command list, menus and titlebar 2026-12-15 {#commands}

- refers-to: src/commands.ts; src/app-commands.ts :: registerCommands, syncAppCommands, globalMenu; src/menubar.ts; src/titlebar.ts :: windowChrome; src/platform.ts; public/boot.js; styles/app.css :: .tb, .mb-*; styles/layers.css :: --z-menu
- kind: decision
- logged: v0.21.0 · 2026-12-15
- One list (`commands`) holds id, label, menu, shortcut, enabled and handler; the menu row, the shortcuts, the assistant's tools and macOS's global menu read it. The Apps menu is replaced in place when the installed apps change (`replaceMenu`), and the row adds or hides only the headings that change.
- `public/boot.js` runs before any stylesheet applies and writes `data-chrome` (own, desktop, mac, android, none) and `data-form`, from `__FORMTRAY_CHROME__` (which the shell injects into Settings when it builds the window) and `__FORM_PLATFORM__` (which the Android app injects at document start). So macOS never gets the own-titlebar markup or class, and Linux's desktop-titlebar choice is the one the window was built with.
- The panels are popovers with no titlebar on the desktop, so only Settings draws the titlebar; on Android every page shows the menu row. Shortcuts the browser already gives text fields (undo, cut, copy, paste, select all) and the zoom chords are left to them, so a command never fires twice.
- macOS: Settings, which the shell builds hidden at start, sends the list to `app_menu` and sends it again on a change, batched in a microtask; a chosen item comes back as `menu:command` and runs from the same list.
- On Android the Go menu leaves out Where to look and Hotkeys, which Android has no use for, and Window has no Open Terminal; Go, Assistant scrolls to Language model while the assistant is off.

## Settings: Language model, Agents, Assistant 2026-12-15 {#model}

- refers-to: src/views/model.ts :: modelSections; src/views/prefs.ts :: mount; src/bridge.ts :: engine
- kind: decision
- logged: v0.21.0 · 2026-12-15
- Every provider call goes through one shell command, `engine`, with the engine command and its arguments, so the desktop shell and the Android app answer the same list. Options and agent rows update in place; a key is never put back into a field after it is kept.
- The assistant sends only the commands that are enabled now and not marked `assistant: false` (window and edit commands, Quit), and stops after six rounds.

## Settings in two panels, and the family's menus 2026-12-21 {#prefs-rail}

- refers-to: src/prefs-rail.ts; src/select-menu.ts; src/menubar.ts; src/icons.ts :: gear; src/styles/app.css :: .pf-pair to .pf-port, .mb-list, .pick-pop
- kind: decision
- logged: v0.22.0 · 2026-12-21
- Settings takes the family's shape: a rail of section tabs, the sections' own panel, and a wire from the chosen tab to a port on the panel. `settingsPair` reads the sections already in `.pf-body`, so prefs.ts keeps building them as before. The wire is redrawn in one animation frame and only when its path changes. A click mutes the scroll watcher for 700 ms so the mark does not run through the sections in between; at the end of the scroll the last section is the current one.
- The rail folds to icons with its arrow, kept in `formtray.prefsRailCollapsed`, and is always icons under 720 px, where the window's title also hides because the menus need the room.
- Menus are at most three quarters of the window high and show a fade with an arrow while there is more below. Alt or F10 reaches the bar, Alt and a menu's first letter opens it, Home, End and first letters move in it, Tab and Escape close it. The menu keys do nothing while a hotkey is being recorded.
- Drop-down lists draw the same kind of menu, because the system's own popup ignores the theme on Linux and Windows. The `select` stays the control and still sends `input` and `change`. Android keeps the system's list.
- The gear is FormDeck's.
- The demos draw Settings at the new 900 x 640.

## No browser menu on right-click 2026-12-23 {#browser-menu}

- refers-to: src/browser-menu.ts; src/main.ts :: hideBrowserMenu; public/splash.html; demo/src/main.ts, demos/switcher/src/main.ts, demos/widgets/src/main.ts
- kind: fix
- logged: v0.22.1 · 2026-12-23
- The windows are web pages, so a right-click opened the browser's own menu (Back, Refresh, Save as, Print). `browser-menu.ts` is the family file as it is, byte for byte. It listens on `document` in the bubble phase, so a handler of ours further in runs first.
- The menu stays only where text is typed, for Cut, Copy and Paste. `closest("input")` alone would also keep it on sliders, checkboxes and colour swatches, so those input types are left out by name. The family file also keeps it in an xterm terminal, because xterm moves its text box under the pointer and the menu there is Cut, Copy, Paste; FormTray has no terminal.
- Android is skipped: a long press there selects text, and no browser menu exists.
- The splash has no text field and no module, so its own script holds one line. The three demos open in app windows (`demos/<id>.html`, made from the committed demo builds by `vite-demos.ts`) and have text fields, so each demo's entry calls the shared module instead of the splash's line. The same builds are the browser demos, which behave the same.
- An extension's frame is sandboxed without `allow-same-origin`, so the page cannot reach into it. The shell covers it with a script for every frame (src-tauri HASHOUT_LOG #browser-menu); in the browser preview, which has no shell, the frame keeps the browser's menu. The sandbox is not loosened for this.

## Views inside a smaller panel 2026-12-25 {#switcher-fit}

- refers-to: src/views/switcher.ts :: build (`--cells`); src/styles/app.css :: .sw-strip, .sw-cell .app-icon, .ap-row, .ap-grid
- kind: fix
- logged: v0.22.2 · 2026-12-25
- The shell keeps a panel inside the screen (src-tauri HASHOUT_LOG #within-screen), so at a large interface size a view can have less room than it was drawn for. The Switcher shows all of its apps at once and has nothing to scroll, so its icons take the smaller of their usual size and their share of the width. `--cells` is the number of apps on the strip.
- The Apps grid's columns are `minmax(0, 1fr)`: a plain `1fr` column is never narrower than its longest name, which pushed the last column out of a narrow panel.

## Open at login, and what goes on the network 2026-12-25 {#login-switch}

- refers-to: src/views/prefs.ts :: login
- kind: fix
- logged: v0.22.2 · 2026-12-25
- `update` leaves a control that has the focus alone, so a switch the shell refused stayed on. After saving, the switch takes the answer from the snapshot.
- refers-to: src/views/model.ts :: the Provider hint, refresh
- kind: warning-context
- logged: v0.22.2 · 2026-12-25
- `refresh` runs when Settings is mounted, and Settings is built hidden at start, so the agent list, and with it the check whether Ollama answers when there is no Ollama program, runs once at every start of FormTray and not only when Settings opens. The documents say both. The refresh at mount cannot simply go: with `--prefs` and after a change of titlebar the window is shown before its page listens for `view:shown`.

## Android host 2026-12-15 {#android-host}

- refers-to: src/android-host.ts; src/main.ts (first import)
- kind: decision
- logged: v0.21.0 · 2026-12-15
- On Android the WebView offers `FormtrayAndroid.invoke(token, cmd, args)`. `android-host.ts` turns it into the same `core.invoke` and `event.listen` shape as Tauri's global, as `__FORMTRAY_ANDROID__`, before `bridge.ts` reads it, so the views have no Android branch for calls. It is the first import of main.ts for that reason.
