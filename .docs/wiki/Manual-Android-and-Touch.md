# Manual: Android and touch

FormTray for Android runs on Android 14 and newer on 64-bit ARM (arm64) devices. It is the same window and the same engine as on a computer, and it finds and opens the Form apps installed on the device.

## Installing

Download the APK (formtray-VERSION-android-arm64.apk) from a FormTray release that carries one and open it on the device; Android asks once to allow installs from that source.

## Instead of a tray

Android has no tray, so FormTray uses three places, all one tap away:

- **The notification:** stays in the shade with your first two pinned apps and the Switcher as buttons.
- **The Quick Settings tile:** add FormTray's tile to Quick Settings (edit the tiles and drag it in); tapping it opens the Switcher.
- **The Home screen widget:** add FormTray's widget from the Home screen's widget list; it holds four pinned apps.

Pin apps in Settings, Apps, Pinned. An app opened from any of them counts as used, as from the window.

## Using the window

All five views and Settings work by touch: tap an app to open it, tap the menu row's menus (File, Edit, View, Apps, Go, Window, Help) at the top of every page; on a narrow phone the row scrolls sideways. In Widgets, Edit board and drag tiles with a finger.

## What is different on Android

- **Quit:** Android does not let one app close another, so Quit says so. Close the app from Android's recent apps.
- **Running:** an app shows as open when it answers FormTray (Form apps signed with the same key).
- **No hotkeys and no Where to look:** those sections are hidden.
- **Agents:** the language model providers, Ollama by its address, and Claude Code, Codex, OpenCode and Grok Build through Termux. Settings, Agents shows the two setup steps until Termux allows FormTray to run commands there and `allow-external-apps=true` is set. Cursor and Antigravity have no Android build.
- **Keys** are sealed with the Android Keystore. If the key cannot be opened, FormTray does not start and says why.
- **Files:** FormTray has no documents of its own and saves nothing to the device, so there is no save screen.

## Related

[User Manual](User-Manual) · [Android](Android)
