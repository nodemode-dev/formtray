# Agents and MCP

FormTray has **no MCP server** and no agent dock. Agents reach it in three other ways: the command line `formtray-cli`, the Assistant inside Settings, and the Agents section of Settings, which starts agent programs for the person. A skill for agents that work on FormTray's code lives in `.claude/skills/formtray-harness/`.

## Layout

| Path | What lives there |
|---|---|
| `cli/src/main.rs` | `formtray-cli`, the agent route: list, open, quit, hotkeys, updates, extensions; see [Command Line](Command-Line) |
| `frontend/src/views/model.ts` | Settings, Language model, Agents and Assistant |
| `core/src/providers.rs` | Providers (OpenCode, OpenCode Go, Anthropic, OpenAI, xAI, Google, OpenRouter, Ollama, LM Studio and OpenAI-compatible addresses), the chosen model and the Assistant switch |
| `core/src/form_secrets.rs` | Keys in the system keychain, or an encrypted file whose key lives apart; on Android sealed by the Android Keystore |
| `core/src/dock.rs` | Finding Claude Code, Codex, OpenCode, Grok Build, Cursor, Antigravity and Ollama, and starting them in a terminal in the home folder |
| `frontend/src/app-commands.ts` | The command list the Assistant may run (every command not marked `assistant: false`) |
| `.claude/skills/formtray-harness/` | The harness skill and its sub-skills (`android`, `command-line`, `menus-and-titlebar`, `providers-and-assistant`) |

## How it works

**The Assistant** is off by default. Turned on in Settings, it sends the person's words to the chosen provider with FormTray's own menu commands offered as tool calls (open an app, open a view, go to a Settings section), runs the ones the model picks and says what it did. Commands that edit text, close windows or quit are marked `assistant: false` and never offered.

**Settings, Agents** lists the agent programs found on the computer and starts one in a terminal in the home folder; the rest appear under Not found with how to install them. Window, Open Terminal opens a plain terminal. On Android the list is the providers, Ollama by its address, and the agents Termux reports (Claude Code, Codex, OpenCode, Grok Build); Cursor and Antigravity have no Android build.

**Outside agents** (Claude Code, Codex, OpenCode, Grok Build, Cursor, Antigravity) use FormTray through a shell: `./formtray cli list --json`, `./formtray cli open <app>` and the rest. There is nothing to register in a client's MCP settings.

**Network.** FormTray reaches the network only when the person lists a provider's models or asks the Assistant, and then only that provider's address. The one exception is the Agents list: when FormTray starts and when Settings opens, if there is no Ollama program, it checks whether Ollama answers at its address, which is this computer unless the person changed it. A key is sent only to its provider.

## The contract

1. Anything the Assistant can do must be a command in the one list; it never gets a private path.
2. Mark commands the Assistant must not run with `assistant: false`.
3. Keys only through `core/src/form_secrets.rs`.
4. If an MCP server is ever added, it must wrap the same engine calls the command line uses.

## Related

[Command Line](Command-Line) · [Manual: Settings](Manual-Settings) · [Android](Android)
