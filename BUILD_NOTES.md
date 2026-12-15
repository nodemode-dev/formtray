# Build notes · formtray

How FormTray is built and checked, and what was run for the current version. Releases are built by formcompiler; these are the steps a contributor or an agent runs here.

## Desktop

- Interface: `cd frontend && npm ci && npm run build` (TypeScript check, then Vite into `frontend/dist`).
- Engine and command line: `cargo check --locked -p formtray-core -p formtray-cli`; tests with `./formtray test` (unit and native).
- Shell: `cargo check --locked -p formtray` needs WebKitGTK 4.1, GTK 3, AppIndicator, librsvg and libxdo development packages on Linux (the list is in formcompiler's `apps/formtray.json`).
- Bundles: `./build_app` (macOS, Linux) or `build_app.bat` (Windows).
- Notices: `python3 setup/notices.py` after a lock file changes, `python3 setup/notices.py --check` in CI.

## Android

- `setup/build_android [version]` builds `release-dist/formtray-<version>-android-arm64.apk`: the interface, then `cargo build --release --target aarch64-linux-android -p formtray-android` with the NDK's clang (API 34) as compiler and linker, then the APK with Gradle 8.14.3, AGP 8.13.2, Kotlin 2.2.21, Java 17.
- `setup/build_android --stage` stops after staging `frontend/dist`, the notices and `libformtray_android.so` under `android/staged`; then `cd android && ./gradlew --no-daemon :app:compileReleaseKotlin` compiles the Kotlin.
- Needs `ANDROID_SDK_ROOT` (or `ANDROID_HOME`), NDK 28.2.13676358 (`NDK_HOME`, installed by the script if missing), the `aarch64-linux-android` Rust target.
- Signing: the release key from `FORMAI_ANDROID_KEYSTORE`, `FORMAI_ANDROID_KEYSTORE_PASSWORD`, `FORMAI_ANDROID_KEY_ALIAS`, `FORMAI_ANDROID_KEY_PASSWORD` (`FORMPDF_ANDROID_*` still read), else the debug key.

## Checked for 0.21.0 (Linux, 2026-12-15)

- `npm ci`, `npx tsc --noEmit` and `npm run build` in `frontend`: passed.
- `npx vitest run`: 197 tests passed.
- `cargo check --locked -p formtray` (the Tauri shell, with the WebKitGTK packages installed): passed with no warnings.
- `cargo check -p formtray-core -p formtray-cli -p formtray-android -p formtray`: passed.
- `cargo check --locked --target aarch64-linux-android -p formtray-android`, then the release build in `setup/build_android --stage`: passed.
- `cargo test --locked -p formtray-core -p formtray-cli`: every test binary passed.
- `./gradlew --no-daemon :app:compileReleaseKotlin`: BUILD SUCCESSFUL.
- `python3 setup/notices.py --check`: the notices cover everything that ships.
- Not run here: a full APK (formcompiler builds it), the app on a device, a macOS or Windows build. FormTray has no MCP server, so there is no MCP check.
