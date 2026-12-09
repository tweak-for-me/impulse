---
paths:
  - "crates/shell/src/map/**"
---

# shell map

The map's model (`Maps`, `Board`), the modal, the minimap and the live map. The `Tracker` and the `Run` they follow are `run`'s; the state and heading are `client::map`.

## Invariants
- `map` never names the overlay: `Maps` follows `RunEvent`s itself. A new gathering of offers replaces the task, so nothing of another game lands.
- Each part is its own entity drawn `cached`, observing the `Board`. The board notifies on what a person does, never per frame; the player's moves are `BoardEvent::Moved`, heard by the stage and `Nearby` only.
- Only the big board writes the user's state (the live board's `saves` are off; it adopts the big one's `Rc<Saved>`), blocking, on each change, in order; a board saves before it swaps or closes a map.
- Sync merges only through `Maps::merge`: the big board holding the map merges in memory, any other map in its files off the UI thread behind `state::claim` (as `Maps::erase` does).
- A dialog acts only on the map it opened on (`Board::map_target`); media attach only while the board holds that map and the pin lives.
- The user's pins are addressed by id, never by index; icons go by `Face`, never a group's index. A pack's records are read-only: a change reaches My map's only.
- A hidden map pin never shows, not even to a search.
- What needs the trainer (place the player, teleport) shows only where the open game's copy can and works only while the game runs, saying why. Distances are game units, never metres.
- Paint allocates nothing per pin or label; frames are asked only while something moves; a tile is asked only when `Tiles::covers` it, and `Retry` waits without a timer.
- Anything laid over the stage calls `occlude()`. Clips paint with `paint_surface` on the window's D3D11 device, never through the atlas. Pin links open only `http(s)`.

## Traps
- The map's keys (`keys.rs`): Escape, Ctrl+F, Ctrl+B anywhere in it; the rest only on the canvas's layer, so a field never takes them.
- Images are freed through `window.drop_image` in the window that drew them, never what the last frame drew or a load just brought. A window's atlas holds one copy for all its views: `KeptPictures::want` gives back what a window draws no more.
- A snapshot copy is shared only between the same map and locale; a board taking the other's before it `settled` loads its own too.
- NEXT UNFOUND from a key needs a fix: the live map follows the run only while the MINIMAP, NEARBY or TRACKING dock shows.
- TELEPORT BACK is the live run's, whatever page shows: it goes exactly to the last teleport's `from`, then forth.
- The tracker keeps the heading for the whole run on the leaseholder's `Frame`; a lease with another frame starts it over. Closed, a board shows the last fix and a stale bearing.
- Tiles are decoded with a 1 px border: the atlas filters across an image's edge.
- Hidden regions are saved by `Region::id`; titles older builds saved stay `hidden_labels` until `View::resolve` names them.

## Decisions
- The camera turns about the view's middle: tiles drawn under one turn (`paint_image_transformed`, D3D11 only), pins, labels and regions upright through `to_view`.
- A closed map forgets its pins after 3 minutes unless a trainer is live in its game.
- COMPARE ON MAP's original is memory only.
