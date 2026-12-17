# Releasing

FormTray builds no published release in this repository. FormCompiler (nodemode-dev/formcompiler) builds, signs and drafts every release from its registry entry apps/formtray.json, for macOS (arm64 and x64), Linux x64 and Windows x64, with the version read from `src-tauri/tauri.conf.json` and `.github/workflows/ci.yml` passing on the exact commit as the gate. FormPortal installs and updates FormTray; it does not update itself.

## The steps

1. **The release commit.** The last commit bumps every version site together, titled `chore(release): X.Y.Z`, with a new `CHANGELOG.md` section headed `## X.Y.Z · date` (US Eastern), and rebuilds the three demos so they embed the new version.
2. **The pull request.** `fpush` signs the commits, opens the pull request and merges it with a merge commit once the checks pass. Never squash.
3. **The build.** `formai-build` offers FormTray when the version on `main` is new, creates or moves `compile_vX.Y.Z` to main's head after the owner confirms, and starts FormCompiler's release run. Do not push a `compile_v*` branch by hand.
4. **The desktop builds.** FormCompiler builds and signs the macOS, Windows and Linux bundles and drafts `vX.Y.Z`.
5. **The Android extra.** The experimental `android` extra runs `setup/build_android "$FORMCOMPILER_VERSION"` and attaches the arm64 APK, signed with the family key held in FormCompiler. An experimental extra may fail without failing the release. See [Android](Android).
6. **Publish.** The owner reviews the draft and publishes it.

`./build_app` and `build_app.bat` build the same bundles locally for a check.

## Version sites

From the 0.21.0 release commit (`git show --stat 80d98cc`):

| Site | What changes |
|---|---|
| `Cargo.toml` (`[workspace.package] version`), `Cargo.lock` | The four workspace crates |
| `src-tauri/tauri.conf.json` | FormCompiler's version source, also read by the Android build |
| `frontend/package.json`, `frontend/package-lock.json` (two fields) | The interface |
| `README.md` | The version badge and the Live status badge |
| `CHANGELOG.md` | The new section |
| `core/HASHOUT_LOG.md`, `frontend/HASHOUT_LOG.md`, `src-tauri/HASHOUT_LOG.md`, `demo/HASHOUT_LOG.md`, `demos/switcher/HASHOUT_LOG.md`, `demos/widgets/HASHOUT_LOG.md` | The current build version line |
| `demo/assets/`, `demos/switcher/assets/`, `demos/widgets/assets/` | The rebuilt demos |

## Related

[Development Workflow](Development-Workflow) · `.docs/BRANCHING.md`
