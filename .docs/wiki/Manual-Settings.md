# Manual: Settings

Open Settings with Mod+, (Cmd on a Mac, Ctrl elsewhere), Settings... in the tray menu, or File, Settings. The tabs on the left, or the Go menu, jump to each section; the arrow under the tabs folds them to icons. Changes apply at once.

## General

- **Opens with:** the view FormTray shows when it starts (Switcher, Stack, Apps, Windows or Widgets).
- **Open at login:** off by default. FormTray then waits in the menu bar or tray until a hotkey or its icon calls it.
- **Interface size:** 75, 90, 100, 110, 125 or 150%, or Custom from 50 to 200%. Mod with + and - change it, and Mod+0 goes back to 100%.
- **Use the desktop's titlebar** (Linux): off, FormTray draws one titlebar with the menus in it; on, the desktop's own titlebar with the menus in a row under it. Settings opens again at once to apply it.
- **Add to the applications menu (AppImage)** (Linux AppImage): FormTray keeps an entry for itself in your applications menu; turning it off removes the entry.

## Appearance

- **Theme:** 26 themes, light and dark; FORM-DARK is the default and AMOLED Black is true black. If you used FormTray before 0.20.0 you keep "Light or dark with the system (earlier look)" until you pick a theme.
- **Accent colour:** used for switches and the selected category; Default puts FormTray's pink back. Text on it turns black or white so it stays readable.

## Language model

Choose a **Provider**: OpenCode, OpenCode Go, Anthropic, OpenAI, xAI, Google, OpenRouter, Ollama, LM Studio, or Add and use your own OpenAI-compatible **Address**. Then the **Model** (type one, or List models), and the **Key, if it needs one** (Paste a key, Keep key, Remove key). Keys are kept in your system's keychain, or in an encrypted file whose key is kept apart when there is no keychain. Settings shows a kept key's last four characters once it has been used. FormTray goes on the network only when you list a provider's models or ask the assistant, and only to that provider. The one exception: when it starts and when Settings opens, if there is no Ollama program, it checks whether Ollama answers at its address, which is this computer unless you changed it.

## Agents

Claude Code, Codex, OpenCode, Grok Build, Cursor, Antigravity and Ollama, each marked Found or Not found. Start opens a found one in a terminal in your home folder; Not found ones say how to install them. Window, Open Terminal opens a plain terminal. On Android the list shows what Termux reports.

## Assistant

Off by default ("The assistant is off."). Turn it on and Ask the assistant in plain words: it runs FormTray's own menu commands (open an app, a view, a Settings section) and says what it did. It never edits text, closes windows or quits.

## Demos

Three demos, each in its own window on sample apps: Overview, Switcher and hotkeys, Widgets and layout. Nothing is launched and your apps and settings are not changed.

## Apps

Every Form app with its place on this computer ("Open now", its folder, or "Not found on this computer"), a **Show** switch to hide it from every view, and **In menu bar** (Pinned on Android) to keep it in the tray menu, the Android notification and the widget.

## Where to look

One folder per line, for apps kept outside the usual places. **Find apps again** looks now. (Not on Android.)

## Hotkeys

Each action with its keys; see [Manual: Menus and hotkeys](Manual-Menus-and-Hotkeys). On Wayland a note lists the `formtray --view` commands to bind instead. (Not on Android.)

## About

FormTray's version and the glass material in use, the copyright and licence, the third-party notices, and **Check for updates in FormPortal**.

## Related

[User Manual](User-Manual) · [Agents and MCP](Agents-and-MCP)
