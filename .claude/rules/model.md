---
paths:
  - "crates/model/**"
---

# model

What the UI, a run and the sources share, in no source's terms: data and traits, with only the logic every source must share.

## Surface
- `Source` (`id`, `texts`, `bundled`, `name`) and its capabilities, each implemented only where the source has it: `Accounts` (`sign_in`, `form`, `log_in`), `Games`, `Trainers`, `Imports` (`kind`, `imported`, `import`, `remove`: trainers the user brings as files), `Maps`, `AccountMaps`, `Titles`, `Downloads`, `Folders`, `Caches`, `Overlays`, `Setup` (`parts`, `check`, `get`; a get dropped before `Installing` keeps nothing; a part without `get` comes only from `elsewhere`; an `optional` one only some of the source's work needs). `Snapshot` and `SignIn` (`Failed` carries the `Failure`) are their answers.
- `Cloud` (`list`, `put` (over an object it keeps its name), `delete` over `Object`s of a name that is not unique, told apart by `handle`; `quota`, what the account may hold; `upload` a file read as it is sent, `open` a blocking reader of an object's bytes, a failed read the connection's): the user's own store beyond this PC; not a `Source`. It fails as `Offline`, `SignedOut`, `Full` or `Internal`. `CloudAccount` (`account`, `sign_in` giving the page to open and the wait for the answer, `sign_out`) says who is signed in; the UI opens the page.
- `trouble`: a known cause the user fixes on their PC (`Trouble`), `report`ed where it shows, once per run; `heard` gives them to the one listener, the shell's.
- `SourceId`, `Ref` (`source:id`; only `Ref` splits one), `StoreId` (`<store>:<id>`; the one place that splits one), `Text`, `Locale` (BCP 47), `Failure`.
- `Game`, `Offer`, `Installation`, `Process`, `Target`, `Rule`, `Rival`, `Chord`: games, installs, the game's process and how a trainer names it.
- `Trainer`, `Cheat`, `Kind`, `Args`, `Plan`, `Launch`, `Runner`, `Attach`, `Live`, `Session`: a trainer and a run (`prepare`, `attach(Process, build)`, set values, stop). `Attach::before_start` readies an install; dropping its value undoes it without blocking.
- `Canvas`, `Layers`, `CanvasEvent`: the overlay inside one game. `Layers` calls queue and return at once (they come from inside a draw); dropping the `Canvas` closes its layers.
- `Installed`, `Approval`, `Setting`: a plugin as the UI shows it.
- `Map`, `MapOffer`, `Tiles`, `Frame`, `Pin`, `Group`, `Region`, `PIN_LINK`, ...: a game's map.

## Rules
- A snapshot stream yields `Cached(Option)` first, then `Fresh(Result)` only when the copy was missing or stale. An `Err` keeps the cached value: a consumer never clears on it.
- `Rule::matches` is case-insensitive. `image` is a whole-name path suffix (`*` inside one name); without it the install folder or an `alternate` is a prefix at a `\` boundary. The glob stays iterative and bounded: the pattern is remote data. `Target::takes` is Wand's: a quoted program name cut, then a case-sensitive `contains`.
- `Process` is pid and creation time together. `Attach::attach` refuses a process that is no longer the one given.
- `Runner::prepare` runs before the game is looked for and refuses what cannot run. A `Plan::rival` is waited for after it, never ended by the run.
- `Plan::runner` runs exactly the cheat list of the `Trainer` that holds it: build both from one value.
- A source answers in the closest locale it has; its copy in another locale is stale. Ids stay across locales.
- `Cheat::id` is unique in its trainer. `key` may be shared, or `None`: it then sets nothing. `parent` is another cheat's `id`, listed before it: this one works only while that one is on.
- `Kind::slots`: toggle and button 1, number, slider and selection 2 (decrease, increase), `Unknown` 0. `Cheat::hotkeys` may be shorter than the slots: a missing slot is unbound.
- `Args::clamp` never panics: trainers send `min > max`. Do not replace it with `f64::clamp`.
- `Args::once`: each value is a write the game then owns. It has no rest, starts at `clamp(0.)` and is never kept or reset.
- `Offer::builds` `None`: the trainer names no builds, and none is checked.
- A run ends with its outcome: an `Event::Failed` last says why it ended by itself (not the game closing), a `stop` `Err` that its cheats may stay on.
- Dropping a `Session` ends the run. `position` and `teleport` use the game's own coordinates, valid only when the trainer says so; an axis not told is NaN.
- `Group::id`, `Pin::id` and `Region::id` are stable across revisions: the user's state refers to them. A `revision` changes whenever its content does.
- A `Frame` is valid: `axes` a permutation of 0, 1, 2, `scale` never zero. `Map.tile_sets` is never empty. `Tiles`: `min_zoom <= max_zoom <= MAX_ZOOM`; `bounds` excludes its right and bottom edges.
- `set_folder` calls are ordered: an older one never saves over a newer.
- An error is marked at its origin with `.context(Failure::new(kind))`; `From<anyhow::Error>` finds the mark, else `Internal`. `detail` goes to the log only. A source names no UI place; a run's kinds name the step that failed.
- No I/O here, no source name or UI text except the chord names. `model` names no crate of ours.
