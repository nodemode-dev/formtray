# Manual: Menus and hotkeys

Mod means Cmd on a Mac and Ctrl elsewhere.

## The tray or menu bar menu

Click FormTray's icon in the menu bar (macOS) or the tray (Windows, Linux):

- **Open now:** the Form apps running, in launch order; click one to bring it forward.
- Your pinned apps that are not open.
- **Switcher, Stack, Apps, Windows, Widgets:** open that view.
- **Extensions:** each extension's commands, then Extensions Panel, Reload Extensions and Manage in FormPortal.
- **Demos:** the three demos.
- **Interface Size:** Zoom In, Zoom Out, Actual Size.
- **Check for Updates...:** opens FormPortal's updates.
- **Find Apps Again:** looks for installed apps again.
- **Settings...** (Mod+,), **Open at Login** (a tick), **Quit FormTray** (Mod+Q).

## The window menus

On macOS these are in the menu bar at the top of the screen. On Windows and Linux they are in the Settings window's titlebar. On Android they are a row at the top of every page. On Windows and Linux, Alt or F10 reaches the menus, Alt with a menu's first letter opens it, the arrow keys, Home, End and first letters move, and Escape closes.

| Menu | Items |
|---|---|
| File | Settings (Mod+,), Find Apps Again, Check for Updates in FormPortal, Close Window (Mod+W), Quit FormTray (Mod+Q; not on macOS, where the FormTray menu has Quit; not on Android) |
| Edit | Undo (Mod+Z), Redo (Mod+Shift+Z), Cut (Mod+X), Copy (Mod+C), Paste (Mod+V), Select All (Mod+A) |
| View | Switcher, Stack, Apps, Windows, Widgets; Zoom In (Mod+=), Zoom Out (Mod+-), Actual Size (Mod+0) |
| Apps | All Apps, then Open and each installed app's name |
| Go | General, Appearance, Language Model, Agents, Assistant, Demos, Apps, Where to Look, Hotkeys, About (the Settings sections; Where to Look and Hotkeys are not on Android) |
| Window | Minimise (Mod+M on macOS), Maximise or Restore, Close Window, Open Terminal (not on Android) |
| Help | Demo: Overview, Demo: Switcher and hotkeys, Demo: Widgets and layout, About and Licences |

## Global hotkeys

They work from any app. Change them in Settings, Hotkeys.

| Action | macOS | Windows | Linux (X11) |
|---|---|---|---|
| Switcher (hold, then tap) | Option+Tab | Alt+` | Alt+` |
| Show the last view | Control+Option+Command+Space | Ctrl+Shift+Space | Super+Shift+Space |
| Switcher view | Control+Option+Command+1 | Ctrl+Shift+Alt+1 | Super+Shift+1 |
| Stack view | Control+Option+Command+2 | Ctrl+Shift+Alt+2 | Super+Shift+2 |
| Apps view | Control+Option+Command+3 | Ctrl+Shift+Alt+3 | Super+Shift+3 |
| Windows view | Control+Option+Command+4 | Ctrl+Shift+Alt+4 | Super+Shift+4 |
| Widgets view | Control+Option+Command+5 | Ctrl+Shift+Alt+5 | Super+Shift+5 |

The defaults avoid the chords each system keeps for itself. On Wayland there are no global hotkeys for apps: bind `formtray --view apps`, `formtray --view switcher`, `formtray --view stack`, `formtray --view windows` or `formtray --view widgets` in your desktop's keyboard settings.

**Changing a hotkey:** in Settings, Hotkeys, click the keys beside an action and press the new keys ("Press the new keys, or Esc"). Hold Control, Option or Command (macOS) or Ctrl, Alt or the Windows key (elsewhere) with the key. A chord the system keeps, or one another action uses, is refused with the reason. Default puts the action back.

## Keys inside a panel

| Keys | Does |
|---|---|
| 1 to 5 | Switcher, Stack, Apps, Windows, Widgets |
| Escape | Close the panel (in Widgets, first leaves a drag, a group pop-over or Edit) |
| Arrows, Enter | Move the selection, open the app |
| Mod with + , - , 0 | Interface size |
| Mod+, | Settings |

## Related

[User Manual](User-Manual) · [Manual: Settings](Manual-Settings)
