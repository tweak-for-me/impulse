---
paths:
  - "crates/shell/**"
---

# shell

The GPUI UI: one entity per slice owns its state and emits events, views draw it and send its commands. Map and overlay have their own rules.

## Invariants
- An upward need comes as a slot or a function given at construction, never a name of the slice above (`run` cannot name `hotkeys`).
- One of each: `Settings`' `look.rs` writes `theme.json` and `looks.json`; `Cues` calls `sound`; `Runs::restart_elevated` restarts as administrator; `Present(Mode)` opens the update dialog; `Syncer::connected` says whether to speak of the store; `About::Link` holds the project's addresses. `shell` never names `drive`.
- Kit only: colors, type and spacing are `tokens(cx)`, `Text` roles and widgets. A text's role says what it is and its size is never set again; text in a fixed row is `clipped`. What the kit lacks is ours in `ui/` (`dialog`, `input`, `select`, `flash`, `menu`).
- A dialog is one of the window's `Dialogs`: its owner opens it and keeps the handle (`Kept`); the view draws the body only.
- A caption is `t(cx, key::X)`. A kept text follows a language change; a new `Texts` in the same language reloads nothing.
- Sources come only through `Arc<Registry>`, in `content_locale(cx)`: `Cached(Some)` shows at once, `Fresh(Err)` never empties a copy, a failure shows as `why`.
- Cheat values go one way: `Runs` → `Trainers`, one writer per run, in order, each answered before the next. One run at a time.
- A hook handler only forwards to a channel: no GPUI call, no lock. `Hotkeys` never names the overlay (`Input::taken`).
- Speed: what repaints often is its own entity; nothing `notify`s the page per frame or per record; rows are made on input, never in `render`; nothing loops while a run lasts; only lifecycle events (`changes_state`) rearm or republish. `Remote` publishes on the owners' events, never their notifies, once per burst.
- Nothing reaches the account before the disclaimer's consent. The sign-in password lives only in its field. Only `http(s)` links open.
- A tour's target is a `ui::anchor` const; the view names no tour. Its texts are `tour-{id}-{step}`, in the steps' order.
- A map's data is deleted only when asked, through `Maps::erase`, never while it is on screen. An update's restart is refused while a run is active.
- Startup notices wait for those before them (`ahead`): disclaimer, setup, signed out, update; a `--game` exe waits for all of them.
- A new known failure: a `model::Trouble`, reported where it is seen, worded there; its dialog opens over anything.

## Traps
- `Page` is drawn cached: an entity it reads must be observed; a changed global reaches it only through `cx.refresh_windows()`.
- A view's notify redraws every view above it; a child not drawn `cached` is made again with its parent; a cached view's box is the style given to `cached` alone.
- The cheat list's menu, flash and editor hold an index: `CheatList::drop_state` on any trainer or game change.
- `reload` (caches cleared) stops the run first.
- `keycap` and `clipped` cut text only inside a parent with `min_w_0`.
- A key no element binds reaches only the window root, when nothing has the focus.
- Ctrl+K, Ctrl+F and F1 come through `Page`'s keystroke observer, not bindings; over the game the HUD binds Ctrl+F itself.
- Art of the open game sits under `image_cache(retain_all(id))`: `img`'s own cache keeps every picture decoded until quit.

## Decisions
- `Trainers` loads the open game's trainer only: the API cuts a client off after about ten trainer requests.
- Every header control calls `occlude()`: GPUI picks the window control area by the first hitbox.
- Quit drops the tray icon first (quitting skips drops), stops a live trainer, then quits on `Ended` or after 5 s.
