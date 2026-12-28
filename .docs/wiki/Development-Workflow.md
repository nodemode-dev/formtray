# Development Workflow

How changes to FormTray are made, checked and merged. The branch model is in `.docs/BRANCHING.md`; the release steps are on [Releasing](Releasing).

## Before a change

1. Read `CLAUDE.md` and the harness skill `.claude/skills/formtray-harness/SKILL.md`.
2. Read the HASHOUT log of the part you touch: `core/HASHOUT_LOG.md`, `frontend/HASHOUT_LOG.md`, `src-tauri/HASHOUT_LOG.md`, `android/HASHOUT_LOG.md`, or the demos' `demo/HASHOUT_LOG.md`, `demos/switcher/HASHOUT_LOG.md`, `demos/widgets/HASHOUT_LOG.md`. The CHANGELOG starts at 0.20.0; earlier history is in these logs.
3. Planning documents (DEV_PLAN, BUILD_NOTES, TEST_PLAN) ship in the planning sidecar zip, not in this tree.

## Conventions

- **Surgical edits:** change an existing file one region at a time, by hand; no codemods, patches or regenerated files.
- **No comments in code:** the reasons go in the area's HASHOUT log, in the same change.
- **One command list:** every action is a command in `frontend/src/commands.ts`; a new app is a row in `core/data/apps.json`.
- **Notices:** a new dependency, binary, font or data file gets a row in `NOTICE.md` first, and a changed lock file means `python3 setup/notices.py` regenerates `THIRD-PARTY-NOTICES.txt` in the same pull request.
- **Trademarks:** vendor names only to say which system material or platform is meant; never copy vendor text or icons.
- **Versions** are written `vX.Y.Z` with dots.
- **Commits** carry no attribution trailers. nodemode-ai's own work is authored and committed by `nodemode-ai <mackin@nodemode.ai>`; a contributor, and any chat or agent working for one, commits under the contributor's own name and GitHub email, and nobody else's commits are re-authored, re-signed, squashed or rebased.
- **Characters:** no emoji anywhere and no em dash in markdown; CI checks both.
- **Tests** live in `frontend/tests/unit/`, `core/tests/`, `cli/tests/` and `setup/tests/`; `docs/TESTING.md` says what a test must do to be accepted. New tests only when the owner asks.

## The checks CI runs

`.github/workflows/ci.yml` runs on pushes to `main` and `compile_v*`, on pull requests and by hand. Runs on `main` and `compile_v*` are never cancelled, because FormCompiler releases a commit only when this workflow passed on it.

| Job | What it runs |
|---|---|
| `frontend` | `npm ci`, `npm audit`, `npm run typecheck`, `npm run build` in `frontend/` |
| `rust` | `cargo check --locked -p formtray-core -p formtray-cli`, then the interface build and `cargo check --locked -p formtray` for the desktop shell |
| `test` | `./formtray test unit` (vitest), `./formtray test native` (cargo test), `./formtray test notices` |
| `scripts` | `bash -n` over the launchers and scripts, and the em dash and emoji scan |

`.github/workflows/wiki.yml` publishes this wiki after a merge to `main`.

## Pull requests

Branch from `main` as feat/, fix/, docs/ or chore/ plus a topic. `fpush` signs the commits, opens the pull request and merges it with a merge commit once the checks pass; never squash. The owner does all pushing.

## Related

[Releasing](Releasing) · [Troubleshooting](Troubleshooting)
