---
paths:
  - "crates/shell/**"
---

# shell

The GPUI UI: window root, page, library, trainers, runs, input, hotkeys, setup, settings, remote bridge, updates, tray. Map and overlay have their own rules.

## Surface
- `app` calls `init` (data dir, `Arc<Registry>`, pre-read fonts), `Assets`, `Root::new` (plugins, the remote `Serve` or `None`, `Elevation`, the `resume` game, the `Hosted` game of `--game`, `restart`), `Serve`, `window_placement`. Everything else is private.
- `Root` makes the kit's `Dialogs` before the page, then draws `Page` (`cached`), the open map as a modal under the dialogs, and `Help::layer` over everything.

## Owners
One entity per slice owns its state and emits events; views read it and send its commands.
- `Page` (`page/`) makes the entities and lays out their views. `clear` closes what lies over the page (HUD `Entered`, a tour's `MAIN` route).
- `Library`: the list, picked exes, map and trainer links, the open game (`open`, kept in prefs; `browse`, a catalog record, never kept), a trainer file's `import` as a game's trainer. `LibraryEvent` (`Imported`: a toast, or the components dialog for a missing part).
- `Trainers`: sheets by game, `Hold`, `games.json`, the chosen release and each trainer's releases (session only). `TrainerEvent`.
- `Runs`: the run, the live `Process`, the session, the `Tracker`, a `resume` game (a `--game` one is `hosted`: under Wine only it can start, another would start in its Proton prefix), `blocked` (why a game cannot start, typed; `can_start` is its absence; LAUNCH and the panel's Start read it), `restart_elevated` (the one owner of a restart as administrator; while it waits `is_active` holds). `RunEvent`. `Ask`: LAUNCH's questions (newer build, `ExternalLaunch`, `Elevate`), dialogs over the HUD too.
- `Input`: the one keyboard and mouse hook (a live run, the HUD up or a capture on). Each `Owner` binds its whole list; a `Scope` is judged on the hook thread from atomics. While `Hud::Inside` with the game in front, every key goes to `typed_keys`.
- `Hotkeys`: `hotkeys.json`, the live run's chords, capture, `Conflict`.
- `Account`: the first source's session; reloads on `SetupEvent::Got` while signed out; `SignedIn` after a failure makes `Trainers` ask again.
- `Setup`: what the sources need on this PC (`model::Setup`): parts, gets, checks. Reads at start, on `SourcesChanged`, after a get and on a return to the window; a missing part found emits `Got`; `missing` counts no optional part, so the components notice opens by itself, shows MISSING and hides CHECK FOR UPDATES only for the others. A get notifies per whole MB, never per chunk.
- `Settings`: the prefs (`prefs()`, `edit`), the look (`look.rs`, the only writer of `theme.json` and `looks.json`), the language (`reload` off the UI thread with a request id; one `commit` builds `Texts`, sets the locale and refreshes windows).
- `Syncer` (`sync/`, the SYNC tab): the user's account at the store the app gives (`CloudSync`: a `model::Cloud` and `CloudAccount`; `shell` never names `drive`), one round at a time through `client::sync::cycle`, merging into the maps only through `Maps::merge`. Rounds: 20 s after start, 20 s after a `MapsEvent::Edited`, every 5 min, SYNC NOW; none while `sync.auto` is off (SYNC NOW still runs one) or after the store refused the sign-in (`SignedOut`: Reconnect). A failure pauses the next round (offline 1, 2, 5 min; full 30 min; a map not merged 2 min; else 5 min), a timer firing early included. Pictures and clips go while `sync.media` is on (turned on, a round runs now; SYNC NOW asked while one runs follows it); a round that found no room for a file stays good and the tab says the files wait; files brought emit `FilesCame`, which `Page` hands to `Maps::files_came`. A connect or disconnect ends the round before it (`era`); CANCEL undoes a sign-in that won the race. The round's cursor (a tiny file) is saved as it ends, on the UI thread with the era's check, unless the sign-in changed; a maps folder that does not read ends the round before it writes. No round runs as Impulse quits: the next start sends what is left. The tab shows the state (age to the minute, the phase from `Step`: checking, maps, files, saving, the store's size from `Report.stored`, of the account's `Cloud::quota`, asked after a good round until the store tells it); `SyncChip` stands beside the map's readout (a slot `Stage` takes from above, empty in the HUD's dock) while the sign-in stands, and it and Resources' quiet "In Google Drive" row emit `OpenSync` for Settings' SYNC tab, which `Page` opens (not over a game). `Syncer::connected` is the one predicate for what speaks of the store.
- `Remote`: the panel's bridge. Publishes views on the owners' events (never their notifies), once per burst, only what changed; applies commands through the owners. Covers from the cache only. The theme view is the window's (`tweak_ui::look::theme`) with every face's backdrop dropped.
- `Updates`: the feed check (start + 10 s, every 6 h, CHECK NOW), `update.json` per feed, the download, the swap in a quit hook holding a shared `Plan`. `Present(Mode)` is the one way to ask for its dialog.
- `Cues`: the only caller of `sound`, one task off the UI thread, only the newest waiting cue plays.
- `Help`: tours as data (`tours.rs`), HELP's search, the window's `Tours`. Onboarding once on a fresh install after the startup notices settle; the map tour only from the map. A tour ends as the HUD comes up.
- Also: `Folders`, `Plugins` (one command at a time; `approve` takes the digest of the card shown), `Resources` (caches clear; hotkeys reset and logs clear on a press, each asked or harmless; a map's data is deleted asked, through `Maps::erase` and never while it is on screen; CLEAN UP through `Maps::clean_up`; `measure` scans the maps' files only on a look, a delete, a clean up; a sweep, a source change or a clear `refresh`es the rest), `TrayIcon` (the tray's and the window's icons in the accent, redrawn as it changes, the window's even without a tray; menu; quitting), `placement` (`window.json`; a fullscreen or minimized window is not saved, and fullscreen drops a waiting save), `Sources` (`SourcesChanged`, once per burst), `About::Link` (the one place for the project's addresses).
- A `model::trouble` reported anywhere opens its dialog at once, over whatever is up, one at a time (`page/trouble_notice.rs`). A new known case: a `Trouble`, its report where it is seen, its words there.
- Startup notices, in order: `Disclaimer`, `SetupNotice`, `SignedOut`, `UpdateNotice`, each waiting for those before it (`ahead`). `HostedGame` holds the `--game` exe until they settle and an account is known, then hands it to `Runs::resume`.

## Rules
- A view renders and sends commands. New state goes into its slice's entity; a reaction across slices subscribes to an event; an upward need comes as a slot or a function given at construction (the session panel's hotkeys scope: `run` cannot name `hotkeys`).
- Colors, type and spacing come from the kit (`tokens(cx)`, `Text` roles, widgets), never a const of ours. A text's role says what it is (`Name`, `Label`, `Eyebrow`, `Meta`, `Hint`, `Body`, `Tag`); its size is never set again at the call site; text in a fixed row is `clipped`.
- Use the kit's widgets, never a raw `div` dressed as one. Ours for what the kit lacks: `ui/dialog.rs` (`show`, `card`, `titled`, `message`, `form`, `captioned`, `form_buttons`, `ask`, `Kept`), `ui/input.rs` (`input`, `filter_input`, `relabel`, `trimmed`, Settings' `field`), `ui/flash.rs`, `ui/menu.rs`.
- A dialog is one of the window's `Dialogs`: its owner opens it, keeps the handle and asks `is_open` through `Kept`; the view draws the body only. A state the card draws stays after the close for its exit.
- A caption is a catalog message (`t(cx, key::X)`), never a literal. A kept text follows a language change (`input`, `relabel`, or observe `Texts`). A new `Texts` in the same language reloads nothing: compare `content_locale` first.
- A tour's target is a `ui::anchor` const; the view wraps it in the kit's `anchor` and names no tour. Its texts are `tour-{id}-{step}` keys in the steps' order.
- Media loads through `client::media` or `img(url)` (`ui::art`'s http client, same cache). Logic without GPUI goes to `client`; app files are its `Stored<T>`.
- Art of the open game (the banner, the map preview) sits under `image_cache(retain_all(id))` keyed by what it shows: `img`'s own cache keeps every picture decoded until quit.
- Sources come only through the `Arc<Registry>`. `Cached(Some)` shows at once; `Fresh(Err)` never empties a copy (marks it `stale`); a failure shows as `why`, never its chain. Sources are asked in `content_locale(cx)`.
- `Trainers` loads the open game's trainer only (the API cuts a client off after about ten trainer requests); a copy no longer in use goes at the next open or release; a language switch reloads the open one and outdates the rest. It never knows the run: a run holds its game's copy (`hold`), a newer copy waits until it drops.
- `Library` owns the open game; react to `LibraryEvent`. Only the latest list lands (`listing::Library::land`); an open, a browse or a reload drops its task. A game not installed has no run, session panel or SESSION dock.
- `Runs` owns the run; whoever reacts subscribes to `RunEvent`. One run at a time (`start` refuses while `is_active`); it stops a run whose game left the list. A cheat value goes one way: `Runs::set`, `step`, `apply`, through `Trainers`, nothing without a live run; one writer per run sends them in order, each answered before the next (`Trainers::answered`; a refusal is `RunEvent::Refused`, a toast; a value whose parent was refused meanwhile is dropped). Only lifecycle events (`changes_state`) rearm or republish. A run that ended failing, or whose stop failed, stays `Failed` after `Ended`. A run's time and mods are kept once. Every live session is followed by `crash::watch`.
- `Printed` is made on `Opened`, `Installed` and a language change, re-capped on `Rebound`. A typed value is settled by `trainer::settle` on Enter or blur.
- A hook handler only forwards to a channel: no GPUI call, no lock. `Hotkeys` never names the overlay: `Input::taken` says which chords are someone else's.
- A capture's outcome goes to its asker. A capture hides its keys from every app and ends on its outcome, a click outside, the window going inactive, another game or the overlay opening. A held chord is never refused silently: `rebind` makes a `Conflict`, the popover answers it and gives the focus back.
- Ctrl+K, Ctrl+F (the mods' filter) and F1 come through `Page`'s keystroke observer, not a binding; not over the game, the map, a dialog or a tour. Over the game the HUD binds Ctrl+F itself; the MAP dock's own goes first.
- Every header control calls `occlude()`: GPUI picks the window control area by the first hitbox.
- What repaints often is its own entity; never `cx.notify()` the page from a per-frame or per-record path. A list's rows are made on input, never in `render`. Nothing on the page loops (`motion::cycle`) while a run lasts; the session's time is `run`'s `Clock`, never a notify of `Runs`.
- Nothing reaches the account before the disclaimer's consent (`Registry::consent`). The sign-in password lives only in its field, emptied as the dialog closes. Only `http(s)` links open, anywhere.
- Quit: the tray icon drops first (quitting skips drops), a live trainer stops, then quit on `Ended` or after 5 s. An update's `restart` is refused while `Runs::is_active`.

## Traps
- `Page` is drawn cached: an entity it reads must be observed; a changed global reaches cached views only through `cx.refresh_windows()`.
- A view's notify redraws every view above it, and a child view not drawn `cached` is made again with its parent. A cached view's box is the style given to `cached` alone: the sidebar and the HUD's MODS body are; the cheat list, sized by its rows, cannot be.
- A trainer import is a source menu row per import kind, behind a warning every time; the shell names no source. A cheat that `waits` on its parent is muted with a hint, its control off; an `Unknown` one is listed, tagged, never set.
- The cheat list's menu, flash and editor hold an index: `CheatList::drop_state` whenever the trainer or game changes. A capture targets a cheat by id.
- `reload` (caches cleared) stops the run first.
- The kit's `keycap` and `clipped` cut text only inside a parent with `min_w_0`.
- A key no element binds reaches only the window root when nothing has the focus.
