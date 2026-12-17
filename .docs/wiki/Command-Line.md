# Command Line

`formtray-cli` (`cli/src/main.rs`) runs the same engine as the window, without opening a window. It is how scripts and agents use FormTray: FormTray has no MCP server. `./formtray cli ...` builds it in release mode when needed and runs it; on Windows, `formtray.bat cli ...`.

## Commands

| Command | Does |
|---|---|
| `list [--json]` | Every Form app with whether it is installed, running or not found, and where; `--json` prints the app records |
| `open <app>` | Opens an app, or brings it forward when it runs |
| `quit <app>` | Quits an app |
| `hotkeys` | The current hotkey table, one action per line |
| `hotkey <action> <chord>` | Sets a hotkey, for example `hotkey summon Control+Alt+Super+KeyF`; a clash is refused with the reason (exit 1) |
| `updates` | Updates FormPortal has seen for installed apps (read only, no network) |
| `where` | The folder where FormTray keeps its preferences |
| `extensions_list [--json]` | The extensions FormTray sees: id, name, version, source, state, commands |
| `extension_command <id> <command> [args-json]` | Runs an extension's command in the open FormTray window |
| `extension_file <id> <version> <path>` | Where an extension file is, for the development server (JSON; exit 1 if refused) |

`<app>` is an id or a name: formcut, FormVis, form.md. Hotkey actions are `switcher`, `summon`, `view-switcher`, `view-stack`, `view-apps`, `view-windows` and `view-widgets`. With no command or `help`, it prints the help and exits 0; an unknown command exits 2.

## How it works

Each call makes a fresh `Engine`, so it reads the same prefs.json and usage.json in the preferences folder (`where` prints it) that the window uses; a running window notices the change. An `open` from the command line counts as a use, as from the window.

## The contract

1. A command-line verb is a thin wrapper over an engine call; no logic lives in `cli/src/main.rs` that the window lacks.
2. Output meant for programs has a `--json` form; human output is plain text.
3. `cli/tests/` covers the program's behaviour (`cli/tests/cli_program.rs`) and Linux launches (`cli/tests/launch_linux.rs`).

## Related

[Engine](Engine) · [Agents and MCP](Agents-and-MCP)
