# Architecture

FormTray is one Rust engine with three hosts. The engine (`formtray-core`) knows the Form family's apps, finds which are installed, opens, focuses and quits them, tracks what runs, and keeps preferences and hotkeys. The desktop shell (`src-tauri/`) owns the engine in-process and exposes it to the interface through Tauri commands; the command line (`cli/`) links the same crate; the Android app links it as `libformtray_android.so` and calls it through JNI. The interface (`frontend/`) is the same code on desktop, Android and in a browser preview, and talks to whichever host it runs in through `frontend/src/bridge.ts`. There is no server and no port in a release build.

## Top-level folders

| Path | What lives there |
|---|---|
| `Cargo.toml` | The workspace (`core`, `cli`, `src-tauri`, `android/native`) and its shared version |
| `core/` | The engine crate `formtray-core`; the app registry `core/data/apps.json`; tests in `core/tests/` |
| `cli/` | `formtray-cli` (`cli/src/main.rs`), tests in `cli/tests/` |
| `src-tauri/` | The Tauri 2 shell: panels, glass, tray and menu bar menu, global hotkeys, single instance, autostart, Settings window |
| `frontend/` | The interface (Vite on 5610): views in `frontend/src/views/`, the command list in `frontend/src/commands.ts` and `frontend/src/app-commands.ts`, extension host in `frontend/src/ext/`; tests in `frontend/tests/` |
| `android/` | The Android app (Kotlin) and `android/native/`, the engine crate for Android |
| `demo/`, `demos/` | Browser demos that run the real views with no install |
| `setup/` | `setup/build_android`, the notices scripts and their tests |
| `docs/` | `docs/EXTENSIONS.md`, `docs/TESTING.md`, README images |
| `assets/` | The app icon and icon sources |
| `.claude/skills/formtray-harness/` | The skill for agents working on FormTray |

## How an action flows

1. A click in a view, a menu item, a hotkey or the Assistant runs a command from the one command list (`frontend/src/commands.ts`).
2. The command calls the host through `frontend/src/bridge.ts`: on the desktop a Tauri command in `src-tauri/src/lib.rs` (`open_app`, `quit_app`, `set_prefs`, `set_hotkey`, `engine` and others); on Android `FormtrayAndroid.invoke`, which `android/app/src/main/java/ai/nodemode/formtray/MainActivity.kt` passes to the engine's `call` over JNI; in a plain browser, sample data.
3. The engine (`core/src/lib.rs`, `core/src/ops.rs`) changes its state: for an open, `core/src/launch.rs` starts the app (after `core/src/verify.rs` checks a FormPortal-installed program against FormPortal's SHA-256 list on Linux and Windows) and records it as used.
4. The host returns a fresh snapshot (apps, running state, preferences, updates) and every view redraws from it, so recents and running dots agree everywhere. The tray menu is rebuilt from the same snapshot.

## The contract

1. The engine is the only owner of state. Views render a snapshot and send commands; they never keep a second copy of preferences or running state.
2. Every user action is a command in the one list, so the menus, shortcuts, Android's menu row and the Assistant stay in step.
3. A new Form app is one entry in `core/data/apps.json`; it shows only once its release wave opens or FormPortal's catalogue lists it as released.
4. FormTray reads FormPortal's data and never writes it, and reaches the network only for a language model provider the person chose, or to check for the Agents list whether Ollama answers at its address.

## Related

[Engine](Engine) · [Interface](Interface) · [Desktop Shell](Desktop-Shell) · [Android](Android)
