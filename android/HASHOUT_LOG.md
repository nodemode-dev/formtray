# HASHOUT_LOG · android · formtray

Current build version: v0.21.0
Last updated: 2026-12-15 · v0.21.0, the first Android build

- `native/src/lib.rs`: the engine runs in the app's own process through JNI instead of as a server on 127.0.0.1, because FormTray's engine has no HTTP side on the desktop either (the Tauri shell calls `formtray_core::ops` directly), so a server would be new code with a port and a window key to guard. `start` sets HOME and the XDG folders to the app's files folder before the engine reads them, because `dirs` finds config and data folders from those on Android.
- `native/src/lib.rs`: the engine lock is held only while a command is planned; the network part (a model list, an assistant turn) runs after it is released, as on the desktop, so a slow provider never blocks the window or the tray.
- `Engine.kt`: the data key is zeroed in Kotlin right after `Native.start` and in Rust after `configure_secrets`; it never goes to a file, the environment or a log. A `SecretKeyError` is kept, so the app shows the same plain message every time and never retries by making a key.
- `MainActivity.kt`: the window is served by `WebViewAssetLoader` from the APK's assets on its https origin, with file and content access off, so nothing but the bundled window can call `FormtrayAndroid`; `shouldOverrideUrlLoading` hands any other https address to a browser.
- `MainActivity.kt`: Settings and the demos are pages of their own (`?view=prefs`, `/demos/<id>.html`), as they are windows of their own on the desktop; Back and Close Window return to the panel page at the last view.
- `MainActivity.kt`: `agents` waits up to ten seconds on the worker thread for `Termux.probe`, which calls back on the main thread, so the window gets one answer with every row. The Termux permission is asked for once per start of the app, the first time Agents is shown with Termux installed and the permission missing.
- `FormApps.kt`: an app counts as open when its `EngineProvider` answers, and only apps signed with FormTray's key are asked, because asking another app's provider starts its process; with debug keys nothing is asked and no app shows as open.
- `Tray.kt`: the notification is an ordinary ongoing notification, not a foreground service, because nothing runs in the background; Android 14 lets a person swipe it away, and opening FormTray posts it again. Its actions open through `OpenActivity`, an activity trampoline, because Android 12 and newer refuse to start an activity from a notification's broadcast or service.
- `TrayWidget.kt`: the four slots are fixed views shown or hidden, since a RemoteViews layout cannot add views; the icons are the apps' own Android launcher icons.
- `AndroidManifest.xml`: `extractNativeLibs="true"` and `useLegacyPackaging` as the family's Android contract asks, although FormTray ships no separate program; AGP warns about the attribute and the build goes on.
- `EngineProvider.kt`: FormTray has no engine address, so its provider is declared (contract C9) but never publishes a row; FormTray uses the same file as a caller to see which Form apps are open.
