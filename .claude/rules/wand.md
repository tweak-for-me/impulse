---
paths:
  - "crates/wand/**"
---

# Wand source

Everything WeMod/Wand: the catalog, the sign-in, trainers and their runs, maps, the overlay DLL. `app` registers `Wand` through `model`'s capability traits; source-specific behaviour stays here.

## Invariants
- Never bundle or commit third-party binaries. Check hashes and publisher signatures (`PUBLISHERS`: WeMod LLC, earlier Daring Development Inc.) before loading one; keep verified images locked until the run ends; the service and plugin match the trainer's architecture.
- Credentials stay inside the session code, under user-scoped DPAPI. Never log tokens, auth codes, passwords, headers or response bodies: API errors log method, path and status only.
- Remote ids, paths and links are untrusted (`purchaseUris` reach `launchers::store_links` only; a map id is checked before a path is built; a release id is `[A-Za-z0-9_-]` up to 64 and another game's answer is refused). Read the user's Wand install and settings, never modify them.
- Every request to WeMod names itself `install::user_agent()` (`Wand/<version in use>`), set once in `Wand::new` before the bridge: some networks' edge turns other clients away.
- `launch.proxy` (`proxy.rs`) is the one write into a game's folder: a leftover it cannot account for is refused, never overwritten; a launcher gone beside its backup is put back; dropping the mount restores it.
- A suspended game is resumed once on any failure or drop. A run waits for Wand's own app (`Plan::rival`); only the user's CLOSE ends it.
- Never prefetch trainers. A trainer DLL of another hash is a failure; one the CDN cannot give is taken read-only from Wand's own download only when it hashes to the API's.
- A mutex is taken through `lock`: a panic while one is held never takes the run or the bridge down.
- Overlay: only for a game whose catalog `flags` has 256; the DLL is mapped once per process and kept locked until the process is gone; a failed load is not tried again.
- Game coordinates are never remapped. A PMTiles address is rebuilt from the uuid alone, never from map data.

## Traps
- Every overlay CONNECT is answered at once, also from a DLL `enter` has not recorded yet: an unanswered one stays connecting for good.
- Overlay messages go from the host thread, never inside the DLL's own send, built with serde: a malformed one kills the DLL's thread. The DLL rebuilds its graphics on every disconnect, so a closed canvas only closes its layers.
- A last session's teardown in the service's process (the game, or the trainer host) is waited for (`Local\TophatService_TeardownComplete_<pid>`, 30 s); only if one was still there does ours failing to dial in mean another trainer holds the game.
- The proxy stand-in is never held locked: it moves itself aside and puts the launcher back once the game starts.
- The Squirrel feed's list is asked with a query: the CDN keeps the bare one stale.
- The bridge (WebView2) starting with no runtime is `FailureKind::NoBrowser`; Turnstile answers go to `'*'`, since a `file://` origin is null.
- `platforms.uwp.ignore` is not read: it filters Wand's own package scan.

## Decisions
- Runs follow Wand's Tophat path (`activate.flags`), the classic loader's 4 and 8 excepted.
- The game version sent is the install's build (0 when unknown), never the running exe's.
- A real Wand install wins over our copy of the trainer files, which is never saved as a choice; only the newest copy is kept, renamed in place once every file is signed. WebView2's installer is kept under Wine only.
- `log_in` is Wand's own form (`app_password`, client `infinity`, a Turnstile token); the token is exchanged like Wand's handoff, then revoked.
- Account maps' pictures and clips are not taken; the session's token is never kept.
