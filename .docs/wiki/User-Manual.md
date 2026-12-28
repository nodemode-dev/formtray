# FormTray User Manual

This manual is for the person using FormTray v0.22.2. FormTray puts every Form app you have behind one icon: you switch between them, open them, see what is running, and arrange your own board of tiles. It never installs or updates apps (FormPortal does that) and it does not go on the network unless you ask a language model.

## Chapters

| Area | Page |
|---|---|
| The five views: Switcher, Stack, Apps, Windows, Widgets | [Manual: The views](Manual-Views) |
| The tray or menu bar menu, the window menus, hotkeys and keys | [Manual: Menus and hotkeys](Manual-Menus-and-Hotkeys) |
| Every section of Settings, including the Language model, Agents and the Assistant | [Manual: Settings](Manual-Settings) |
| Phones, tablets, the notification, the Quick Settings tile and the widget | [Manual: Android and touch](Manual-Android-and-Touch) |
| Extensions | [Extensions](Extensions) |
| The command line | [Command Line](Command-Line) |
| When something goes wrong | [Troubleshooting](Troubleshooting) |

## Getting started

1. Install FormTray from formai.tools or through FormPortal, and start it. On macOS it sits in the menu bar and the Dock; on Windows in the taskbar's tray; on Linux in the tray.
2. Pin FormTray to your Dock or taskbar in place of the separate Form app icons.
3. Press the Switcher hotkey (Option+Tab on macOS, Alt+` on Windows and Linux) and keep holding the modifier; tap the key to move along the strip and let go to open the app.
4. Open Settings (Cmd or Ctrl+,) to choose the view FormTray opens with, your theme, your hotkeys, and which apps show.

## Common tasks

**Open an app you have not used yet.** Open the Apps view, type part of its name in Search apps, and press Enter.

**Keep your favourite apps one click away.** In Settings, Apps, tick In menu bar (Pinned on Android) for each. Pinned apps that are not open appear in the tray menu.

**Build your own board.** Open Widgets, choose Edit board, add apps, set each tile's size, make a group, and choose Done.

**Quit an app.** Use Quit on its card in Stack or Windows.

**FormTray cannot find an app.** Settings, Where to look: add the app's folder, then Find apps again.

**Make the panels bigger.** Cmd or Ctrl with + and -, or Settings, General, Interface size (50 to 200%).

## Desktop differences

- **macOS:** the menus are only in the menu bar at the top of the screen; Settings keeps the traffic lights. macOS 26 shows the Glass material, older versions vibrancy.
- **Windows:** acrylic panels; Settings draws its own titlebar with the menus.
- **Linux:** solid themed panels; Settings draws its own titlebar unless Settings, General, Use the desktop's titlebar is on. Global hotkeys work on X11; on Wayland bind `formtray --view apps` (or another view) in your desktop's keyboard settings.

## Related

[Home](Home) · [Getting Started](Getting-Started)
