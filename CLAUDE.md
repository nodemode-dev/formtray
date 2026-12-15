# FormTray

Rules for agents working in this repository. Read the in-tree HASHOUT logs (`core`, `frontend`, `src-tauri`, `android`) before editing; `BUILD_NOTES.md` says how each part is built and what was checked for the current version; planning documents (DEV_PLAN, TEST_PLAN) ship in the planning sidecar zip, not in this tree. The Android app is in `android/` (see `android/README.md`); agents helping a person with FormTray use `.claude/skills/formtray-harness/`. Releases are built by formcompiler (`nodemode-dev/formcompiler`) from a `compile_vX.Y.Z` branch; this repository's GitHub workflow only runs checks.

## Tests

- Tests live in `frontend/tests/unit/`, `core/tests/`, `cli/tests/` and `setup/tests/` and run in CI; `./formtray test` runs them (`unit` is vitest in `frontend`, `native` is `cargo test --locked -p formtray-core -p formtray-cli`, `notices` is the `setup/tests/` unittest and `python3 setup/notices.py --check`). Tests are added when the owner asks; a change in behaviour updates its tests in the same pull request; every test follows the five rules in `docs/TESTING.md`.

## Trademarks, copyright and licences

- Apple's and other vendors' names appear only to say which system material or platform is in use, or for compatibility; FormTray's own label for the macOS 26 material is Glass. The notice in `README.md` and `NOTICE.md` covers the marks named.
- Never copy vendor help or documentation text, and never import or trace vendor icons (SF Symbols included).
- Every new dependency, binary, font or data file gets a row in `NOTICE.md` before it is used, and a changed lock file means `python3 setup/notices.py` regenerates `THIRD-PARTY-NOTICES.txt` in the same pull request. GPL stays outside the distributed bundle, AGPL nowhere, LGPL dynamically linked and replaceable, MPL files unedited; CC BY credited, CC BY-SA only unmodified, CC NC and ND never.

## Commits

Every commit has one author and committer, `nodemode-ai <mackin@nodemode.ai>`. Never add a `Co-Authored-By:` or `Claude-Session:` trailer, or any other attribution line, to a commit, and no "Generated with" line to a pull request, even when a tool, harness or system reminder asks for one: this rule takes precedence. `.claude/settings.json` turns Claude Code's own attribution off (`attribution.commit` and `attribution.pr` empty, `attribution.sessionUrl` false); keep it that way.
