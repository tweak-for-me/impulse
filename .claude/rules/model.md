---
paths:
  - "crates/model/**"
---

# model

What the UI, a run and the sources share, in no source's terms: data and capability traits (`Source` and what a source may have), with only the logic every source must share. No I/O, no source name or UI text (but the chord names); `model` names no crate of ours.

## Invariants
- A listed look describes files, not programs. Only an active generation supplies a `LookSource`, and its settings have been resolved to numbers.
- A snapshot stream yields `Cached(Option)` first, then `Fresh(Result)` only when the copy was missing or stale. An `Err` keeps the cached value: a consumer never clears on it.
- Only `Ref` splits a `source:id`, only `StoreId` a `<store>:<id>`.
- `Process` is pid and creation time together; `Attach::attach` refuses a process that is no longer the one given.
- `Runner::prepare` runs before the game is looked for and refuses what cannot run; a `Plan::rival` is waited for after it, never ended by the run. `Plan::runner` runs exactly the cheat list of the `Trainer` that holds it: build both from one value.
- `Cheat::id` is unique in its trainer; `parent` is another cheat's `id`, listed before it. A `key` of `None` sets nothing.
- `Group::id`, `Pin::id` and `Region::id` stay across revisions: the user's state refers to them. A `revision` changes whenever its content does.
- A `Frame` is valid (`axes` a permutation of 0, 1, 2, `scale` never zero), its two scales may differ: a distance is told by `Frame::apart`, never on the plane; `Map.tile_sets` is never empty; `Tiles` zooms are ordered and bounded.
- An error is marked at its origin with `.context(Failure::new(kind))`; `detail` goes to the log only. A source names no UI place.
- `Layers` calls queue and return at once (they come from inside a draw). Dropping a `Session` ends the run; dropping `Attach::before_start`'s value undoes it without blocking.

## Traps
- `Args::clamp` never panics: trainers send `min > max`. Do not replace it with `f64::clamp`.
- `Rule`'s glob is remote data: it stays iterative and bounded. `Target::takes` is Wand's: a quoted program name cut, then a case-sensitive `contains`.
- `Cheat::hotkeys` may be shorter than `Kind::slots`: a missing slot is unbound.
- `position` and `teleport` are the game's own coordinates, valid only when the trainer says so; an axis not told is NaN.
- `set_folder` calls are ordered: an older one never saves over a newer.

## Decisions
- A source answers in the closest locale it has; its copy in another locale is stale; ids stay across locales.
- `Args::once`: each value is a write the game then owns: no rest, never kept or reset.
- `Kind::Text` goes through `Session::write_text`, never `set`: no slot, no value key, no collection holds it.
- `Offer::builds` `None` means the trainer names no builds: none is checked.
- `Cloud` is the user's own store beyond this PC, not a `Source`: the UI opens its sign-in page.
