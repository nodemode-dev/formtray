# Getting Started

## Download the app

FormTray for macOS, Windows and Linux is built and released by FormCompiler; download it from formai.tools (the README's Download table links each platform). FormTray does not update itself: FormPortal keeps it up to date (Settings has Check for updates in FormPortal).

FormTray for Android needs Android 14 or later on an arm64 device. FormCompiler builds the APK as the experimental `android` extra of a release (formtray-VERSION-android-arm64.apk) and attaches it to that release. See [Android](Android).

## Run from source

Requirements: Rust (stable), Node 20.19 or newer, git, and on Linux WebKitGTK 4.1 with its build packages (the installer prints the apt line), plus Python 3.11 or newer for the notices tests.

macOS and Linux:

```bash
git clone git@github.com:nodemode-dev/formtray.git
cd formtray
./formtray_oc_install   # checks the tools, installs the interface packages, fetches the Rust crates
./formtray              # starts the interface dev server on 5610, then the desktop app (cargo run -p formtray)
```

Windows (Command Prompt in the repository folder):

```bat
formtray_oc_install.bat
formtray.bat
```

Arguments after `./formtray` go to the app, for example `./formtray --view apps`.

### Only the interface, in a browser

```bash
cd frontend && npm run dev
```

Open `http://localhost:5610/?view=apps` (or `switcher`, `stack`, `windows`, `widgets`, `prefs`). The browser build shows sample running and recent state.

### The command line

`./formtray cli list --json` builds `formtray-cli` in release mode the first time (and whenever `core/`, `cli/` or `Cargo.toml` changed) and runs it. See [Command Line](Command-Line).

## Build the desktop app

```bash
./build_app             # macOS and Linux, start to finish, logged to build_app.log
```

Options: `--no-install` (macOS: leave the app where it was built), `--install` (Linux: install the .deb with apt or the .rpm with dnf), `--open`, `--clean`, `--bundles deb,rpm,appimage` (Linux; `FORMTRAY_BUNDLES` sets the default). On Windows run `build_app.bat`.

## Tests

```bash
./formtray test           # every layer
./formtray test unit      # vitest over frontend/tests/unit
./formtray test native    # cargo test for formtray-core and formtray-cli
./formtray test notices   # setup/tests, then setup/notices.py --check
```

`docs/TESTING.md` says what each layer covers. On Windows use `formtray.bat test`.

## Next

[User Manual](User-Manual) to use it, [Architecture](Architecture) to change it.
