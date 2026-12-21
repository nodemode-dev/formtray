# FormTray

FormTray is the Form family's launcher: one dock or taskbar icon for every released Form app. It lists the family's apps, finds the ones installed on the computer, opens them, brings them forward, quits them and shows which are running, through five views (Switcher, Stack, Apps, Windows and Widgets) on system glass, with rebindable global hotkeys and no network access unless you ask a language model. A Rust engine (`core/`) holds the app registry, discovery, launching, running state, preferences and hotkeys; a Tauri 2 shell (`src-tauri/`) draws the panels, the tray or menu bar menu and the glass; a vanilla TypeScript interface (`frontend/`) draws the views; `formtray-cli` (`cli/`) runs the same engine from a terminal; and an Android app (`android/`) calls the same engine through JNI. FormTray installs nothing: FormPortal installs and updates apps.

**Current version:** v0.22.0 · **Stack:** Rust (stable) engine and Tauri 2 shell, vanilla TypeScript and Vite interface with no runtime dependencies, Kotlin Android shell with the engine over JNI · **Platforms:** macOS, Windows, Linux (X11 hotkeys; Wayland through desktop shortcuts), Android (14 and later, arm64), plus the interface in a browser with sample data

## Status at a glance

| Area | State |
|---|---|
| Engine: registry, discovery, open, focus, quit, running state, preferences, hotkeys | Stable, covered by the Rust tests in `core/tests/` and `cli/tests/` |
| The five views and Settings | Stable on macOS, Windows and Linux, released through FormCompiler |
| Global hotkeys | Working on macOS, Windows and Linux X11; **not available on Wayland**, where you bind `formtray --view <view>` in the desktop's own shortcuts |
| Glass | macOS 26 native glass, older macOS vibrancy, Windows acrylic, Linux solid themed panels |
| Extensions (Form Extension Contract, API 1) | Working · see [Extensions](Extensions) |
| Language model, Assistant and Agents in Settings | New in 0.21.0; the Assistant is off by default |
| Android app | New in 0.21.0, **in testing**: built by FormCompiler as an experimental extra · see [Android](Android) |
| MCP server | **None.** Agents use `formtray-cli` · see [Agents and MCP](Agents-and-MCP) |

## Where to go

- Using FormTray: the [User Manual](User-Manual)
- New machine or new contributor: [Getting Started](Getting-Started)
- How the parts fit: [Architecture](Architecture)
- Subsystems: [Engine](Engine) · [Interface](Interface) · [Desktop Shell](Desktop-Shell) · [Command Line](Command-Line) · [Extensions](Extensions) · [Demos](Demos)
- Agents and the assistant: [Agents and MCP](Agents-and-MCP)
- The Android app: [Android](Android)
- Conventions and CI: [Development Workflow](Development-Workflow) · releases: [Releasing](Releasing)
- Something broke: [Troubleshooting](Troubleshooting)

## Editing this wiki

The source of truth is the `.docs/wiki/` folder in this repository. Change pages there on a `docs/*` branch and merge them through a pull request. The `wiki` workflow (`.github/workflows/wiki.yml`) publishes `.docs/wiki/` to the GitHub wiki on every push to `main` that touches it, and can be run by hand. Direct edits in the GitHub wiki UI are overwritten by the next publish. The GitHub wiki must have one page created by hand once, in the GitHub UI, before the first publish can clone it.

Formatting rule for every page: no emoji anywhere, no em dash (use an interpunct `·`, a comma, a colon or parentheses), versions written with dots, real paths.
