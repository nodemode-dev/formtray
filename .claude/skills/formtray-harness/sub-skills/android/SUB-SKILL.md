---
name: android
description: "FormTray on Android: the window and its menu row, the notification, Quick Settings tile and Home screen widget that stand in for the tray, how Form apps are found and opened on the device, and agents in Termux. Use when the person uses FormTray on a phone, tablet or Android desktop, asks where the tray went, why Quit does nothing, why no app shows as open, or how to start Claude Code, Codex, OpenCode or Grok Build there."
---

# FormTray on Android

Android 14 or newer, arm64. The app is the same window and the same engine as on a computer.

## The tray, on Android

Android has no tray, so three things do its work:

- A notification in the shade: how many Form apps are on the device, the first two pinned apps as Open buttons, and Switcher. Tapping it opens FormTray. Android asks once whether FormTray may post it; if it was swiped away, opening FormTray posts it again.
- A Quick Settings tile, FormTray: add it from the Quick Settings editor; one tap opens the Switcher.
- A Home screen widget, FormTray: four pinned apps, one tap each, and the FormTray mark to open the window.

Pinned apps come from Settings, Apps, the Pinned column (In menu bar on a computer). With none pinned, the most recently used apps fill the slots.

## Apps on the device

- An app is found when its Android package is installed. Opening it counts as using it, from the window, the notification or the widget.
- An app shows as open only when its engine answers FormTray, which needs both apps signed with the same key. Debug builds show nothing as open.
- Quit says Android does not let one app close another; close it from Recents.
- Hotkeys, Where to look and Open at login do not exist on Android and are not shown.
- Updates opens FormPortal if it is installed.

## Agents in Termux

Settings, Agents lists the providers, Ollama by its address, and Claude Code, Codex, OpenCode and Grok Build when Termux has them on its PATH. Two steps, once:

1. Allow FormTray to run commands in Termux (Android settings, Apps, FormTray, Permissions, Additional permissions, Run commands in Termux environment). FormTray asks for it the first time Agents is shown.
2. In Termux, add `allow-external-apps=true` to `~/.termux/termux.properties`, then run `termux-reload-settings`.

Until both are done, Agents shows these steps and Check again. Start opens the agent in Termux.

## Keys

Provider keys are sealed with a data key that the Android Keystore protects. If that key cannot be opened, FormTray says so and does not start; it never makes a new key in its place. Clearing the app's storage starts over without the saved keys.
