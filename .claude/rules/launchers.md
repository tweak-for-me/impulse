---
paths:
  - "crates/launchers/**"
---

# launchers

The installed games, from each launcher's own records, and the start of a game.

## Invariants
- Launchers' files and registry are only read. Only `xbox`, `ea` and `standalone` read the games; the others work from local records alone.
- Nothing a shell parses: a launcher runs by its absolute path from its registry key through `ShellExecuteW`, arguments apart. Only plain ids reach a URI or an argument (a `steam://` URI takes only a number; Epic's id is percent-encoded); a bad id is an error, never a launch.
- `store_links` takes links from a remote catalog: a store app's route only while Windows has a handler for its scheme, else an `https://` page on a known store host; never another scheme, route or host, nor odd characters.
- The trainer's start arguments are remote text: a control character in ones a command line gets is an error; each store takes them its own way (`start.rs`, its tests hold each), never through a shell.
- A standalone launcher file is the catalog's: never run. EA and standalone games are not started.
- Every `Installation` is made by `installation`: the build as Wand reads each kind, the final path of the location among its `alternates`.

## Traps
- A store id is shared by a game's editions and by a collection's games: a collection's games stay apart; editions resolve to one install per location (`same_install`).
- Registry views: launchers write under `WOW6432Node` (`View::Wow32`); packaged apps are in the 64-bit view.
- Under Proton the prefix holds a stub Steam whose library paths are Linux ones, read as Wine's `Z:` drive (`steam::from_unix`); `STEAM_COMPAT_LIBRARY_PATHS` adds the libraries Steam launched the game with.
- An EA version file under `__Installer` is the installer's own: it names no game.
- A GDK stub run directly exits: a picked executable under a package the user has starts through the package.
- A start returns once the shell has it, not when the game runs: the wait after it is needed. `ShellExecuteW` succeeds above 32.
- Wand reads the disk and registry as the user, not SYSTEM: its path resolves and file times are the user's, as ours.

## Decisions
- Installs match Wand's: one launcher install per game, of the store id its record lists first; Wand's installed gate (no build from the version file, not one), but a package's file that is there and refuses reading (a protected Xbox folder) is one, its build unknown. Unlike Wand, a record naming no version file is one, since another release's trainer may serve it.
- Steam starts with the launch option `appinfo.vdf` describes as without anti-cheat, when there is one.
- A new launcher is one module with `apps()`, added to `scan` through `timed`: a slow scan shows in the debug log.
