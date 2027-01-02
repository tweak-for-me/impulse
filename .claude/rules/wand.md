---
paths:
  - "crates/wand/**"
---

# Wand source

Everything WeMod/Wand: the catalog, the sign-in, trainers and their runs, maps. `app` registers `Wand` through `model`'s capability traits; source-specific behaviour stays here.

## Invariants
- Never bundle or commit third-party binaries. Check hashes and publisher signatures (`PUBLISHERS`: WeMod LLC, earlier Daring Development Inc.) before loading one; keep verified images locked until the run ends; the service and plugin match the trainer's architecture.
- Credentials stay inside the session code, under user-scoped DPAPI. Never log tokens, auth codes, passwords, headers or response bodies: API errors log method, path and status only.
- Wand's own token is used as it is, never refreshed or revoked here: a refresh may end the one Wand keeps. Expired or refused, it is read from Wand again, else the user signs in again.
- A sign-out here is a mark beside the vault (`signed-out`): while it is there neither the vault nor Wand's token is used, and what was being saved goes by it. Only a sign-in the user asked for ends it. Wand is not told: it keeps its own session.
- Remote ids, paths and links are untrusted (`purchaseUris` reach `launchers::store_links` only; a map id is checked before a path is built; a release id is `[A-Za-z0-9_-]` up to 64 and another game's answer is refused). Read the user's Wand install and settings, never modify them.
- Every request to WeMod names itself `install::user_agent()` (`Wand/<version in use>`), set once in `Wand::new` before the bridge: some networks' edge turns other clients away.
- `launch.proxy` (`proxy.rs`) is the one write into a game's folder: a leftover it cannot account for is refused, never overwritten; a launcher gone beside its backup is put back; dropping the mount restores it.
- A suspended game is resumed once on any failure or drop. A run waits for Wand's own app (`Plan::rival`); only the user's CLOSE ends it.
- Never prefetch trainers. A trainer DLL of another hash is a failure; one the CDN cannot give is taken read-only from Wand's own download only when it hashes to the API's.
- Game coordinates are never remapped. A PMTiles address is rebuilt from the uuid alone, never from map data.

## Traps
- A last session's teardown in the service's process (the game, or the trainer host) is waited for (`Local\TophatService_TeardownComplete_<pid>`, 30 s); only if one was still there does ours failing to dial in mean another trainer holds the game.
- The proxy stand-in is never held locked: it moves itself aside and puts the launcher back once the game starts.
- The Squirrel feed's list is asked with a new query each time: the CDN keeps a repeated one (bare or `?id=Wand`) for days, naming a package already removed.
- The bridge (WebView2) starting with no runtime is `FailureKind::NoBrowser`; Turnstile answers go to `'*'`, since a `file://` origin is null.
- Under Wine, WebView2 (159) never starts when DirectWrite lacks Tahoma, the UI font, which Valve's Wine drops from some prefixes: its browser thread's stack overflows. A stand-in under Wine's font Replacements fixes it: Wine uses one only where the family is missing.
- Wine's DirectComposition is a stub, and WebView2 (159) drawing without the GPU may ask it for a device and crash its browser (Wine 11.23, not Valve's 11.0): the bridge turns `ForceSWDCompWhenDCompFallbackRequired` off under Wine.
- WebView2 ignores `WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS` once the app sets its own arguments: under Wine `browser_args` appends it, the way to try a flag there.
- `platforms.uwp.ignore` is not read: it filters Wand's own package scan.

## Decisions
- Runs follow Wand's Tophat path (`activate.flags`), the classic loader's 4 and 8 excepted.
- The game version sent is the install's build (0 when unknown), never the running exe's.
- A real Wand install wins over our copies of the trainer files until the user picks ours; what runs by default is saved as no choice, so a newer one is followed. A copy is renamed in place once every file is signed, and goes only as the user deletes it. An install of Wand's is never updated here. WeMod's feed names every version ever made, its CDN keeps the last few. Under Wine WebView2 lies once in the data folder for every prefix (`browser::share`, only what we installed: a game's launcher may need its own), found by `WEBVIEW2_BROWSER_EXECUTABLE_FOLDER`; its installer is kept until it does.
- Under Wine WebView2 runs with `--no-sandbox`, because Wine enforces none of the sandbox's limits, and a broker started beside a game in a second Steam Linux Runtime container (its own user namespace) cannot set its sandboxed children up.
- The session is client `infinity`'s, Wand's own: another client's token gets no trainers. `log_in` is Wand's own form (`app_password`, a Turnstile token); that session is ours, kept and refreshed.
- Account maps' pictures and clips are not taken; the session's token is never kept.
- A cheat's variable is Wand's: our write kept before it is sent, the trainer's reports over it in the stream's order; an activation answered `Changed` with a report of 0 before its verdict is refused (Wand's value error), because the trainer put it back.
- No verdict on a value is not a refusal: Wand waits for one without a limit and shows the value meanwhile. We wait 20 s, because the next write waits behind it, then take it as set.
- Automatic restore needs `flags & 1` on both the blueprint and the cheat, one with a Set button too (Wand restores those); Add never comes back, because it would add again. A blueprint parent groups controls; it is not an activation dependency.
