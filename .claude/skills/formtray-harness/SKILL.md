---
name: formtray-harness
description: "Operates FormTray, the launcher for the Form family of apps, through its command line and its settings. Use whenever the user mentions FormTray, the Form apps' tray or dock icon, opening, listing or quitting Form apps from one place, FormTray's hotkeys, the Switcher, Stack, Apps, Windows or Widgets views, FormTray's Settings, its menus and titlebar on macOS, Linux or Windows, its language model providers and assistant, its agent list, or FormTray on Android with its notification, Quick Settings tile and Home screen widget. Not for changing FormTray's own source code (read CLAUDE.md and the HASHOUT logs) and not for installing or updating apps, which FormPortal does."
license: Apache-2.0
compatibility: "The command line needs a built formtray-cli (./formtray cli builds it). FormTray has no MCP server."
---

# FormTray harness

FormTray is one dock or tray icon for every Form app: it finds the installed apps, opens, focuses and quits them, and shows them in five views (Switcher, Stack, Apps, Windows, Widgets). This skill is the operating manual for an agent that helps a person with FormTray. It does not change the app's code.

FormTray has no MCP server. An agent works through `formtray-cli` on a computer, and otherwise explains where a setting is.

## Layout

```
formtray-harness/
  SKILL.md                         you are here, the router
  sub-skills/
    command-line/                  list, open, quit, hotkeys, updates, where
    providers-and-assistant/       language model providers, keys, the assistant, the agent list
    menus-and-titlebar/            where the menus and window controls are on each platform
    android/                       FormTray on Android: the window, notification, tile, widget, Termux
```

A path inside a `SUB-SKILL.md` is relative to that sub-skill's folder.

## Routing

| The person wants | Load |
| --- | --- |
| a list of Form apps, which are installed or open, to open or quit one, hotkeys, updates seen by FormPortal, where settings live | `sub-skills/command-line/SUB-SKILL.md` |
| a language model provider, a key, their own OpenAI-compatible address, the assistant, Claude Code, Codex, OpenCode, Grok Build, Cursor, Antigravity or Ollama in Settings, Agents | `sub-skills/providers-and-assistant/SUB-SKILL.md` |
| the menu bar, the titlebar, Use the desktop's titlebar, window buttons, shortcuts | `sub-skills/menus-and-titlebar/SUB-SKILL.md` |
| FormTray on a phone, tablet or Android desktop, the notification, the Quick Settings tile, the Home screen widget, agents in Termux | `sub-skills/android/SUB-SKILL.md` |

## Rules for every task

- Name apps as the person sees them: FormVis, form.md, FormPortal. An id (`formvis`, `formmd`) works anywhere a name does.
- Quitting an app ends its work. Ask before `quit` unless the person asked for it in those words.
- Never ask for a key in the chat. Keys are typed into Settings, Language model, and are sent only to that provider's address.
- Installing and updating apps is FormPortal's job. FormTray only says what FormPortal has seen.
- It is "Grok Build" everywhere.
