# HASHOUT_LOG · core and cli · formtray

Living log of comment content and rationale for the engine. Source stays comment-free; read this first, then edit surgically.

Current build version: v0.22.2
Last updated: 2026-12-25 · v0.22.2, twelve more apps in the registry (#apps-json), a menu entry's quoted or versioned AppImage is found (#discover), started programs are waited for (#launch), preferences are written before they are taken (#lib); 2026-12-21 · v0.22.0, the list of saved keys, so Settings opens without reading any (#known-keys); 2026-12-15 · v0.21.0, FormPortal's apps folder rule (formportal_paths), the shared key store in Rust (form_secrets), language model providers with every preset and your own, the assistant's engine side, the agent list with Grok Build, OpenCode and Ollama, the Android agent list and package names; 2026-12-11 · v0.20.0, Prefs gains theme and accent, FORM-DARK and #e08bd8 for new people and the earlier look kept for a prefs.json written before; 2026-12-03 · v0.19.0, Engine::quit_plan returns a QuitPlan so the shell can quit an app without holding the engine lock; `apps` joins the permissions an extension manifest may ask for; the notices test layer (setup/notices.py) and THIRD-PARTY-NOTICES.txt with the full licence text of every shipped crate; 2026-11-22 · v0.17.2, the registry follows the family schedule (FormCAD opens 22 November, FormCraft 25 November, FormBench 1 December) and lists FormPublisher and FormREC, with their icons and menu icons (no engine change); 2026-11-21 · v0.17.1, SubForm is listed as FormSubstrate, the app it now is: its registry entry (id formsubstrate, bundle identifier ai.nodemode.formsubstrate, names FormSubstrate, formsubstrate and Substrate, the bundle name), icon files and menu icon use the new names, and the three browser demos are rebuilt (no engine change); 2026-11-19 · v0.17.0, on Linux and Windows an app installed by FormPortal opens only when its program file matches FormPortal's record of its files; the documents name where the apps and the tests live and state no count; 2026-11-18 · v0.16.4, the Linux launch tests keep their fake app running on Ubuntu 26.04, whose sleep is a uutils multi-call binary; 2026-11-11 · v0.16.3, set_hotkey and set_prefs refuse a chord the shell cannot register; the unused Source::File variant is allowed on every platform but Linux; 2026-11-10 · v0.16.2, Open makes a downloaded AppImage executable; a running AppImage is matched by its extension; formtray.bat reuses a running interface server and waits for it; formtray.bat cli passes its arguments unchanged; the engine reloads prefs.json and usage.json changed outside the app; Quit on Windows asks the app to close first; 2026-11-10 · v0.16.1, formtray.bat cli forwards its arguments and exit code, README release link (no engine change); 2026-11-09 · v0.16.0, the three demos open inside the app from Settings and the menu bar menu (no engine change); 2026-11-07 · v0.15.1, Greg's README note that updates come through FormPortal (no engine change); 2026-11-07 · v0.15.0, the extension host (Form Extension Contract API 1: resolver, request folder, extensions_list and extension_command); 2026-11-07 · v0.14.3, two more browser demos in demos/ (no engine change); 2026-11-07 · v0.14.2, the shell opens with the formvis splash (no engine change); 2026-11-07 · v0.14.1, the demo opens on a real desktop with real media (no engine change); 2026-11-07 · v0.14.0, the browser demo in demo/ (no engine change); 2026-11-06 · v0.13.0, formcompiler removed as an app (excluded); 2026-11-06 · v0.12.0, hosted launches (--formtray-hosted, FORMTRAY_HOSTED=1); 2026-11-06 · v0.11.0, released Form family apps only (no adoption of other ai.nodemode. bundles), the owner's names and release waves in apps.json, FormPortal's studio.formai.portal root, Widgets by default and the last view on reopen; 2026-11-04 · v0.10.2, the version test reads the README badge of the family template; 2026-11-04 · v0.10.1, the README and screenshots (no code change); 2026-11-04 · v0.10.0, the unified v3 app icon, CODEOWNERS (no code change); 2026-11-03 · v0.9.9 the About and the bundle name NodeAgentc, Inc. (no engine change); 2026-11-02 · v0.9.8, the first build through formcompiler (no code change); 2026-10-26 · the test suite and FB-041 (a desktop entry needs its program); the formsculpt entry in apps.json (id, icon, identifier ai.nodemode.formsculpt)

---

## Org-navi-map

```
core/
├── Cargo.toml                 formtray-core, no window
├── data/apps.json             the apps and the excluded list: ids, canonical names, hues, fallback icons, every identifier and name
└── src/
    ├── lib.rs                 Engine, Snapshot, AppState, display_name, discovered entries
    ├── registry.rs            loads apps.json, lookup by id or any name
    ├── identity.rs            live name and icon per OS, icon cache, form_name, menu icons, hue
    ├── discover.rs            per-OS search roots, candidate matching, unknown family bundles
    ├── launch.rs              open, focus, quit per OS
    ├── portal.rs              read-only FormPortal installed.json and cached catalogue
    ├── running.rs             sysinfo process scan mapped to apps
    ├── prefs.rs               Prefs, Usage, Tile, config dir, atomic writes
    └── hotkeys.rs             per-OS defaults, reserved chords, normalise, conflict
cli/
└── src/main.rs                list, open, quit, hotkeys, where
```

## Table of contents

- [data/apps.json](#apps-json)
- [src/identity.rs](#identity)
- [src/discover.rs](#discover)
- [src/launch.rs](#launch)
- [src/portal.rs](#portal)
- [src/running.rs](#running)
- [src/lib.rs](#lib)
- [src/prefs.rs](#prefs)
- [src/hotkeys.rs](#hotkeys)
- [tests](#tests)

---

## data/apps.json {#apps-json}

- refers-to: identifiers and names arrays
- kind: rationale
- logged: v0.4.0 · 2026-10-12
- Eleven apps ship a bundle id that differs from FormPortal's catalogue or are missing from it, so every entry lists both. The shipped id goes first, because `open -b` tries the ids in order. FormDAM's productName is "DAM", so DAM.app is matched through `names`. FormHub, Form.md and FormSurface have no Tauri config in their repos yet, so their identifiers are guesses that will be confirmed once they are compiled. FormSkills and FormMCP are excluded on the owner's instruction.
- refers-to: name, icon
- kind: rationale
- logged: v0.9.0 · 2026-10-22
- `name` is the canonical display casing the owner set: every app is a lowercase form* name except formDAM and formMCP (form.md keeps its dot). It is used as is whenever an app's own name matches the entry (see identity.rs `form_name`), so the casing survives an app that calls itself FormVis or DAM. `icon` is only the fallback in `frontend/public/apps/`, used when the app is not installed; an installed app's own icon always wins. formcel, formtxt, formranker, formMCP and formskills joined on the owner's word (this reverses the v0.4.0 exclusion). Their identifiers `ai.nodemode.<id>`, categories and empty `alt_of` are guesses until those apps ship; hues are the average colour of their new icons. FormPath now ships as formpath, so `ai.nodemode.formpath` goes first and the old `formpth` id stays as an alias.
- refers-to: excluded, the formhub entry
- kind: removed-code
- logged: v0.9.0 · 2026-10-22
- Removed on the owner's word (formhub launches later and will be added then):

```json
{ "id": "formhub", "name": "formhub", "alt_of": "GitHub", "category": "build", "hue": "#eef0f4", "icon": "", "identifiers": ["dev.formai.formhub", "ai.nodemode.formhub"], "names": ["FormHub", "formhub"] },
```

`excluded` keeps it out of automatic discovery too (macOS family bundles and FormPortal installs), so an installed FormHub does not reappear under More. To add it later, put the entry back and drop the id from `excluded`.
- refers-to: formmcp names
- kind: warning-context
- A bare `MCP` alias was tried and removed: on Linux it matched an unrelated `/usr/local/bin/mcp`. Keep aliases form-prefixed.
- refers-to: formledger to formext, the twelve entries after formrec
- kind: rationale
- logged: v0.22.2 · 2026-12-25
- `names` holds what each app's own `src-tauri/tauri.conf.json` calls its bundle (`productName`) and its program (`mainBinaryName`, or the Cargo package name without one). FormLedger and FormSocial start `formledger-desktop` and `formsocial-desktop`, each with a `-server` program beside it that must not count as the app; the short name stays in the list for the AppImage, whose file name begins with it. form.ext's program is `formext`, its bundle `form.ext`. None of the twelve ever shipped under another identifier, and each identifier is also the app's Android package name.
- `icon` is empty: the family icon pack has no picture for these yet. An installed app shows its own icon, one that is not installed shows two letters, and the tray menu takes the app's own icon.
- `opens` decides whether an app shows at all, so a date in the future hides it even when it is installed. form.ext is not on the release schedule and has the date of its first version.

## src/identity.rs {#identity}

- refers-to: form_name
- kind: rationale
- logged: v0.9.0 · 2026-10-22
- The owner's rule: always the form* name. A live name gets `form` in front when it lacks it (DAM becomes formDAM). If that matches the entry's name or any alias, case-insensitively, the entry's canonical casing is shown; any other live name (a real rename) is shown in lowercase.
- refers-to: read_into, locate (per OS)
- kind: rationale
- macOS: CFBundleDisplayName, then CFBundleName, then the bundle file name; icon from CFBundleIconFile in Resources. Linux: the desktop entry whose Exec program (or file name) matches, its Name and Icon; Icon is an absolute path or looked up in hicolor under ~/.icons, XDG_DATA_HOME and XDG_DATA_DIRS (largest png first, including Tauri's `256x256@2` folder), then scalable svg, then /usr/share/pixmaps. Only hicolor is searched, not the user's current theme, because Form apps install their icons there. Windows: ProductName (then FileDescription) from the version resource, icon from SHDefExtractIconW at 256 px, converted from BGRA.
- refers-to: Source::File
- kind: rationale
- logged: v0.16.3 · 2026-11-11
- Only the Linux `locate` builds a File source, so dead_code is allowed everywhere else (it warned on macOS). Matching on File in `read_into` stays on every platform.
- refers-to: icns_png, sips_png
- kind: rationale
- Modern .icns files carry PNG payloads; the largest one at or under 512 px is used, larger ones are scaled down. If a file has none (old ARGB or JPEG 2000 types), macOS falls back to the built-in `sips`. Not run on a Mac in this session.
- refers-to: cached, stamp, prune
- kind: rationale
- Cache files are `<id>-<stamp>.<ext>` in `<prefs dir>/icons`, the stamp hashing the source path, size and modification time. An unchanged app is never decoded again, and a changed one gets a new file name, so the webview URL changes only when the icon really changed. Writes go through a `.part` file and a rename. Older files of the same id are removed, along with their `-m` menu copies.
- refers-to: menu_icon, MENU_PX
- kind: rationale
- Menu icons are 36 px copies, sized for an 18 pt slot at 2x like the tray icon; how muda scales menu images was not checked against its source. SVG icons (some Linux apps) get no menu icon, since nothing here rasterises SVG.

## src/discover.rs {#discover}

- refers-to: unknown_family, FAMILY_PREFIXES, SELF_IDENTIFIER
- kind: rationale
- logged: v0.9.0 · 2026-10-22
- macOS only: any bundle under the search roots (and one folder down) whose identifier starts with a family prefix but matches no registry entry becomes a discovered app, id from the identifier's last part. FormTray's own identifier is skipped. Windows and Linux have no bundle identifier, so there discovery relies on FormPortal's installed.json (lib.rs rediscover).

- refers-to: candidate (macOS)
- kind: rationale
- logged: v0.4.0 · 2026-10-12
- A bundle whose CFBundleIdentifier belongs to the family (`ai.nodemode.*`, `dev.formai.*`, `app.formcut.*`) but does not match this app is rejected before the name check. Otherwise FormPortal.app could match a loose name of another app.
- refers-to: scan depth
- kind: rationale
- Roots are scanned one level deep (for example /Applications/Form/FormVis.app). Bundles are never descended into.
- refers-to: candidate (Linux), which
- kind: decision
- logged: v0.9.7 · 2026-10-26
- A `.desktop` entry counts only when its Exec program is a file: `which` answers for absolute names (is it a file) and for bare names (the first PATH folder holding it). Before 0.9.7 an absolute Exec was accepted even when missing, so a deleted AppImage's leftover entry showed the app as installed and Open failed (FB-041).
- refers-to: candidate (Linux), named, exec_program; src/identity.rs :: linux::desktop_entry
- kind: fix
- logged: v0.22.2 · 2026-12-25
- An AppImage kept outside the search roots is known only by its menu entry, and the entry the family's `desktop_entry.rs` writes is quoted (`Exec="/path/FormCel.AppImage" %U`). `exec_program` is the one reader of an Exec line: a quoted program runs to the closing quote with `\` taking the next character as it is, an unquoted one runs to the first space, and an unclosed quote is no program. Lines are trimmed first. A path with a space must be quoted, as the desktop entry format asks; an unquoted one cannot be told from a program with arguments.
- `named` is the one rule for a file and for a menu entry: the whole name, and for an AppImage also the part before the first `_` or `-`, because a download is called `formcel-1.2.0-linux-x64.AppImage`. A program that is not an AppImage never gets the short form, so `formdeck-notes` is not FormDeck.

## src/launch.rs {#launch}

- refers-to: open (macOS)
- kind: rationale
- logged: v0.4.0 · 2026-10-12
- `open <path>`, then `open -b <id>` for each id. LaunchServices activates a running app instead of starting a second copy, so macOS needs no separate focus path.
- refers-to: focus (Windows, Linux)
- kind: warning-context
- Windows focuses the first visible top-level window of a running pid. SetForegroundWindow can be refused by Windows' foreground lock, in which case the taskbar button flashes. Linux needs xdotool and X11; without it a second copy is started.
- refers-to: windows_sys::core::BOOL
- kind: warning-context
- windows-sys 0.61 moved BOOL out of Win32::Foundation.
- refers-to: open, runnable (Linux)
- kind: fix
- logged: v0.16.2 · 2026-11-10
- Discovery lists any `.AppImage` file as installed, and browsers save a download without the execute bit, so Open failed with "Permission denied (os error 13)". Before spawning, an AppImage (extension `appimage`, any case) with no execute bit now gets `+x` (mode | 0o111), what users do by hand; if that fails, Open says "<name> is not executable: chmod +x <path>". Other files and other platforms are unchanged. Checked: in a sandboxed HOME, a mode 644 copy of `sleep` named `FormCut_2.8.8_amd64.AppImage` in ~/Applications opened with `formtray-cli open formcut` (exit 0) and is now 755; `cargo test --locked -p formtray-core -p formtray-cli` passes.
- refers-to: detached; src/dock.rs :: quiet; src/running.rs :: scan
- kind: fix
- logged: v0.22.2 · 2026-12-25
- On Linux a program that has ended stays in the process list until the one that started it asks for its exit code. FormTray never asked, so an app opened from it and then quit still counted as running for as long as FormTray lived, and opening it found no window to bring forward and started a second copy. Each start now has a thread that only waits for the program; it costs a sleeping thread for as long as the app is open. `scan` also skips an ended program (`ProcessStatus::Zombie`), whoever started it.

## src/portal.rs {#portal}

- refers-to: root, read_at
- kind: rationale
- logged: v0.5.0 · 2026-10-12
- The root folder and the installed.json format mirror formportal-core 0.44.0 (`Portal::default_root` and `state.rs`), including FORMPORTAL_ROOT. Only the stable channel is used.
- refers-to: catalog/apps.json
- kind: warning-context
- This is the catalogue FormPortal kept after verifying its Ed25519 signature on its last fetch. FormTray does not verify it again, because it only displays the version numbers and never downloads anything. If FormPortal has never fetched, there is no update count.
- refers-to: family_id
- kind: rationale
- FormPortal's catalogue calls FormPortal itself `formai` and still lists FormDeck as `formslide`, so both are mapped to FormTray's ids. Remove these mappings once the rename lands on FormPortal's side.
- refers-to: family_id "formai", root dev.formai.portal
- kind: warning-context
- logged: v0.6.0 · 2026-10-20
- These two strings are FormPortal's own identifiers (its catalogue id and its macOS data folder), not this app's name, so the FormTray rename leaves them as they are. The same holds for the `dev.formai.*` bundle ids in data/apps.json and discover.rs: other Form apps ship them.
- refers-to: newer
- kind: rationale
- A numeric dotted compare; pre-release suffixes are ignored, which is enough for a count.
- refers-to: Product.name, PortalState.names
- kind: rationale
- logged: v0.9.0 · 2026-10-22
- The catalogue's product names are the second name source, after the app itself and before apps.json. They are read for every product, installed or not, and keyed by FormTray's family id.

## src/lib.rs {#lib}

- refers-to: rediscover
- kind: rationale
- logged: v0.5.0 · 2026-10-12
- FormPortal's install path is tried first and resolved to the .app or executable inside it; the OS folders and extra folders come after.
- refers-to: rediscover (registry reload, extra entries, identities)
- kind: rationale
- logged: v0.9.0 · 2026-10-22
- The registry is reloaded from apps.json on every rediscover so discovered entries do not pile up. Discovered apps go into a "More" category, added only when one exists, with the hue of their icon. Identities are read here and only here (start, Find Apps Again, a change of extra folders), never on the running poll.
- refers-to: display_name, AppState.live_icon, AppState.name_source
- kind: rationale
- Name order: the app itself, FormPortal's catalogue, apps.json. `live_icon` is the cache file name or empty; the interface turns it into an `appicon` URL. `name_source` is `app`, `portal` or `registry`, shown by `formtray-cli list`.
- refers-to: set_hotkey
- kind: rationale
- The order of checks: is the action known, is the chord reserved, and is it already another FormTray action. An empty chord removes the override.
- refers-to: set_prefs
- kind: fix
- logged: v0.22.2 · 2026-12-25
- The file is written before the engine takes the new preferences. The other way round, a write that failed left the change in memory and on screen until the next start, when it was gone with nothing said.

## src/running.rs {#running}

- refers-to: owns
- kind: rationale
- logged: v0.4.0 · 2026-10-12
- On macOS the exe path `/<Name>.app/Contents/MacOS/` decides, and any other .app is rejected, so FormPortal's helper processes do not count as another app. AppImages are matched on the name before the first underscore or hyphen, which handles names like `formwav_2.14.6_amd64.AppImage`.
- refers-to: owns (the AppImage test)
- kind: fix
- logged: v0.16.2 · 2026-11-10
- The AppImage match above never fired before v0.16.2: it tested `stem.ends_with(".AppImage")`, but `file_stem` has already removed the extension. An AppImage whose inner binary is not named exactly like an entry of `names` showed as not running, so Open started a second copy and Quit said it was not running. The test now reads the extension (`appimage`, any case), as discover.rs does. Checked: a copy of `sleep` named `formwav_1.0_amd64.AppImage` running in a scratch folder lists formwav as running with one process (`formtray-cli list --json`); `cargo test --locked -p formtray-core -p formtray-cli` passes.

## src/prefs.rs {#prefs}

- refers-to: Prefs::default
- kind: rationale
- logged: v0.4.0 · 2026-10-12
- The default Stack pins and the Widgets board are the owner's eight: FormVis, FormCut, FormWav, FormDeck, FormLit, FormDAM, FormWeb and FormPortal. The first two board tiles are large.
- refers-to: write
- kind: rationale
- Writes go to a temp file and are then renamed, so a crash cannot leave half a prefs.json.
- refers-to: dir
- kind: warning-context
- logged: v0.8.0 · 2026-10-21
- The folder follows the rename to FormTray: `formtray` on Linux, `ai.nodemode.formtray` elsewhere. Prefs saved under the folders of earlier names (before v0.8.0) are not carried over; move prefs.json and usage.json across by hand to keep a board.
- refers-to: Prefs :: theme, accent, earlier_theme, DEFAULT_THEME, DEFAULT_ACCENT, EARLIER_THEME
- kind: decision
- logged: v0.20.0 · 2026-12-11
- The family themes (frontend HASHOUT_LOG, #themes) are saved in prefs.json, not in each window's storage, so the panel, Settings and the CLI read one choice and every window gets it with the `state` broadcast. A new person (no prefs.json, or one that does not parse) gets `Prefs::default`: theme `form-dark`, accent `#e08bd8` (FormTray's hue in FormPortal's app-hues.json). A prefs.json written before 0.20.0 has neither field: the theme field's own serde default `earlier_theme` gives `system` and the accent's gives an empty string, so a person who already used FormTray keeps exactly the look they had (light or dark with the system, no accent) until they pick a theme. That is why the field defaults differ from `Prefs::default`; a container-level default alone would have moved existing people to FORM-DARK. No layout bump: nothing saved is rewritten.

## src/hotkeys.rs {#hotkeys}

- refers-to: defaults, reserved
- kind: rationale
- logged: v0.4.0 · 2026-10-12
- The macOS defaults were checked against Apple's support article 102650: Control+Option+Command is used there only with 8, comma, period and power. The Windows and Linux defaults have not been verified on a device yet. Ctrl+Alt+digit is avoided on Windows because it acts as AltGr on many European layouts. FormRef's click-through chord is listed as reserved on every OS.
- refers-to: effective
- kind: rationale
- An override that hits a reserved chord is ignored and the default is kept.
- refers-to: parse, lib.rs :: Engine::set_hotkey
- kind: rationale
- logged: v0.16.3 · 2026-11-11
- A chord is checked with global-hotkey's own parser, the one behind tauri-plugin-global-shortcut's `Shortcut` that `register_hotkeys` uses, so the CLI and Settings refuse exactly what the running app could not register. Before this, `formtray-cli hotkey summon Bogus+Nope` exited 0 and saved the chord, and the app then had no summon hotkey. The parser's own error names another project's tracker, so the message is FormTray's.
- refers-to: parse, lib.rs :: Engine::set_prefs
- kind: rationale
- logged: v0.16.3 · 2026-11-11
- Review follow-up: the Settings window saves through the `set_prefs` Tauri command, which reached `Engine::set_prefs` without the check, so a bad chord sent with the whole prefs object was still saved. `Engine::set_prefs` now parses every hotkey that is new or changed against the prefs in memory (normalised first, as `set_hotkey` does) and refuses the whole save with the same message as an `InvalidInput` error; the command answers it as its error string. Refusal, not keeping the old chord, so both paths behave alike. A chord equal to the one already held is not checked, so a bad chord saved by 0.16.2 or by hand in prefs.json does not block saving other settings; an empty chord is not checked either.

## tests {#tests}

- refers-to: core/tests/registry_and_settings.rs :: ORDER, Config
- kind: decision
- logged: v0.9.7 · 2026-10-26
- FAMILY_TEST_PLAN v0.3.0 P1. The registry yields the 23 apps in the order apps.json gives them (ORDER is that order, so a reordered or dropped app fails), each once, in a known category, never formtray or an excluded id; lookup by id, name or any name ignores case. Settings tests point XDG_CONFIG_HOME and HOME at a fresh temporary folder and take one lock, because the environment is shared by the tests of one file; no test touches the person's own prefs. Covered: defaults with no file, every field saved and read back with no temporary file left, a corrupt file (bad JSON, empty, wrong type, NUL bytes) falling back to defaults, a partial file keeping its valid fields and an unknown view falling back to `apps`, usage counts.
- refers-to: cli/tests/launch_linux.rs :: Sandbox, only_ours_running, running_copy_of_sleep
- kind: decision
- logged: v0.9.7 · 2026-10-26
- The platform layer is faked for Linux, the one platform CI runs: each test runs the built `formtray-cli` with a cleared environment (HOME, XDG folders and FORMPORTAL_ROOT in a temporary folder, PATH with a fake `xdotool` that records its arguments first). An app that is not running is started from its own folder; a running one (a copy of `sleep` named after the app, so the process scan sees it) is brought forward through `xdotool search --onlyvisible --pid N windowactivate` and not started again; quit ends it. A `.desktop` entry counts only once its program exists (FB-041). Each test uses its own app and the tests take turns, and every test first checks that no other copy of its app runs, because open and quit act on every matching process on the computer: the test stops with a message rather than act on a real app. The macOS (`open -b`, `osascript`) and Windows (window focus) branches are compiled only there and are not run in CI.
- refers-to: cli/tests/launch_linux.rs :: running_copy_of_sleep
- kind: fix
- logged: v0.16.4 · 2026-11-18
- GitHub's ubuntu-latest moved from 24.04 to 26.04, whose coreutils are uutils: /usr/bin/sleep links to a multi-call binary that picks its tool from the name of the file it runs from, and ignores both argv[0] and a tool name given as the first argument. A copy named after an app therefore prints "coreutils: unknown program 'formvfx'" and exits at once. It stayed a zombie until the test reaped it, so the process scan still counted it and only the last `alive` check failed (opening_a_running_app_brings_its_window_forward_without_starting_another; quitting_a_running_app_ends_its_process passed by the same accident). The helper now tries a copy of sleep and, if that copy is not still running 200 ms later, a copy of perl running `sleep 60` (perl-base is essential on Ubuntu, and perl does not care what its file is called); it stops with a message naming what it tried when neither survives. The process scan matches on the executable's path, which is the copy in both cases. Checked on ubuntu:26.04 (perl) and ubuntu:24.04 (GNU sleep).
- refers-to: core/tests/family_contract.rs :: VERSION_SITES
- kind: decision
- logged: v0.9.7 · 2026-10-26
- The family template (F4 and F9) with formtray's four version sites (no wiki version line).
- refers-to: core/tests/registry_and_settings.rs :: a_hotkey_that_does_not_parse_is_refused_and_not_saved
- kind: decision
- logged: v0.16.3 · 2026-11-11
- QA 2026-11-11: a chord that does not parse is refused with its text in the message and prefs.json keeps no summon override; a valid chord is saved, and a later bad one leaves it in place. Runs under Config, so no real prefs are touched.
- refers-to: core/tests/registry_and_settings.rs :: saving_prefs_refuses_a_hotkey_that_does_not_parse, saving_prefs_keeps_an_unchanged_hotkey_saved_before_the_check
- kind: decision
- logged: v0.16.3 · 2026-11-11
- Review follow-up: `set_prefs` with a summon chord that does not parse is refused with the parse message and prefs.json keeps no summon override, then a valid chord saves (the first fails without the check in `set_prefs`); a bad chord already in prefs.json does not stop an unrelated change from saving.

## owner request 2026-11-06 {#released-only}

- refers-to: discover.rs :: unknown_family, lib.rs :: rediscover, snapshot, open, quit, prefs.rs :: Prefs::load, Usage::load
- kind: decision
- logged: 2026-11-06
- A. FormTray no longer adopts apps that are not in the registry. unknown_family, the discovered entry, the portal-install adoption and the dynamic "more" category are gone; apps.json declares the More category itself. The owner saw Ollama Harness, deduplakit, TopNotch and DAMp in the tray because their bundle ids start with ai.nodemode. On macOS a bundle with a family prefix whose identifier is not in an app's list is still not a match.
- B. Only released apps are listed. An app is released when its opens time has passed or FormPortal's catalogue has a published release for it; formtray itself is never listed. open and quit refuse an id that is not released with NotFound.
- C. The opening view is widgets (default and invalid-value fallback). Installs saved before layout 2 move default_view apps to widgets, rename formslide to formdeck and formranker to formbench in hidden, pinned, widget tiles and usage, then save with layout 2. The default board is formvis, formcut, formwav, formdeck, formlit, formmd, formvfx, formpdf.
- D. form_name returns the registry display name unchanged for family apps (form.md, FormVis); it lowercases only when there is no registry entry.
- why: the owner's request of 2026-11-06, so the tray shows only the released Form family.

## hosted launch 2026-11-06 {#hosted-launch}

- refers-to: launch.rs :: open, HOSTED_FLAG, HOSTED_ENV, HOSTED_ENV_VALUE
- kind: decision
- logged: 2026-11-06
- Apps opened from FormTray should stay out of the Dock. macOS lets only an app hide its own Dock icon (Accessory activation policy), so FormTray cannot do it from outside; it signals the app instead and family apps honour the signal in their own code.
- An app that is not running is started with the argument `--formtray-hosted` and the environment variable `FORMTRAY_HOSTED=1`. On macOS: `open --env FORMTRAY_HOSTED=1 <path> --args --formtray-hosted`, or `open -b <id> --env FORMTRAY_HOSTED=1 --args --formtray-hosted`. If that exits non-zero (older macOS without `open --env`), the same call is retried without `--env`, then the plain `open`, one target after another in the existing order (path, then each identifier). Linux and Windows spawn the program directly with the argument and the variable.
- An app that is already running is only focused: on macOS a plain `open` with no flag, elsewhere the existing window focus. The names are public constants so the shell can reuse them.
- why: the owner's request of 2026-11-06, so apps opened from FormTray stay out of the Dock.

## formcompiler is not an app 2026-11-06 {#formcompiler-removed}

- refers-to: data/apps.json :: apps, excluded; tests/registry_and_settings.rs :: ORDER
- kind: removed-code
- logged: v0.13.0 · 2026-11-06
- The formcompiler entry and its icon pair (formcompiler.webp, formcompiler-light.webp) are gone, and "formcompiler" joined the excluded list so nothing can surface it. formcompiler is only the GitHub repository that compiles and releases builds; it is never downloaded or installed, so it is not a Form family app and is not listed, shown, scheduled, iconed or counted. The registry now holds 33 apps and the icon pack is 34 pairs (33 apps and FormTray itself). Mentions of formcompiler as the build and release pipeline stay.
- why: the owner's request of 2026-11-06, since formcompiler was shown as an app.

## extension host 2026-11-07 {#extensions}

- refers-to: src/extensions.rs :: portal_root, check, resolve, stamp, csp_for, file_for, headers_for, TYPES, PERMISSIONS, id_ok, local_ok, version_ok
- kind: decision
- logged: v0.15.0 · 2026-11-07
- A line-for-line port of the Form Extension Contract kit's `host/python/formext_host.py` (API 1), with its refusal messages word for word. Python's regexes are hand-written byte checks (ID 2 to 64 of `[a-z0-9-]` starting with a letter or digit, local ids 1 to 32, versions `N.N.N`); Python truthiness, `str()` and `!r` are `truthy`, `py_str` and `py_repr`, so a missing value prints `None` exactly as the kit does. Follows the kit as revised on 2026-11-07: a development extension takes its manifest version before the id and product tests (so a refused row shows its real version), an `entry` or `contributes` that is not an object counts as missing, and an `entry.ui` that is not text is refused with the entry.ui message. The API refusal is the kit's single line for any `api` other than "1", a missing one included: "it needs extension API 2; this FormTray offers API 1" (or "API None"), the wording the lead kept for all thirteen apps. `portal_root` is the kit's own copy (FORMPORTAL_ROOT trimmed), separate from `portal::root`, which keeps formtray's older reading for installed.json. Checked here: `cargo build -p formtray-cli`, and the kit's resolver and file_for against the CLI's output on 6 manifests (ready, wrong product, API 2, version mismatch, missing folder, bad id) and 16 file requests (symlinks, traversal, backslash, wrong type, upper-case suffix, refused extension): identical.
- refers-to: src/extensions.rs :: PERMISSIONS
- kind: decision
- logged: v0.18.0 · 2026-11-29
- `apps` joins the kit's six permissions: formtray's own permission for the action commands of `app.run` (frontend HASHOUT_LOG, extension host). It is the one place the list differs from the kit's resolver.
- refers-to: src/extensions.rs :: Request, mailbox, submit, take, answer, wait
- kind: rationale
- formtray has no MCP server and its launch-argument route carries no reply, so `formtray-cli extension_command` drops a request file in `<prefs dir>/extension-requests/<id>.json`; the shell's poller renames it to `.taken` and hands it to the window, which runs the command with the same consent rules and writes `<id>.result`. The CLI gives up after 8 s if nothing took the request (FormTray not running) and after 400 s overall. Writes go through `.tmp` and a rename.
- refers-to: cli/src/main.rs :: extensions_list, extension_command, extension_file
- kind: rationale
- The contract's agent tool names are the verbs. `extensions_list --json --base <prefix>` prints the window's listing (with `stamp`) and is what the Vite middleware serves at `/api/extensions`; `extension_file` prints the resolved path, type and headers for one file or exits 1, so the development server answers with the Rust resolver, not a second copy in TypeScript. The app version is the crate version, so `minimum_app` is compared with the workspace version.

## formtray.bat cli branch 2026-11-10 {#bat-cli}

- refers-to: ../formtray.bat :: cli branch, main flow
- kind: warning-context
- logged: v0.16.1 · 2026-11-10
- `formtray.bat cli ...` used to keep `shift`, `%1` to `%9` and `%errorlevel%` inside one parenthesised `if` block. cmd.exe expands every `%` variable of a block when the block is parsed, before `shift` has run, so the CLI received `cli list` instead of `list` and the batch file always exited 0. The branch is now `goto cli` to a `:cli` label below the main flow, so each line is parsed after the previous one has run. The main flow ends with `exit /b %errorlevel%` so it cannot fall into the label. Keep the cli body out of any parenthesised block. TRACED only: not run on Windows.
- refers-to: ../formtray.bat :: :cli; cli/src/main.rs :: main (a leading `cli` is dropped)
- kind: fix
- logged: v0.16.2 · 2026-11-10
- `%1` to `%9` are cmd's re-tokenised view of the command line: an unquoted `=`, `,`, `;` or tab split an argument and the script re-joined the pieces with a space, so `formtray.bat cli extension_command hello say "{\"text\":\"a=b\"}"` sent `{"text":"a b"}`, and a tenth argument was dropped. The cli branch now passes `%*`, the raw text, which `shift` does not change, so it still starts with `cli`; formtray-cli drops a first argument equal to `cli` (any case), which is not a command, so nothing else changes. CRLF kept. Checked on Linux: `formtray-cli cli where` and `CLI where` print the folder (exit 0), `cli nosuch` exits 2, `cli` alone prints help (exit 0). TRACED only for cmd: not run on Windows.
- refers-to: ../formtray.bat :: main flow (where curl, :wait, :nocurl, :ready), :ping
- kind: fix
- logged: v0.16.2 · 2026-11-10
- The main flow always started `npm run dev` and waited a fixed 3 s. Running `formtray.bat` again in the same console after quitting found the first Vite server still on port 5610 and printed Vite's "Port 5610 is already in use" (strictPort); on a cold start where Vite needed longer than 3 s the window could load before Vite listened. Now `:ping` asks `curl -s --max-time 1 http://localhost:5610/` (curl.exe ships with Windows 10 1803 and later); the server is started only when nothing answers, then the script polls up to 20 times a second apart before `cargo run`, like the bash launcher. Without curl it keeps the old start and 3 s wait. Still open: the server started with `start /b` is not stopped when the app quits (the bash launcher kills its process group); a PID from `netstat -ano` needs the localised State column or a port pattern that also matches client connections, so it is left for a check on Windows. CRLF kept. TRACED only: not run on Windows.

## quit on Windows 2026-11-10 {#quit-windows}

- refers-to: src/launch.rs :: quit, close_politely
- kind: fix
- logged: v0.16.2 · 2026-11-10
- Quit on Windows ended the app at once and lost unsaved work: sysinfo supports only `Signal::Kill` there, so `kill_with(Signal::Term)` returned None for every process and the loop fell through to `kill()` (TerminateProcess). Trigger: Quit from the Windows view, Stack, the tray, an extension's `app.quit` or `formtray-cli quit <id>`. Now each pid first gets `taskkill /PID <pid>` without `/F` (started with CREATE_NO_WINDOW so no console flashes), which posts a close message to the process's windows so the app can save or ask; only a pid for which taskkill fails (for example a process with no window) falls back to the old kill. No new dependency. Checked: `cargo check --target x86_64-pc-windows-gnu -p formtray-core` compiles; not run on Windows.

## settings changed outside the app 2026-11-10 {#reload}

- refers-to: src/lib.rs :: Engine::seen, stamp, reload_changed, new, open, set_prefs, note_view
- kind: fix
- logged: v0.16.2 · 2026-11-10
- `Prefs::load` and `Usage::load` ran only in `Engine::new`, and every save writes the whole in-memory struct. The shell keeps one Engine, so with FormTray running `formtray-cli hotkey summon ...` was never registered and was reverted by the app's next `set_prefs`, and `formtray-cli open` counts were lost at the app's next usage save. The engine now remembers the modification time of prefs.json and usage.json (`seen`), taken after loading and after each of its own saves, and `reload_changed` reloads a file whose time differs (prefs: rediscovering when `locations` changed) and returns true. The shell's poller calls it (src-tauri HASHOUT_LOG, #reload). Limits: a write from another process in the instant between the app's own save and its reading of the time, or within the file system's time resolution of the app's save, is not seen until the file changes again. Checked: `cargo test --locked -p formtray-core -p formtray-cli` passes; not run in the app.

## FormPortal's files record before a launch 2026-11-19 {#launch-record}

- refers-to: src/verify.rs :: Verdict, Cache, check, refusal · src/portal.rs :: Record, PortalState.records, Version.files · src/launch.rs :: open (guard) · src/lib.rs :: Engine::verified, Engine::open
- kind: decision
- logged: 2026-11-19
- On Linux and Windows Open ran whatever file sat at the recorded path. FormPortal (core/src/agents.rs `write_files_record`, core/src/state.rs `InstalledVersion.files`) writes `<root>/apps/<product>/<channel>/<version>.files.json` beside each install, format `formportal-files`, `files` mapping each path relative to the install folder (forward slashes) to the lowercase hex SHA-256 of its bytes, or `link:<target>` for a symlink, and records that file's path as `current.files` in `installed.json`. FormTray now reads `current.files` with the stable install (`PortalState.records`, keyed by family id, keeping the portal product id and version) and, just before spawning, `launch::open` calls a guard from `Engine::open` that runs `verify::check`. macOS returns earlier and never calls it.
- Verdicts: no install record, no `files` in it (FormPortal before the record existed), a program outside the recorded install folder (found by the search roots, installed another way) or a `files` path whose file is gone: Unrecorded, launched as before. The program's entry matches: launched. The entry differs, or the program is not listed: Changed. The program is gone: Missing. The record is not JSON, not `formportal-files`, or for another product or version: Unreadable. The last three refuse with one sentence through `LaunchError::Failed`, which the window shows as its toast and the command line prints, so the shell needed no change: "<Name> was not opened: its program file is not the one FormPortal installed. Install <Name> again with FormPortal." (or "is missing from the folder FormPortal installed it in", or "FormPortal's list of its files could not be read, so its program could not be checked").
- Speed: SHA-256 of a 150 MB file took 132 to 300 ms in a release build here (CPU with SHA extensions; slower without), 3.6 to 4.4 s in a debug build. `Cache` keeps each program's digest against its size and modification time for the engine's life, so only the first Open after FormTray starts (or after the file changes) hashes; later ones took 4 to 34 microseconds. The command line starts a new engine each time and hashes every time. Only the program file is checked, not the rest of the install folder.
- Checked: a scratch program against a temp FormPortal root with a made-up record (matching, changed, changed with the same size, missing program, no `files`, no install, record file gone, unreadable record, program outside the folder, unlisted file in the folder), and `formtray-cli open formcut` in a sandboxed HOME: matching started the program, changed printed the sentence, exit 1 and started nothing, no record started it. `cargo check --target x86_64-pc-windows-gnu -p formtray-core -p formtray-cli` compiles; not run on Windows.

## documents state what the tree holds 2026-11-19 {#doc-counts}

- refers-to: README.md "Released apps" tile and "Tested" line, NOTICE.md Dependencies, demo/README.md "What it shows", this file's Org-navi-map
- kind: decision
- logged: 2026-11-19
- The documents gave counts that had drifted: README and NOTICE said a 34-app icon pack, demo/README said 35, README said 6 categories and 17 Rust tests, and the Org-navi-map said 23 apps. core/data/apps.json holds 33 apps in 7 categories (More holds FormTools), `frontend/public/apps` holds 34 dark and light pairs (the 33 apps plus FormTray's own icon), and the test files hold 25 `#[test]` functions (core/tests 18, cli/tests/launch_linux.rs 7, the last Linux only). The sentences now name where the thing lives (`core/data/apps.json`, `core/tests/`, `cli/tests/`, "the family icon pack") and state no number, because apps.json is the owner's dated release schedule and gains an entry with each wave; the README category tile now lists all seven categories.
- Left as written: the v0.9.7 tests entry ("the 23 apps") and the frontend log's icon-pack entries (23 files, 35 apps), which record what was true when they were logged; CHANGELOG history.
- core/data/apps.json is unchanged by this commit.

## the test runner 2026-11-23 {#test-runner}

- refers-to: ../formtray_test, ../formtray_test.bat; ../formtray and ../formtray.bat :: test branch; ../.github/workflows/ci.yml :: job test; ../docs/TESTING.md
- kind: decision
- logged: v0.18.0 · 2026-11-23
- `./formtray test [layer] [rest]` runs the tests by layer: `unit` is `npx vitest run` in `frontend` (tests in `frontend/tests/unit/<lane>/`), `native` is `cargo test --locked -p formtray-core -p formtray-cli` (tests in `core/tests/` and `cli/tests/`). No layer or `all` runs both and exits 1 when either failed; the rest of the line goes to the runner; an unknown layer exits 2 with a sentence. The helper sits beside `formtray_oc_install` and `build_app` because this repository has no `setup/` folder. It does not use `set -e`, so a failing unit layer still lets the native layer run. It refuses with the install sentence when `frontend/node_modules` is missing and names rustup when cargo is missing; it installs nothing itself.
- The launcher's test branch comes before the cli branch and before the cargo and node_modules checks of the main flow, so the unit layer runs on a machine without Rust. `formtray.bat` hands over to `formtray_test.bat` without `call`, so control does not return and the exit code is the helper's; it passes `%*`, which still starts with `test`, and the helper drops a first argument equal to `test`. CRLF kept in `formtray.bat`. TRACED only for cmd: not run on Windows.
- The CI job `test` installs the interface with `npm ci` and runs the two layers as two named steps, so the failing step names the layer. A defect a test finds stays in the tree as `it.fails` in vitest or `#[ignore = "DEFECT: ..."]` in Rust (Rust has no strict expected failure; `./formtray test native -- --ignored` runs them).
- Checked on Linux: `./formtray test nope` exits 2; `./formtray test unit` starts vitest; `./formtray test native` passes.

## FormPortal's apps folder 2026-12-15 {#portal-paths}

- refers-to: src/formportal_paths.rs; src/portal.rs; src/lib.rs :: rediscover
- kind: decision
- logged: v0.21.0 · 2026-12-15
- `portal_root()`, `apps_folder(product)` and `install_path(product, channel)` follow FormPortal's own rule (formportal core/src/portal.rs): `app_folders[product]`, then `apps_folder`, then `<root>/apps`, blank values ignored. An app FormPortal did not record but that sits in that folder under its id is found too (formVFX #57: a custom apps folder was never searched).

## the list of saved keys 2026-12-21 {#known-keys}

- refers-to: src/form_secrets.rs :: known, note, get, set, delete; src/providers.rs :: rows
- kind: decision
- logged: v0.22.0 · 2026-12-21
- Opening Settings used to read every provider's key from the keychain only to say whether one was saved, which on macOS can ask for a password once per key. `known` answers from `keys.json` in the data folder: names and the last four characters, never a value. A value shorter than 12 characters keeps no ending.
- The first call after the update asks the store for its names once, so keys saved earlier still show; their endings fill in when each key is first used. If the store does not answer, no list is written and the next call asks again.
- A key read or set stays in memory until the program ends, so one session asks the keychain at most once per key. `migrate_plain` still checks the store itself, not the memory. A key changed by another program while FormTray runs is seen after a restart.

## the key store 2026-12-15 {#secrets}

- refers-to: src/form_secrets.rs; src/ops.rs :: configure_secrets
- kind: decision
- logged: v0.21.0 · 2026-12-15
- form_secrets.rs follows the family's form_secrets.py line by line: the system keychain through `keyring` first (service `formtray`, a `.names` entry with names only); only when no keychain answers, AES-GCM in a 0600 `secrets.sealed` in the data folder with its key in the config folder, never beside it, and `configure` refuses when the two are the same folder; on Android the data key comes from the app, unwrapped by the Android Keystore, and there is no key file. A value that fails to decrypt is an error, never "no key"; a failed write changes nothing; plain legacy values are sealed on first read and the plain copy removed. Values never reach a log, an error message or a child process.
- On Linux `keyring` reaches the Secret Service through `async-secret-service` with `async-io` (zbus, pure Rust), not `sync-secret-service`: that one links `libdbus-sys`, which needs the `dbus-1` development package at build time, so CI's `cargo check` and `cargo test` and a Linux release build without `libdbus-1-dev` stopped. The calls stay synchronous to the code here; `keyring` blocks on the async ones itself.

## providers, the assistant and agents 2026-12-15 {#providers}

- refers-to: src/providers.rs; src/dock.rs; src/ops.rs; src/prefs.rs :: providers, assistant, desktop_titlebar
- kind: decision
- logged: v0.21.0 · 2026-12-15
- `providers` in prefs.json is the family's shape: `active` and `list` of presets and custom entries, each with `key_ref`; the key itself is only in the key store. OpenCode is `https://opencode.ai/inference/openai/v1`; a saved `/zen/v1` address keeps working. OpenCode picks `/responses` for `gpt-` models, `/messages` for models its list marks Anthropic-compatible, else chat completions; Anthropic uses Messages; every other preset chat completions. Plain http is allowed for loopback addresses, for the editable Ollama and LM Studio presets at any address, and on Android for any address, since Ollama often runs on another computer there.
- `ops::plan` runs under the engine lock and returns a `Plan`; `ops::finish` does the network part after the lock is released, so the shell and the Android app never hold the engine during a request.
- The agent list (`dock::ENTRIES`) is Claude Code, Codex, OpenCode, Grok Build, Cursor (`cursor-agent` or `cursor`), Antigravity, Ollama and the providers. On Android only the providers and Ollama by its address come from here; the Android app adds the agents Termux reports. `start("terminal")` opens a terminal in the home folder for Window, Open Terminal.
- `packages` answers each app's identifiers, which on Android are its package names, so the app can tell which Form apps are installed.
