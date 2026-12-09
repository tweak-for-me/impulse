---
paths:
  - "crates/client/**"
---

# client

The app's logic without GPUI: what `shell`'s entities hold and decide, and the files that keep it. Data in, data out: blocking functions the caller runs off the UI thread, no executor of its own.

## Invariants
- Until the user agreed (`Registry::consent`), nothing that touches an account is polled. A registration's streams end when it is removed or replaced; the registry's lock is let go before a source is asked. A plugin enters and leaves only through `plugins::Plugins`.
- Keys are the source's ids: no code here splits a `Ref` or names a source, and no source id or name goes into a panel view. An id reaches a file name only through `storage::name`.
- An app file is a `Stored<T>` opened from its `Paths` entry, a constructor takes `&Paths`; `edit` saves at once, blocking: tiny files only. A new field is `#[serde(default)]`; a change of keys or shape is a new version with its step in `migrate`.
- `client::run` is the only code here that reaches `agent`, and names no source. `Runner::prepare` refuses before any game starts; with `Launch::Required` a running game is refused as `Restart` before `before_start` touches the install.
- A cheat is set on only while its parent is on, and sent on only once the session took the parent's activation; to rest it always can. A refused write goes back to the last value the session took, unless written since.
- A protocol change bumps `api::VERSION` and regenerates `web/panel/src/api.ts` (`IMPULSE_BLESS=1 cargo test -p client api`). `Devices` keeps token hashes only.
- Strings a frame prints are made once (`Game::name`, `Pack::badge`); `shell` shares them without a copy. `media` keeps an absence (404) as an empty file, not asked again until `forget_missing`.

### Map state
- A record's delete is a tombstone a later sync or import carries, never a removal; a removed pack is a tombstone first; an account import only adds. Change a pin only through `PinEdit`, `move_pin`, `place_pin`, `delete_pin`.
- A pack is a layer, keyed `<pack id>/<id>` in memory, never written into My map's files; its file is replaced whole. `Pack::parse` runs wherever a pack is read, reads are bounded, and a media file is kept only if its bytes are its name's.
- One writer per map across threads: `state::claim` (never waits); a board that holds the map merges in memory instead.
- Sync merges, it never overwrites: each PC writes only its own bundle and merges the others' (last stamp wins, a delete at an equal one); a bundle of a newer `v` is left as it is; the `Cursor` moves on only after a merge is on disk. A file no map names leaves the store only after `GRACE_MS`, in a round that took everything whole.
- A map's first load takes over 0.7's folder or the older file whole; the older files are never written or removed. An export holds no account id.

## Decisions
- `games`, `sign_in`, `form`, `log_in` are the first source's: one game source is assumed; a second one needs them merged.
- Sync files are one object each (`f-<name>`), never packed: already compressed, and one copy serves every map and PC.
- A view, `Preset.pack` and packs are not synced (a view is this device's; packs not yet).
- Stepping follows Wand's, except that `round_to` keeps the decimals of `min` too.
