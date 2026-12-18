# Android

FormTray for Android (new in 0.21.0) is the same window and the same engine as the desktop app, for Android 14 (API 34) and newer on arm64. Unlike the Python-based Form apps it uses no Chaquopy: the engine `formtray-core` is built for `aarch64-linux-android` as `libformtray_android.so` (the crate in `android/native/`) and called through JNI. The window is the built interface (frontend/dist), served from the APK's assets by `WebViewAssetLoader`. There is no server and no port.

## Layout

| Path | What lives there |
|---|---|
| `android/README.md` | The build and every file's role |
| `android/native/src/lib.rs` | The JNI crate: `start` (files folder and data key) and `call` (the same engine commands the desktop window sends) |
| `android/app/src/main/java/ai/nodemode/formtray/Engine.kt` | Loads the library and calls it |
| `android/app/src/main/java/ai/nodemode/formtray/MainActivity.kt` | The WebView; answers the window's `FormtrayAndroid.invoke` calls and sends it events |
| `android/app/src/main/java/ai/nodemode/formtray/Tray.kt`, `android/app/src/main/java/ai/nodemode/formtray/TrayTile.kt`, `android/app/src/main/java/ai/nodemode/formtray/TrayWidget.kt` | The tray's replacements: a notification, a Quick Settings tile and a Home screen widget |
| `android/app/src/main/java/ai/nodemode/formtray/OpenActivity.kt`, `android/app/src/main/java/ai/nodemode/formtray/FormApps.kt` | Opening Form apps by package name, counted as used |
| `android/app/src/main/java/ai/nodemode/formtray/EngineProvider.kt`, `android/app/src/main/java/ai/nodemode/formtray/SecretKey.kt`, `android/app/src/main/java/ai/nodemode/formtray/Termux.kt` | The family's shared files, unchanged except the package line |
| `frontend/src/android-host.ts`, `frontend/src/platform.ts` | The window's Android side |
| `setup/build_android` | The APK build |

## How the APK is built

`setup/build_android [VERSION]` writes release-dist/formtray-VERSION-android-arm64.apk; `setup/build_android --stage [VERSION]` stops after staging the window and the engine under android/staged, which is what a Kotlin compile check needs. VERSION defaults to `src-tauri/tauri.conf.json`. It needs Java 17, the Android SDK (`ANDROID_SDK_ROOT` or `ANDROID_HOME`), Node 22 with npm and Rust with the `aarch64-linux-android` target; it installs the NDK unless `NDK_HOME` names one. The APK is signed with the family key from `FORMAI_ANDROID_KEYSTORE`, `FORMAI_ANDROID_KEYSTORE_PASSWORD`, `FORMAI_ANDROID_KEY_ALIAS` and `FORMAI_ANDROID_KEY_PASSWORD` (`FORMPDF_ANDROID_*` still work), or the debug key. In a release FormCompiler runs the same script as the experimental `android` extra.

## What works and what does not

- **No tray, so:** a notification in the shade with the first two pinned apps and the Switcher as actions, a Quick Settings tile that opens the Switcher, and a Home screen widget with four pinned apps, one tap each. All three read the same snapshot (`android/app/src/main/java/ai/nodemode/formtray/Tray.kt`).
- **Apps** are found by their Android package names (the registry's identifiers) and opened by their launcher entries. An app shows as open when its engine answers through `EngineProvider` (apps signed with the same key). Android does not let one app close another, so Quit says so.
- **Hotkeys** and Settings, Where to Look are not shown on Android.
- **Keys:** `android/app/src/main/java/ai/nodemode/formtray/SecretKey.kt` keeps a 32-byte data key wrapped by an Android Keystore key; if it cannot be unwrapped the engine does not start and the app says why.
- **Agents:** the language model providers, Ollama by its address, and Claude Code, Codex, OpenCode and Grok Build through Termux once FormTray may run commands there and `allow-external-apps=true` is set; Settings, Agents shows the two steps until then.
- **Saving:** FormTray has no document and writes no file to shared storage, so it has no save screen. A Form app that saves on Android does so through ACTION_CREATE_DOCUMENT.

## The contract

1. The window code is the desktop's; Android differences live in `frontend/src/android-host.ts`, `frontend/src/platform.ts` and the Kotlin shell.
2. The notification, tile and widget read the engine's snapshot; they never keep their own list.
3. Not run in this repository: the APK on a device.

## Related

[Architecture](Architecture) · [Manual: Android and touch](Manual-Android-and-Touch) · [Releasing](Releasing)
