# AGENTS.md

Guidance for coding agents working in this repository. `CLAUDE.md` holds the full reference (structure, commands, decisions, rules); read it too.

## Before writing code

- Work on `rewrite` or a branch made from it. `main` holds the old C#/WPF app and `develop`/`master` earlier Rust versions: never copy code from them without reviewing it first.
- Read `odd/tasks/dofustabs-windows-app.md` before resuming: it holds the user's requests verbatim, the tasks and the decisions.
- Dependencies point one way: `src-tauri` -> platform crates -> `crates/core`. Operating system code lives only in a platform crate, behind contracts defined in `crates/core`.
- In `src/`, a feature never imports another feature. Shared code goes to `src/shared`. Calls to Rust go through `src/shared/ipc/`.
- Present a plan in Spanish and wait for approval before complex changes.

## Publishing and external services

- Do not commit or push unless asked. Commits are conventional commits in Spanish with no AI attribution.
- Pushing, opening pull requests, publishing releases and uploading builds need explicit authorization in that turn. The repository is public on GitHub.
- Never commit signing keys, certificates or credentials.
- Installing system packages or a toolchain on the development machine needs the user: say what is missing and let them install it.

## Verification

Run `npm run typecheck` and `npm run format:check` after a change, `npm test` when logic under `src/shared` changes, and the container check described in `CLAUDE.md` when Rust or the Tauri configuration changes. Code under `cfg(windows)` is only compiled by CI on Windows. Report failures with their output; do not claim a check passed if it did not run.

## Comments

Always in Spanish, one short label per block of code, a first-line comment in every file saying what the file is and what it is for. No comments that explain how or why, and never paragraphs.
