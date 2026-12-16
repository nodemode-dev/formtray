# NOTICE

FormTray
Copyright 2026 NodeAgentc, Inc.

Licensed under the Apache License, Version 2.0. See `LICENSE`.

## Dependencies

FormTray's own code and art are nodemode-ai's. The app icon artwork (the icons in `assets/` and `src-tauri/icons/`, and the family icon pack in dark and light) is the owner's own artwork (NodeAgentc, Inc. / nodemode). Its dependencies are mostly MIT, Apache-2.0 or dual MIT and Apache-2.0, with some BSD, ISC, Zlib, Unicode and CC0 crates, as their manifests declare. Four linked Tauri crates are MPL-2.0 (see "Desktop shell: crates under other licences" below). The main dependencies:

| Package | Used for |
| --- | --- |
| serde, serde_json | data and settings files (`core`, `cli`, `src-tauri`) |
| sysinfo | which Form apps are running (`core`) |
| dirs | per-platform app and config folders (`core`) |
| image (PNG only) | app icons read and scaled (`core`) |
| plist (macOS) | reading app bundles' Info.plist (`core`) |
| windows-sys (Windows) | window and registry calls (`core`, `src-tauri`) |
| global-hotkey | checks that a hotkey parses the way the shell registers it (`core`; already in the shell through tauri-plugin-global-shortcut) |
| sha2 (MIT or Apache-2.0) | checks a FormPortal-installed program against FormPortal's list of its files before opening it on Linux and Windows (`core`; already in the shell through Tauri) |
| keyring (MIT or Apache-2.0, desktop only) | provider keys in the system keychain (`core/src/form_secrets.rs`) |
| aes-gcm, getrandom (MIT or Apache-2.0) | the sealed keys file when no keychain answers, and on Android with the Keystore-wrapped data key (`core`) |
| ureq with rustls, ring and webpki-roots (MIT, Apache-2.0, ISC and their own permissive terms) | the language model providers' model lists and the assistant's turns, sent only to the chosen provider (`core/src/providers.rs`) |
| jni (MIT or Apache-2.0, Android only) | the two calls the Android app makes into the engine (`android/native`) |
| AndroidX AppCompat, Activity and WebKit, the Kotlin standard library (Apache-2.0, Android only) | the Android app's window, permissions and WebView asset loader (`android/app`) |
| tauri 2, tauri-plugin-global-shortcut, tauri-plugin-single-instance, tauri-plugin-autostart | the desktop shell |
| window-vibrancy | vibrancy and acrylic panels on older macOS and Windows |
| objc2-app-kit (macOS) | the system glass and key events |
| gtk, gdkx11, x11 (Linux) | the panel window on Linux |
| Vite, TypeScript, @tauri-apps/cli, @types/node (build only) | building the interface and the app; not shipped |
| vitest (MIT), happy-dom (MIT) (test only) | running the interface tests in `frontend/tests/unit/`; not shipped |
| `demo/` (no new packages) | the browser demo is built with the same Vite and TypeScript from `frontend/package-lock.json`; it ships the app's own interface code, `core/data/apps.json` and the family icon pack, and adds no font, binary or third-party code |
| `demos/switcher/`, `demos/widgets/` (v0.14.3) | two more browser demos built with the same Vite and TypeScript; each adds no media of its own and builds the demo 1 wallpaper, window screenshots and icon pack, listed in `demos/switcher/CREDITS.md` and `demos/widgets/CREDITS.md` |
| Form Extension Contract kit, Apache-2.0, nodemode | `frontend/src/ext/host-bridge.ts` vendored, with one change: formtray's own `apps` permission for the action commands of `app.run`; `core/src/extensions.rs` is a line-for-line Rust port of the kit's `formext_host.py` with its messages, and lists that permission too |
| `demo/src/shots/`, `demo/assets/*.webp` (v0.14.1) | one Pexels photograph (Pexels License) used as the desktop wallpaper, and nine window screenshots taken from the demos of the Apache-2.0 sibling Form apps (their own interface; every photograph, clip or recording visible in them is Pexels, CC0 or public domain and is credited in `demo/CREDITS.md`) |
| `demos/` in the built interface (v0.16.0) | the three demos inside the app: `frontend/vite-demos.ts` copies the committed builds of `demo/`, `demos/switcher/` and `demos/widgets/` into the bundle, with no new media; the wallpaper and nine window screenshots are the ones above, shipped once, and the icons are the app's own pack in `/apps/` |

Every new dependency, binary, font or data file gets a row here before it is used.

`THIRD-PARTY-NOTICES.txt` at the top of the repository holds the full licence text of every crate compiled into the app and the command line program and of the code Vite writes into the built window. The app carries it beside `LICENSE` and shows it in Settings > About. `python3 setup/notices.py` regenerates it after a lock file changes, and `python3 setup/notices.py --check` (run in CI) fails when it misses a package that ships or names one that no longer does. Crates published without a licence file take their text from `setup/licence_texts/crate/<name>-<version>/`, upstream files fetched at a named commit (or, where the project has none, the SPDX standard text), each folder with a `SOURCE.txt` saying where it came from. This page stays the list of what each dependency is for.

## Desktop shell: crates under other licences

Tauri links these crates unedited (no `[patch]` and no vendored copy):

| Crate | Licence | Why it is there |
| --- | --- | --- |
| cssparser, selectors, dtoa-short, option-ext | MPL-2.0 | Tauri's HTML handling (tauri-utils); used unmodified, source at crates.io |
| r-efi | MIT OR Apache-2.0 OR LGPL-2.1-or-later | used under MIT |

The Linux AppImage also carries the build machine's WebKitGTK, GTK and GLib (LGPL-2.1-or-later) as separate shared libraries.

## Trademarks

Apple, macOS and Liquid Glass are trademarks of Apple Inc. Windows is a trademark of the Microsoft group of companies. The names of other Form-family and third-party apps shown in FormTray belong to their owners. FormTray is not affiliated with or endorsed by Apple or Microsoft.
