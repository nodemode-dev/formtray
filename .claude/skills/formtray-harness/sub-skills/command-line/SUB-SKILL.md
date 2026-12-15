---
name: command-line
description: "FormTray's command line, formtray-cli: list the Form apps and which are installed or open, open or quit one, show or change a hotkey, show the updates FormPortal has seen, and print the settings folder. Use when the person wants any of these done from a terminal or by an agent on their computer."
---

# The command line

Run it from the repository with `./formtray cli [command]` (it builds `target/release/formtray-cli` when the sources are newer), or run an installed `formtray-cli` directly.

| Command | What it does |
| --- | --- |
| `list` | every released Form app with installed, open and where it is; `list --json` for the same as JSON |
| `open [app]` | opens or brings forward an app; `[app]` is an id or a name, for example `formcut`, `FormVis`, `form.md` |
| `quit [app]` | asks an open app to quit; ask the person first |
| `hotkeys` | each FormTray action and its chord |
| `hotkey [action] [chord]` | sets one, for example `hotkey summon Control+Alt+Super+KeyF`; a chord the system already uses is refused with its owner's name |
| `updates` | the updates FormPortal has seen for installed apps, as `id from -> to` |
| `where` | the folder that holds `prefs.json` and `usage.json` |

## Reading the answers

- "is not installed on this computer": FormTray found no copy. FormPortal installs it; FormTray also looks in the folders under Settings, Where to look.
- "does not match FormPortal's record": on Linux and Windows an app FormPortal installed opens only when its program matches FormPortal's list of its files. Reinstall it in FormPortal.
- A hotkey error names what holds the chord (Spotlight, the Windows app switcher). Pick another.

## Not on Android

Android has no command line for FormTray. Use the window, the notification or the widget there (see the android sub-skill).
