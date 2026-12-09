---
paths:
  - "crates/wand/**"
---

# Wand source

- `app` registers `Wand` through `model`'s capability traits; source-specific behavior stays in this crate.
- Never bundle or commit third-party binaries. Check hashes and publisher signatures (`PUBLISHERS`: WeMod LLC, earlier Daring Development Inc.) before loading them; keep verified images locked until the run ends. The service and plugin match the trainer's architecture (`binaries`).
- A mutex is taken through `lock`: a panic while one is held never takes the run or the bridge down with it.
- Credentials stay inside the session code, under user-scoped DPAPI. Never log tokens, auth codes, passwords, headers or response bodies. API errors log method, path and status only; a `TypeError`'s credential-free `no-cors` probe is no CORS diagnosis.
- Catalog `platforms.uwp.containers` is `Game::package_apps`; `platforms.uwp.ignore` is not read (it filters Wand's own package scan).
- Remote ids, paths and links are untrusted (`purchaseUris` reach `launchers::store_links` only). Preserve listener scope and limits. Read the user's install and settings, never modify them.
- Every request to WeMod names itself `install::user_agent()` (`Wand/<version in use>`, set once in `Wand::new` before the bridge, also for `fetch::name_as("wemod.com")`): some networks' edge turns other clients away.

## Sign-in and setup
- `log_in` is Wand's own form: `app_password`, client `infinity`, a Turnstile token from the bridge (`Transport::challenge`: WeMod's page in an iframe, answered to `'*'` since a `file://` origin is null; an answer, a dropped asker or the window's close ends it). The token is exchanged like Wand's handoff, then revoked. 400 is a wrong login, 401 a refused check.
- The bridge is WebView2; a start failing with no runtime is `FailureKind::NoBrowser`, any other `Offline`.
- `model::Setup` serves `browser` (WebView2) then `files` (`install/`: Wand's install, `files` our copy of it, `folder` the one in use). Our copy of the trainer files comes from WeMod's Squirrel feed (its list asked with a query: the CDN keeps the bare one stale) by ranged reads (`trainerlib/`, `auxiliary/GameLauncher.exe`, `overlay/overlay_game*.dll`: `install`'s layout consts), staged and renamed in place once every file is signed by `PUBLISHERS`; only the newest is kept. A real Wand install always wins over our copy, which is never saved as a choice. WebView2's installer (signed `Microsoft Corporation`, run `/silent /install` unelevated) is kept under Wine only.

## Runs (`run/`: the runner, `attach`, `inject`, the trainer host, crash dumps)
- `Plan::rival` is Wand's own app by full path in each brand's `app-*` folders; a run waits for it, only the user's CLOSE ends it; `WandAuxiliaryService` is not in it.
- The process looked for is `target.image`, else the proxy's `gameExe`, never the anti-cheat's launcher. `target.reducer`, `target.cliArgs`, `target.timeout`, `launch.cliArgs` mean what Wand's do.
- `launch.proxy` (`proxy.rs`) is the one write into a game's folder: Wand's signed `GameLauncher.exe` stands in for the launcher (kept as `.wand-backup`, `.wand-config` names the target). Paths are plain relative files in the resolved folder. A leftover it cannot account for is refused, never overwritten; a launcher gone beside its backup is put back. Dropping the mount restores off the dropping thread; a retry waits for it.
- The game version sent is the install's build (0 when unknown), never the running exe's. Before the service goes in, a last session's teardown in that process is waited for (`Local\TophatService_TeardownComplete_<pid>`, 30 s); one still there, ours goes in anyway (a service that never dialed in lets it), and if it then does not dial in, the failure says another trainer holds the game (a live session keeps a second service out).
- `activate.flags` as Wand's Tophat path: every trainer waits up to 10 s for the game to take input; 1 suspends until ready, resumed only with 2 (any failure or drop after a suspend resumes once; a denied suspend warns and goes on); 16 runs `TrainerHost_<arch>.exe` and the service goes into it, the trainer still told the game's pid, the host ended 2 s after the session; 4 and 8 are the classic loader only. The service's dial-in wait (45 s) ends when the game or host exits. A load `agent` did not mark is `LoadFailed`, a failed trainer start `TrainerFailed`. `dumpBaseDir` is our data folder (`dumps\crash`, newest 3).
- The proxy stand-in is never held locked: it moves itself aside and puts the launcher back once the game starts.
- A chosen release (`/v3/trainers/<id>`) has an id of `[A-Za-z0-9_-]` up to 64 and the game's `gameId`; another game's answer is refused.
- Never prefetch trainers. A trainer DLL is asked bare first, then named; a body of another hash is a failure. One the CDN cannot give is taken read-only from Wand's own download only when it hashes to the API's.

## Maps
- A trainer places the player by blueprint bit 8 or a title map's flag 2, teleports by bit 4 or `supportsTeleport`, else flag 4. A map teleports by its `supportsTeleport`, with `playerLocationDeltas` or without: a pin goes to its `gameCoords`. The position is the legacy `wm_coord_*` exchange; an axis never sent is NaN.
- `AccountMaps`: the session's token, never kept; the map id is checked before a path is built, a record whose id is not a `safe_id` is dropped. A pin at `[0, 0]` is placed by its `gameCoords` only. Pictures and clips are not taken.
- `gameCoordsMap` names the game axes along the plane's x and y, which must differ; up is the third. Game coordinates are never remapped.
- Tiles: an xyz source, or a PMTiles archive's `fallback` first. An archive without one counts only on the maps CDN: `wand:pmtiles/<uuid>/{z}/{x}/{y}`, the address rebuilt from the uuid alone, never from map data. `map::Archives` is bounded; a changed ETag drops its copy.

## Overlay (`overlay/`, `Overlays`)
- Only for a game whose catalog `flags` has 256. Wand's signed `overlay_game*.dll` by the process's architecture, mapped once per process under one lock and kept locked until it is gone. A failed load is not tried again; nor an elevated game for that process.
- The DLL dials a hidden window by its fixed name: one host thread per app, `Refused` while Wand's own host holds it. The window lets CONNECT, CLOSE and `WM_COPYDATA` through UIPI. Every CONNECT is answered at once, also from a DLL `enter` has not recorded yet: an unanswered one stays connecting for good.
- A link lasts while the game runs: the DLL rebuilds its graphics on every disconnect, so a closed canvas only closes its layers. Resting renames the window first, then says goodbye.
- Every message goes from the host thread, never inside the DLL's own send, built with serde: a malformed one kills the DLL's thread. Frames go only to a canvas of a process we mapped, sent again 250 ms after `graphics-window-info`.
- The DLL's own hotkey is key 0. Keys reach an interactive layer only once its window is clicked.
- `state.rs` decides (its tests hold the block, `Ready`, the cursor, resting); `host.rs` sends.
