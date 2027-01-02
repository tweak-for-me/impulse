# Impulse

Native Rust + GPUI client for the user's own Wand (WeMod) account and install. What it does: `README.md`.

## Commands

- `scripts\check.ps1` - the gate before work is done: syncs `locales/` to `en.ftl`, `docs/wiki/<language>/` to the English pages and the README's table of languages first, then `cargo fmt` check, clippy with warnings denied, every test; the panel's `pnpm verify` once it is installed.
- `cargo build` - debug build (every build compiles the shaders with `fxc.exe` from the Windows SDK; release also needs `rc.exe`). `cargo test -p <crate>` tests one crate; crates other than `shell` and `app` build without GPUI.
- `scripts\ui.ps1 -Steps 'click:1117,25;wait:800;shot:out.png'` - starts the debug exe, drives it with posted window messages (`wait`, `move`, `click`, `rclick`, `wheel`, `text`, `key`, `shot`, `mem`, `threads`; client pixels; `-Arguments` for Impulse's command line) and captures it with `PrintWindow`, then kills it. No real cursor, focus or screen capture; refuses to run while Impulse is open. Build first with `cargo build`.
- `scripts\panel.ps1` - builds the remote panel (`web/panel`, pnpm) into `web/panel/dist`, which the next cargo build embeds; `-Dev` runs its dev server (`/?demo`).
- `android\gradlew.bat assembleDebug testDebugUnitTest lintDebug` - the Android app around the remote panel (`android/`, JDK 17+, `ANDROID_HOME`); its own workflow and `android-v*` tags (`.claude/rules/android.md`).
- `docs/wiki/` - the GitHub wiki's source, in English, with the translations in `docs/wiki/<language>/`: `.github/workflows/wiki.yml` publishes all of it on a push to master, over any edit made in the wiki itself; the exe embeds it for F1. The rest of `docs/` is private and ignored.
- `scripts\release-notes.ps1 -Tag v0.2.0` - checks a release tag against the workspace version (`v1.2.3`, a pre-release `v1.2.3-pre`) and prints its `CHANGELOG.md` section; `.github/workflows/release.yml` uses it on a tag push.
- `scripts/linux/impulse-proton` - Linux. With no arguments (the README's `curl ... | sh`) it installs itself into `~/.local/bin`, `Impulse.exe` and WebView2's installer into `~/.local/share/impulse`, and the Steam compatibility tool `Impulse` (`compatibilitytools.d`; it runs the newest Proton, or `IMPULSE_PROTON`, under the runtime its manifest names). Through the tool or as a launch option (`impulse-proton %command%`) it moves a prefix Proton cannot make on an NTFS drive to the home folder (behind a link; what an earlier try left is kept aside), swaps the game's `.exe` in Proton's command for `Impulse.exe --game <exe>` and sets the prefix up once (the frame key, links to the shared folders: Impulse's, and Wand's sign-in and install when copied from Windows). `impulse-proton attach`, the app menu's Impulse, opens it beside the game that runs under Proton and ends it with that game; with none it opens the library (`--library`, a prefix of its own), has Steam start the game launched there and opens Impulse beside it (`--beside`).
- `scripts\smoke.ps1 <label>` - screenshots of the main states into `target\smoke\<label>\`, to compare before and after a change. Set `IMPULSE_LOCALE=pseudo` first for the pseudo-locale (debug builds).

## Invariants

- Never ship or commit WeMod binaries (TrainerLib, trainer DLLs, Tophat).
- WeMod/Wand code lives in `crates/wand`; its rules are `.claude/rules/wand.md`. Read them before touching anything that reaches Wand, its API, its files or a game process.
- Never log tokens, auth codes or auth response bodies.
- Keep provider research out of Git.

## Crates

- `app` - the composition root: one instance, the journal, the migration, the registry, the window, the remote panel's server (feature `remote`, on by default), the game a launcher's wrapper hands it (`--game <exe> [args]`: started by Impulse once the first start's notices are done, and Impulse ends with it).
- `shell` - the GPUI UI.
- `client` - the app's logic without GPUI: library, trainer sheet, runs (prepare, find or start the game, attach), hotkey choices, map state and the files that keep them.
- `wand` - everything WeMod/Wand; its one public item is the `Wand` source.
- `model` - the contract the UI, a run and the sources share: ids, data, the capability traits.
- `agent` - every operation on a game's process.
- `overlay` - the overlay inside a game: downloads and loads the DLL of `../impulse-overlay` and drives its SDK. A window over a game is `shell`'s, by that repository's `overlay-window`.
- `launchers` - installed games from the launchers' own records.
- `remote` - the remote panel's server: the embedded panel, pairing, the WebSocket; transport only.
- `tables` - the cheat tables source: tables the user imports, run by their own Cheat Engine, hidden and driven over a local socket; everything that names CE.
- `plugins` - the sandbox, installation, validation, services and cache for JavaScript, WASM and data packs. For authors: `plugins/` (the guide, a repository's `INDEX.md`, the contract as types in `plugin.d.ts`).
- `shaders` - window layers: the WGSL prelude, isolated compiler and sealed cache.
- `sdk` - what a plugin builds against: the v2 wire, the manifest's format, the guest's side of the ABI.
- `i18n` - the languages we ship (`locales/`, the one dictionary: app, `wand-*`, `panel-*`), the catalogs over English and the validator.
- `wiki` - `docs/wiki` in the exe: its pages cut into sections, their translations, links, the search in them.
- `keyhook`, `gamepad`, `foreground`, `tray`, `video`, `sound`, `capture`, `firewall`, `hidden` - Win32 and media leaves: key hooks, a controller at Impulse's own window, the window in front and our own from the tray and back, the tray icon, clips on the GPU, cue sounds, a frame of a window, whether Windows Firewall lets a phone in, a program on a desktop no one sees.
- `logo` - the brand's mark: the executable's icon file and its vector copy in `crates/app/assets` (`checks` keeps them made), the icons drawn in the accent.
- `updater` - self-update: the release feed, the download checked against its digest, the swap of the running executable, its removal from the PC, `CHANGELOG.md`'s sections.
- `journal`, `disk`, `fetch`, `pe` - the log, atomic file writes and typed JSON files (and the DPAPI seal), public CDN GETs, PE headers.
- `drive` - the user's Google Drive app folder as a `model::Cloud`, and the sign-in to it.
- `checks` - tests holding the crate graph, file sizes, the texts (no literal caption, every id in English, every translation through `i18n`'s validator) and the rule files' globs; they cover `web/panel` and `android` too, and make the Android app's `strings.xml` and the icon files.

## Rules

- `.claude/rules/` holds one file per slice, loaded when a file matching its `paths` is read; `architecture.md` has no `paths` and is always loaded.
- A rule file is not a second copy of the code: what a type or function does is its doc comment, and a rule file never lists them. It holds what its slice owns in a line, then `Invariants` (what breaks silently and one file does not show), `Traps` (what cost time to learn) and `Decisions` (one line each: what, because why). A section with nothing is left out; a long one may split by topic (`###`).
- A rule file changes only when an invariant, a trap or a decision does: a new function, a rename or a new behaviour goes into the code's docs. A new crate adds a line above, a row in `GRAPH` (`crates/checks/src/graph.rs`) and a rule file or a glob in one. A rule that a lint or a test now enforces leaves the prose.
- No history, no tour of the code, no line numbers.
