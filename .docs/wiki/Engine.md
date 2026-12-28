# Engine

`formtray-core` (`core/`) is the part of FormTray that knows things and does things: which Form apps exist, which are installed and where, how to open, focus and quit them, which are running, what the person has pinned, hidden and arranged, the hotkey tables, the language model providers and the extensions FormPortal installed. The desktop shell, the command line and the Android app all link this one crate, so they behave the same.

## Layout

| Path | What lives there |
|---|---|
| `core/data/apps.json` | The registry: `categories`, `excluded` and one entry per app (`id`, `name`, `category`, `hue`, `icon`, `identifiers`, `names`, `opens`) |
| `core/src/registry.rs` | Reads the registry; the release gate (an app shows once its `opens` time has passed or FormPortal lists it as released) |
| `core/src/discover.rs`, `core/src/identity.rs` | Where to look for installed apps, and reading each app's bundle identifier and name |
| `core/src/formportal_paths.rs`, `core/src/portal.rs` | FormPortal's folders and its installed.json record, catalogue and updates (read only) |
| `core/src/verify.rs` | On Linux and Windows, checks a FormPortal-installed program against FormPortal's SHA-256 file list before starting it |
| `core/src/launch.rs` | `open` (with `--formtray-hosted` and `FORMTRAY_HOSTED=1`) and `quit` |
| `core/src/running.rs` | The running-state watcher |
| `core/src/prefs.rs` | Preferences (prefs.json in the config folder) and usage (usage.json): default view, pins, hidden apps, extra locations, widgets, hotkeys, theme, accent |
| `core/src/hotkeys.rs` | Default hotkeys per system, the reserved chords each system keeps, and chord checking |
| `core/src/providers.rs`, `core/src/form_secrets.rs` | Language model providers, the Assistant switch, and the family key store |
| `core/src/dock.rs` | Finding and starting agent programs (Settings, Agents) |
| `core/src/extensions.rs` | Extensions installed by FormPortal: manifests, version checks |
| `core/src/ops.rs` | `call(engine, cmd, args)`, the command entry the Android app and the shell's `engine` command use |
| `core/src/lib.rs` | `Engine`: state, `touch`, `rediscover`, `set_hotkey`, `refresh_running`, snapshots |
| `core/tests/` | Registry and settings, hotkeys, launching, identity, family and extension contract tests |

## How it works

At start the engine reads the registry and preferences, then looks for every app: FormPortal's install record first, then the search roots of the system plus the folders listed under Settings, Where to Look, matching each bundle by every identifier and name the app has shipped under. Unreleased and non-family apps never show. Opening an app resolves its program, verifies it when FormPortal installed it (on Linux and Windows; macOS does not make this check), starts it with the hosted flag (or focuses it when it already runs), and records the use for Recent. A watcher refreshes running state, and every host asks for a snapshot after a change.

Hotkeys come from `core/src/hotkeys.rs`: seven actions (`switcher`, `summon` and `view-switcher` to `view-widgets`) with defaults per system that avoid each system's reserved chords. `set_hotkey` refuses a chord that clashes with a reserved one or another action, with the reason.

## The contract

1. A new app is a registry entry, never code. Its `identifiers` and `names` list every name it has shipped under, so older installs are still found.
2. FormPortal's files are read, never written.
3. A refusal (unverified program, reserved chord, unknown app) is an error with a reason the person can act on, never a silent skip.
4. Keys go through `core/src/form_secrets.rs` only.

## Gotchas

- prefs.json and usage.json are re-read when another process (the CLI) changed them (fixed in 0.16.2); keep writes through `Prefs` so the stamps stay right.
- Android has no program paths: there the shell resolves apps by package name and the engine's quit is refused, because Android does not let one app close another.

## Related

[Architecture](Architecture) · [Command Line](Command-Line) · [Desktop Shell](Desktop-Shell)
