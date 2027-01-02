---
paths:
  - "crates/shell/src/map/**"
---

# shell map

The map's model (`Maps`, `Board`), the modal, the minimap and the live map. The `Tracker` and the `MapRun` they follow are `run`'s; the state and heading are `client::map`.

## Invariants
- Custom world sprites belong to one approved style and scale. Raster them off-thread; preview images belong to the open view, not the plugin. A missing role keeps its native template.
- `map` never names the overlay: `Maps` follows `RunEvent`s itself. A new gathering of offers replaces the task, so nothing of another game lands.
- Each part is its own entity drawn `cached`, observing the `Board`. A player's move is `BoardEvent::Moved`, not a board notify. An open list updates visible distances and only Nearest reorders it. Neither changes membership or Found totals.
- Filter, group, progress, pin and pack changes invalidate sidebar membership, including after sync. Search narrows the view. Show More and folds never limit bulk actions or Track Nearest.
- Hidden and empty groups stay manageable. Their visibility controls cover the whole group, but Found actions only change matching places, once per shared mark. A refresh invalidates pending confirmations.
- Only the big board writes the user's state (the live board's `saves` are off; it adopts the big one's `Rc<Saved>`), blocking, on each change, in order; a board saves before it swaps or closes a map.
- Sync merges only through `Maps::merge`: the big board holding the map merges in memory, any other map in its files off the UI thread behind `state::claim` (as `Maps::erase` does).
- A dialog acts only on the map it opened on (`Board::map_target`); media attach only while the board holds that map and the pin lives.
- The user's pins are addressed by id, never by index; icons go by `Face`, never a group's index. A pack's records are read-only: a change reaches My map's only.
- A hidden map pin never shows, not even to a search or as the tracked one: tracking goes over to its copy, or stops.
- Who tells where the player is goes by the map (`MapRun::tracker`, `Map::places`): the trainer's session, or the run's `eye` on a map in the camera's coordinates. With no trainer that tells it, `MapRun::fitted` does: the same camera through the `Fit` an earlier trainer taught. Both camera trackers hear the camera moved to where the player stands in third person: by `GameProfile::behind`, else by the `camera_offset` a look around taught (`client::camera::Orbit`). Never mix the two on one map.
- Only an untied source map takes a user's calibration. `Map::tied_to` names its game; `Places::Camera` alone can also be the source's own frame. `Maps` owns the places told and the next step (`TieStep`), for the map's `Tie` and the overlay's notes alike; the stage only carries what is moved.
- A map of the user's own has no frame until the camera is found: `BoardEvent::Begun` hands the first sight to `Maps::begin_own`, which makes it once. Such a board waits for the camera even while closed. It has no tiles (`Tiles::template` is `None`): the stage paints a grid.
- Live position and teleport follow the same capable session, not the selected tab. When it leaves, pending moves expire even if a sibling is still live. Distances are told in metres: an engine counts in metres or centimetres, and `Frame::metre` tells which by the units across the plane. Whatever counts from the player to a pin goes by the pin's place in the game (`Frame::lies`), never by where the catalog draws it: `at` may be tens of metres off, and only paints.
- Paint allocates nothing per pin or label; frames are asked only while something moves; a tile is asked only when `Tiles::covers` it, and `Retry` waits without a timer.
- Anything laid over the stage calls `occlude()`. Clips paint with `paint_surface` on the window's D3D11 device, never through the atlas. Pin links open only `http(s)`.

## Traps
- One side at a time (`client::map::screen::Side`): the places on the left or the pins' settings on the right (`pins/`), in the window and in the overlay's dock alike. What only the overlay knows, the way into the game and the camera, comes to the map as views (`MapView::set_slots`); the camera's stays under the scroll, for all of it hangs on that, and its icon (`sign`) beside the readout, in a dock too. Its rows are the kit's `setting_row`.
- The map's keys (`keys.rs`): Escape, Ctrl+F, Ctrl+B, Ctrl+P anywhere in it; the rest only on the canvas's layer, so a field never takes them.
- Images are freed through `window.drop_image` in the window that drew them, never what the last frame drew or a load just brought. A window's atlas holds one copy for all its views: `KeptPictures::want` gives back what a window draws no more.
- A snapshot copy is shared only between the same map, game, revision and locale; a board taking the other's before it `settled` loads its own too.
- Each open stage owns its pin buffer. The map and minimap can share the map copy, not the mutable visibility mask.
- A retained phone watch keeps the chosen map, not a tracker lease. A visible phone shares the open board's fixes or takes a secondary lease that never changes the minimap's frame. Content, the chosen map, Found and the tracked target are shared, cameras and filters are not.
- NEXT UNFOUND from a key needs a fix: the live map follows the run only while the MINIMAP, NEARBY or TRACKING dock shows, its pins stand in the game (`Maps::set_standing`) or autofind is on, which follows the player with nothing shown too.
- TELEPORT BACK is the live run's, whatever page shows: it goes exactly to the last teleport's `from`, then forth.
- The heading is the way the game's camera looks once `overlay::camera::GameCamera` tells it (`Tracker::look`), else the way walked. The tracker keeps the latter for the whole run on the leaseholder's `Frame`; a lease with another frame starts it over. Closed, a board shows the last fix and a stale bearing.
- Tiles are decoded with a 1 px border: the atlas filters across an image's edge.
- Hidden regions are saved by `Region::id`; titles older builds saved stay `hidden_labels` until `View::resolve` names them.

## Decisions
- The place told last is exact and the older ones share the error: a marker stays where it was put. One that fits none of the others is told (`Told::loose`), for an average hides it.
- The player's walk is drawn a step at a time, half a device pixel, not every frame: all on the map sits on whole pixels, and in the game each frame of a pane costs a copy and a message.
- The camera turns about the view's middle: tiles drawn under one turn (`paint_image_transformed`, D3D11 only), pins, labels and regions upright through `to_view`.
- A place with no height takes the player's only once the trainer told one, else its teleport is off and says so: at 0 the player could land under the ground.
- A closed map forgets its pins after 3 minutes unless a trainer is live in its game.
- Autofind leaves the user's own pins alone: they mark places to come back to, and a hidden Found would take a camp off the map. A pin with no known height takes a stay, or a flight over it would find it. One the user marks unfound on the spot waits for the next visit.
- COMPARE ON MAP's original is memory only.
- The layers are one choice for every map (`MapScreen`), as a phone's are: set per map, each map had to be told again. A view that keeps its own changes its map alone; `View::look` is what a map shows, a projection.
- An AV1 clip with no decoder says so in its place, with the extension's link, not as a `Trouble` dialog: it concerns the one clip on screen.
