# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## What this repository is

DofusTabs is a desktop app to play Dofus with several accounts: one frameless master window with a sidebar that shows a tile per open game client, the active client docked next to it, global shortcuts to move between accounts, and a separate settings window. Target: Windows only (Linux support was removed on 2026-12-25). Built with Rust + Tauri 2 and a Svelte 5 + TypeScript interface.

- `rewrite` is the active branch: a new project started on 2026-11-29 from an empty tree.
- `main` holds the old C#/WPF app for Windows. It does not compile from a clean clone (its `Infrastructure/Win32` sources were never committed). Do not copy code from it.
- `develop` and `master` hold earlier Rust versions with unrelated history: `master` is a Rust + Tauri 2 version, `develop` a CLI that places clients on Hyprland workspaces. Reusing a piece from them needs a review of that piece first.
- `odd/tasks/dofustabs-windows-app.md` is the feature document (the user's requests verbatim, tasks, decisions, evidence). Read it before resuming work.
- Design reference: https://claude.ai/artifact/Kjwq63VZmaRpwkyEHamMcv (empty start, docked accounts, settings).

When docs and code disagree, the code wins and the discrepancy gets reported.

## State

The app detects the open game windows by polling, shows one tile per account, docks the window of the active account over the game area as a borderless top-level window, hides the others, switches accounts with a click or with the global shortcuts (`RegisterHotKey`), and gives every window back when it exits. This flow has no recorded test on Windows with real game clients. When the adapter cannot start, the app runs with no detection. The settings window shows the open accounts, but its options are neither applied nor saved.

## Structure

```
crates/core               Domain: rules with no Windows or Tauri dependency
crates/platform-windows   Adapters for the Windows API
src-tauri                 The app: windows, commands, startup, account control, platform seam
src/app                   Entry of each window (main.ts, settings.ts, changelog.ts)
src/features              titlebar, sidebar, game-host, settings, changelog
src/shared                ipc (calls to Rust), ui (base components), theme, accounts, shortcuts, changelog, version
src/assets/class-icons    One PNG per game class, named after the class
```

- Dependencies point one way: `src-tauri` -> `crates/platform-windows` -> `crates/core`. `crates/core` depends on nothing, so its logic is tested without an operating system.
- Operating system code lives only in `crates/platform-windows`, behind contracts defined in `crates/core`.
- `src-tauri/src/platform` holds `Desktop` (the `crates/core` contracts plus `place`, `raise`, `listen` and `stop_listening`), implemented by `windows.rs` and by `idle.rs` as the fallback when the adapter cannot start. `src-tauri/src/controller.rs` owns the session on one thread and is the only caller of `Desktop`.
- `src-tauri/src/lib.rs` forwards the events of the main window to the controller: moved or resized re-places the docked game window without focus, a new scale factor rescales the game area, and gaining focus raises the docked game window.
- `src-tauri` has no tests: pure rules go to `crates/core` with their tests.
- In `src/`, a feature never imports another feature. Shared code goes to `src/shared`.
- Colors and sizes come from `src/shared/theme/tokens.css`. No hard-coded hex colors anywhere else.

## Contract between interface and Rust

- Three Tauri windows, declared in `src-tauri/tauri.conf.json`: `main` (`index.html`), `settings` (`settings.html`) and `changelog` (`changelog.html`). The last two are hidden at start. All are frameless.
- Commands: `open_settings`, `close_settings`, `open_changelog` and `close_changelog`, no arguments, and `fit_settings` (`height`). Closing the settings or the changelog window hides it; closing the main window ends the app.
- Account commands: `get_accounts` returns `{ accounts, activeId }`, each account being `{ id, name, className, game, primary, inCycle }` (`className` is the icon file name without extension, empty when unknown; `game` is `dofus3` or `retro`); `select_account` (`id`), `move_account` (`id`, `to`) and `set_game_area` (`x`, `y`, `width`, `height`: the game area relative to the window, in CSS pixels). The event `accounts-changed` carries the same payload as `get_accounts` to the main window every time accounts or the active account change.
- Window controls call `getCurrentWindow()` from `@tauri-apps/api/window`. Every Tauri API the interface uses must be allowed in `src-tauri/capabilities/default.json`.
- All calls to Rust go through `src/shared/ipc/`. Outside Tauri (plain browser) they do nothing, so the pages can be previewed with `npm run dev`.

## Commands

Package manager is npm. Run from the repo root.

```bash
npm install
npm run dev              # interface only, in the browser (http://localhost:1420)
npm run typecheck        # svelte-check
npm test                 # Vitest
npx vitest run path/to/file.test.ts -t "test name"   # single test
npm run build
npm run format:check     # Prettier
npm run tauri dev        # the app in development mode (needs Rust)
npm run tauri build      # the executable (needs Rust)
cargo test --workspace
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings
```

In the browser, `http://localhost:1420/?empty` shows the start with no accounts, `/settings.html` the settings window and `/changelog.html` the changelog window.

## Development switches

Read from the environment when the app starts:

- `DOFUSTABS_CLASS_PREFIX`: when set, only game windows whose executable name starts with it are used (the name must still start with `dofus`).
- `DOFUSTABS_NO_SHORTCUTS=1`: the app never registers global shortcuts.

## Checking Rust

`cargo` runs directly on Windows. CI (`.github/workflows/ci.yml`, `windows-latest`) runs the same checks on push.

- A change to a `Cargo.toml` needs a new `Cargo.lock`: run `cargo check` without `--locked` and keep the lock file.

## Decisions to keep

- The game window is docked, not re-parented. It stays a borderless top-level window placed over the game area, because the old C# app found that NVIDIA drivers cap the frame rate of windows re-parented with `SetParent`.
- Settings is its own window so it can sit above the docked game.
- Every rectangle is in physical pixels, so the controller multiplies the game area (CSS pixels) by the scale factor of the main window with `Rect::scaled`, which rounds each edge to the nearest pixel.
- Clicking the app puts it above the docked game, so when the main window gains focus the docked game window is raised without being activated (it is made topmost and then not topmost).
- Default shortcuts: F1 previous account, F2 next account, F3 primary account. Pause and per-account shortcuts start unassigned.
- The version shown under the settings button comes from the `package.json` version (`1.1.0` shows as `v1.1`). Keep `package.json`, `Cargo.toml` (`workspace.package`) and `tauri.conf.json` on the same version.
- The version label is a button that opens the changelog window. Its content is `CHANGELOG.md` at the repo root, bundled at build time: one `## <version> - <date label>` heading per release, newest first, an optional summary paragraph, then `###` sections with `-` bullets on one line each. The first release must be the `package.json` version (a test checks it). The sections `Nuevo`, `Cambios` and `Eliminado` get their own mark in the window.
- The app icon set in `src-tauri/icons` is generated with `npx tauri icon <image> -o <folder>`; only the 16 files already there are kept (no `android/` or `ios/` folders).
- Fonts are bundled (`@fontsource-variable/figtree`, `@fontsource/jetbrains-mono`), so the app works offline.

## Rules

- Do not commit or push unless asked. Commits are conventional commits in Spanish (`feat:`, `fix:`, `docs:`, `chore:`), with no `Co-Authored-By` or AI attribution.
- Do not push, open pull requests, publish releases or upload builds without authorization in that turn. The repository is public on GitHub.
- Present a plan in Spanish and wait for approval before complex changes.
- Identifiers, files, and folders are in English. UI text, docs, and commit messages are in Spanish.
- Verification after a change: `npm run typecheck` and `npm run format:check`; `npm test` when logic under `src/shared` changes; the `cargo` test, fmt and clippy commands above when Rust or the Tauri configuration changes. Report failures with their output and never claim a check passed if it did not run.
- Formatting changes never go in the same commit as a real change.
- Comments, in every project:
  1. Always in Spanish.
  2. Short and concise, one per block of code.
  3. No comments that specify or detail things (how something works, values, edge cases, history).
  4. Every file opens with a comment saying what the file is and what it is for.
  5. When editing a file whose comments break these rules, fix them in the same change.
  6. NEVER add paragraphs that explain things in comments.
