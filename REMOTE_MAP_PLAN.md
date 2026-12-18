# Interactive map on the remote panel

Status: implementation on `0.13.0`. The exit checks below distinguish automated coverage from device testing.

Put a phone beside the game, open Map and follow the player with the desktop map closed and the HUD off. Pan ahead, pick a place and track it. The HUD points to the same place if enabled. Mark it found on either screen and the other catches up. Moving the phone's camera never moves the desktop's.

The PC runs Impulse. The browser and the Android app use the same Vue page served by that PC. No screen streaming, standalone map site, second sign-in or native Android map.

## What ships

| In the panel | On the PC only |
| --- | --- |
| Browse the selected game's map, even without a trainer | Link maps, manage sources, sign in, import account data |
| Pan, zoom, rotate, reset north, choose a tile set | Set desktop and minimap preferences |
| Search, filter groups and progress, show labels and regions | Create or edit saved views, categories, groups and icons |
| Inspect map pins, personal pins and the result of enabled packs | Place pins manually, move, edit, hide or delete them; manage attachments |
| Pin Here, with or without a screenshot, while tracking the player | Capture the game window and store the attachment |
| Mark one place Found or Unfound | Bulk progress changes, resets, sync and data cleanup |
| Follow the player, track a pin, stop tracking | Configure Nearby, the HUD, hotkeys and player appearance |
| Confirm a teleport to an eligible pin during a live run | Teleport to arbitrary coordinates, configure height and use Teleport Back |

**No uploads.** The phone sends commands, never files, blobs, data URLs, file paths or URLs for the PC to fetch. No file picker, drag and drop, phone capture, clip recording or upload endpoint. The PC serves tiles and resolved marker icons. Pin cards start with text, progress and actions. Personal photos, pack attachments and video stay off the wire in this version.

**No pack UI or pack protocol.** Install, update, enable, disable, compare, import and export on the PC. The panel sees the resulting pins, groups, icons and counts. Switching a pack on the PC updates the phone. Temporarily comparing against Original on the desktop does not. Found changes the user's progress, never a pack's records.

**No remote key handling.** Use explicit actions, not simulated key presses. Keep keyboard navigation in the browser and the existing read-only key hints on wide trainer pages. No map keycaps, rebinding or global shortcuts. Leave the trainer's controls, pins, collections and reset alone.

**Pin Here** asks the PC for a fresh player position on this map. The optional screenshot comes from the game window on that PC and stays there. Neither command opens an editor, moves the desktop camera or changes group visibility.

## State and lifetime

- **One game, one selected map.** Follow the game already open in the library. Use `Maps`' chosen offer, falling back to the first available one. Include linked and matched offers. For the first release the PC chooses between maps; the phone can switch the ground's tile set independently. Never change the desktop selection to satisfy a phone.
- **One writer.** The main board remains the owner of `Saved`, even with its window closed. Keep `Maps::merge`, file claims and sync intact. The panel gets a read-only projection and sends intents back through `Maps`. No third, writable board or second save file.
- **One target per run.** `Maps` owns tracking and advancement after Found. The phone's selected card is not the tracked target. Closing the phone releases its demand for fixes, not the target the player chose. Ending the run clears live state, not the browsable map.
- **One view per screen.** Camera, rotation, tile set, follow mode, search, temporary filters, scroll and selection live in that viewer's memory. Start from the map's defaults, not a desktop search or drill-in. Do not write the PC's `view.json` or use browser storage. Drop the view on a game or map change.

### Keep the map alive without opening a window

Today `Maps::open` loads the main board, `Maps::follow` checks whether it is open, and `follow_minimap` depends on HUD demand. An incidental cached board can be for a previous game. Reading whichever board is loaded will fail on a cold start.

1. Separate **shown on desktop** from **needed by a viewer** in `crates/shell/src/map/maps.rs`. Extract the load decision from `open`. A remote viewer must not set the modal's open bit, steal focus, enable a dock or save a desktop camera.
2. Give the map owner a subscription per visible panel socket, not per paired device. Two tabs can share a cookie. The first subscriber requests the selected map through the existing disk-first `Registry::map` path. Reuse a matching copy by map and locale. Keep a cached copy if refresh fails.
3. Include remote demand in retention, source replacement, relocalization, the delayed forget check and `Maps::in_use`. Do not erase a map under a viewer. The last unsubscribe restores the normal desktop retention policy. A trainer screen alone must not keep map work running.
4. Subscribe on entry to Map after a compatible hello. Unsubscribe on switching to Mods, hiding the page or leaving the game. Release on socket teardown, timeout, revocation and server shutdown even if the page never sends a final message. On resume or reconnect, subscribe again and get a current base.
5. Publish changes from the owner, not GPUI redraws. Cover installed copies, offers withdrawn, pack and pin changes, progress and incoming sync. `MapsEvent::Edited` alone misses merges in `board/merge.rs`. Desktop hover, search, selection and camera changes publish nothing.

## One Rust scene, two renderers

```text
model: Point, Frame, Tiles, map data
  |
map-scene: camera, geometry, placement and picking
  |                                    |
native Rust                            wasm32-unknown-unknown
  |                                    |
shell: GPUI stage + minimap            panel: Canvas 2D + Vue + @tweak/ui
```

Add `crates/map-scene`. Its only workspace dependency is `model`. Build it as a Rust library and a browser `cdylib` with a small wasm-only adapter. `shell` consumes the Rust library. Neither `client` nor GPUI belongs in the browser build. Keep the existing kit's web components; the desktop tile rotation path in `stage/ground.rs` relies on the fork's DirectX renderer.

| Move or extract | Keep with the platform |
| --- | --- |
| `stage/camera.rs`: transforms, bounds, tile ranges, level, fit and glide | Window size, device scale, touch, mouse and keyboard events |
| `stage/pins.rs`: clustering, draw order, hit tests and marker geometry | GPUI atlas, Canvas images, text shaping and theme tokens |
| Numeric parts of `stage/motion.rs` and `stage/paint.rs`: easing, visibility and placement | Frame scheduling, focus, menus, cards, labels' actual text metrics |
| Shared tile selection and fallback geometry where both renderers need it | Fetching, decoding, retries, image lifetime and cache eviction |

Keep `model`'s coordinate and tile math in place. Use the existing map types or small borrowed inputs; the browser should not have to construct a full `model::Pin` with strings to cluster points. Keep account access, pack resolution, progress rules, tracking and writes on the PC. Do not invent a cross-platform widget toolkit or a general drawing language.

Load numeric scene inputs once per content change. Pass compact arrays of visible tile keys, positions, marker handles and counts across the JS/WASM boundary in batches. Keep map coordinates in `f64` through projection. Hit-test the same geometry that was drawn. Pass time from the host. No callback per pin, JSON per frame or Vue component per marker.

### Work at scale

Use 10,000 synthetic places as the initial test case, not a product cap. Include dense clusters, overlapping copies, ungrouped marks, long names, labels and region outlines. Record explicit payload, decoded-image and visible-work limits in the first production-sized spike before wiring real content.

- On a new scene, index stable handles, search terms and spatial bounds. Rebuild search results and counts when their inputs change. Group at a zoom step, not on every pinch event. A pan must not change cluster membership at the viewport edge.
- Per frame, visit visible cells and bounded neighbors, cull before loading icons or shaping text, and reuse buffers. A player fix does not regroup pins, rerun search or rebuild the sidebar. Draw only on change or while motion continues.
- Bound decoded tiles by bytes as well as count. Load the center first, show a coarser tile while waiting and cancel obsolete requests. Release images, the WASM instance, large arrays and pending work when leaving Map. No permanent frame loop.
- Keep Canvas 2D unless a trace on a real phone shows drawing is the bottleneck. Start single-threaded. The LAN page is plain HTTP; do not require WebGPU, shared memory, a service worker or secure-context APIs.

## PC to panel contract

`crates/shell/src/map` exposes the projection and commands. `crates/shell/src/remote` subscribes through that public surface and translates to `client::api`. `crates/remote` handles authenticated transport only.

In `web/panel/src`, `app/` composes the new `map/` feature alongside `trainer/` and `library/`. The map uses `shared/`, `session/` and `i18n/`. Only `session/` talks to the PC.

### WebSocket: latest state and commands

The feed in `crates/client/src/api/link.rs` keeps only the newest view of each kind. A slow phone can skip intermediate revisions. Do not send a chain of patches or push the map to every paired device.

| Message | Meaning |
| --- | --- |
| `maps` | Capability for the open game. No map load, tiles or player polling. |
| `watch_map(game)` / `watch_map(null)` | Start or end this socket's demand. Repeated requests do not leak leases. |
| `map` | Game, base handle, scene generation (zero while pending or failed), progress revision and error. A pin edit replaces the scene but keeps the base, so the viewer keeps its camera and filters. |
| `player` | Run handle, scene, position or loss of fix, heading freshness, current target and capabilities. |
| `map(scene, found(pin, on))` | Set an explicit value. Repeating it cannot flip a mark twice. |
| `map(scene, track(run, pin))` / `stop(run, pin)` | Use the shared target. Bind stop to the run and target the user saw. |
| `map(scene, teleport(run, pin))` | A confirmed action on an eligible pin. Never accept a client-supplied destination. |
| `map(scene, pin_here(run, shot))` | Place a personal pin with a fresh fix on the PC. `shot` is a boolean. |

Only availability goes to all panels. Give each watching socket a subscription handle and send map state and live updates only while it watches. Include the socket identity in the app link: the current `Ask::Command` carries only the device ID. Dropping one socket must not release another tab's subscription.

Pin and asset handles belong to a scene, so all subscribers can read the same serialized snapshot. Resolve each pin back to its typed stable ID on the PC, never a row index or label. Map generations are independent of trainer sheets. A run restarting in the same game gets a new run handle.

Recheck the paired device, subscription, game, scene, pin and, for live actions, run and capability at execution. Reject stale requests with a worded refusal to the requester. Never queue commands offline or replay an action after reconnect. The PC's response is authoritative.

### HTTP: fetch only what changed

Reads under `/map/<scene>/` require a paired device with a watching socket:

| Resource | Contents |
| --- | --- |
| `scene` | Map name, bounds, tile sets and zooms, groups, resolved icons by handle, pin positions and names, labels and regions. For paged JSON this supplies the first bytes and `X-Map-Pages`. |
| `scene/<page>` | The remaining bytes of that snapshot, starting at page 1. Decode UTF-8 across page boundaries. |
| `progress/<revision>` | Complete Found state and owner-computed totals for that scene |
| `pin/<handle>` | Card detail on demand, including safe text and available actions |
| `tile/<set>/<z>/<x>/<y>` | One raster tile, addressed from the top left |
| `icon/<handle>` | A bounded raster icon from the current map, with a default if missing |

- Change the scene generation when content, locale, effective layers or handle meaning changes. A Found change normally replaces only progress. A player move replaces only live state. Fetch the newest revision, coalesce superseded reads and discard replies from old sockets, scenes or tile sets. Do not mix new progress with old geometry.
- Project through `Saved` and `Layers`, not the desktop's current `Board::shows` filter. Exclude hard-hidden pins from search and cards. Preserve replacements, shared Found marks and counts from `state/own.rs` and `state/layers.rs`. Search names, categories and groups locally; do not download every description for search.
- Serve through the existing device cookie and host checks, with `no-store` for map data. A handle is not authorization. Never expose provider IDs, credentials, raw source URLs, local paths or the user's account export. Pairing does not grant source consent. Mention personal pin text and live position in the PC's LAN disclosure; HTTP is not encrypted.
- Validate the tile set, zoom and coordinate range before shifts and `Tiles::covers`. Resolve row order and source on the PC. Reuse `client::media::tile` and the registry off the UI thread, including archive-backed tiles. Cache misses must work without a previous desktop visit. Serve validated raster bytes, never GPUI textures, arbitrary files or a generic URL proxy.
- Keep HTTP responses bounded. Serialize shared scene data once per generation off the UI thread. Page oversized results rather than dropping pins silently. Limit concurrent tile work, deduplicate in-flight keys and leave capacity for pairing and trainer controls. The server currently shares 16 connections and a 10 s deadline. A failed tile must not take the panel offline.

## Live position and actions

Reuse the run's `Tracker` and its lease mechanism. Ask at the minimap's cadence (250 ms) while a visible subscriber needs a fix. One run still makes one position request at a time. Send normalized plane positions, not a stream of rendered frames. Interpolate locally, snap on teleport, and stop showing a live heading when the fix is lost.

`Tracker::lease` currently resets the heading and last fix when its `Frame` changes. Do not let a phone on a different frame disturb the HUD. For this release show live position only for a matching run and compatible frame. Otherwise keep browsing available and say why live placement is unavailable. Test both orders of opening the HUD and phone.

- **Found:** works without a trainer. Use the main board's existing write path. A copy and its original share progress. The same change reaches the desktop, other viewers and normal PC sync.
- **Track:** use `Maps::track` and `stop_tracking`. Keep automatic advancement on Found and the run's existing route logic. Distances use game units. A local filter does not reassign the shared target.
- **Teleport:** use the existing pin eligibility, height, lift and return-point logic. Resolve against the current run even with the desktop modal closed. A tap on the map only selects. Require a second explicit press in the card, cancel confirmation on any target or session change and block repeats while pending. Report failure to the requester. A late completion must not update a new run's return point.

## Browser and Android UI

- Offer Mods and Map when the open game has a map. Keep the library, connection status and session controls reachable. Map availability must not depend on a ready trainer. A missing map, failed WASM load or failed refresh leaves Mods usable.
- Phone: fill the available area with the map. Put search, filters, follow, north and zoom within reach. Use `TwModal` for the place card and filters, a sheet on a phone. Keep `TwDrawer` for the library. On wide screens use `useWide` and show the place list beside the map. Fit a selected pin into the uncovered area.
- Drag to pan, pinch about the fingers, turn with two fingers, tap a cluster to zoom and a pin to inspect. Support mouse and wheel too. Manual pan suspends follow. Capture pointers only on the canvas. A cancelled gesture, lost capture, second finger or hidden page cannot select or commit an action.
- Provide a searchable `WindowList` alternative to picking on canvas. Keep selection and focus by ID across filtering and recycling. Show counts for all matches, not mounted rows. Back and Escape dismiss the top layer first. Use the kit's touch targets, theme and motion settings. Localize panel captions through `panel-*`; render untrusted descriptions as text.
- Keep `android/` a WebView of the same origin. No new bridge commands, permissions or APK assets. Check Back, rotation, sleep, renderer recreation and reconnect on WebView 111 or later. Do not rely on a desktop viewport emulating a phone GPU.

## Implementation order and exit checks

Each step should be testable before the next. Keep the map entry hidden until its data path works. The checkboxes track implementation, not design decisions.

### 1. Extract the scene without changing the desktop

- [ ] Record desktop map and minimap behavior for camera fit, rotation, tile boundaries, clustered and selected pins, and follow. Include single-image and bounded tile sets.
- [x] Add the workspace dependency, `crates/checks/src/graph.rs` edges, crate entry in `CLAUDE.md` and rule glob. Move existing math and tests, switch both GPUI consumers, then remove their old implementations.
- [x] Run the native scene suite and compare its reference frame to WASM. No GPUI dependency or new saved-state format.
- [ ] Run the full Windows gate and compare desktop rendering with the previous build.

### 2. Prove the browser renderer and build

- [x] Build the crate for `wasm32-unknown-unknown`. Check inverse transforms, high zoom, tile seams, grouping, picking and tile size at different pixel ratios.
- [x] Exercise generated tiles, 10,000 pins and a moving or missing player in Chromium and WebKit (`/?demo&run=live`, add `&lost` for a lost fix).
- [x] Build WASM before Vite in dev, verify and release scripts. Install the target in CI and release jobs. Serve the hashed asset as `application/wasm` and test that Cargo embeds it.
- [x] Budget the initial code (500 KiB), fonts (160 KiB) and lazy map including WASM (128 KiB) separately. Verify no map download on Mods.
- [ ] Verify the Android WebView on plain HTTP and the release's 64 MiB limits for both EXE and ZIP.

### 3. Make the PC map available without a window

- [x] Add demand to the main board and separate scene, progress and live updates. Test projection without desktop filters and route advancement in a pack group during Compare Original.
- [x] Test two sockets with one cookie, release one, revoke a device and reject stale handles and revisions.
- [ ] With a paired PC, verify one cold load, no modal or HUD, no desktop view write and release after the last socket. Check a stale disk copy, failed refresh, game switch, sync, pack removal and erase while watched.

### 4. Deliver a read-only map end to end

- [x] Extend `client::api`, the shell bridge and the transport. Bump `api::VERSION` to 7. Generate all panel types with `IMPULSE_BLESS=1 cargo test -p client api`; never hand-edit `web/panel/src/api.ts`.
- [x] Wire the PC tile cache, session reads, progress, search and cards. Test numeric paths, rejected uploads, cookie checks, stale generations, cancelled reads, newer progress after an error and paged UTF-8.
- [ ] Exercise cold and warm provider loads, a mismatched protocol and reconnect during a download on a paired device.
- [ ] Pair a browser and the Android app to the Windows build. Pan independently on both. Switch packs on the PC, change language and reopen the map. The views agree on content without sharing cameras.

### 5. Add live play and writes

- [x] Add live fixes, a shared target, Found/Unfound, Track/Stop, confirmed pin teleport and both Pin Here actions. Test browser commands, a lost fix and confirmation cancellation on a restarted run with a simulated PC.
- [x] Test a replacement sharing a Found mark with its original, disabling its pack, a moved pin's stale handle and quiet insertion with My Pins hidden.
- [ ] Verify the running app refuses live commands without a run, for the wrong game or without the requested capability.
- [ ] Try both Pin Here actions with the desktop map closed and open. Check a lost fix, a restarted run and switching maps during capture. Only the PC should hold the shot. Neither action should change the desktop view.
- [ ] Start with a pack that replaces a chest. Find the replacement on the phone, then disable the pack on the PC. The original chest returns as found, the count includes it once, and a stale action on the replacement is refused.
- [ ] Cover duplicate Found, a replacement sharing progress, a pin removed during confirmation, a slow viewer skipping revisions, simultaneous PC and phone changes, and disconnect during an action. No stale action, replay or second writer.
- [ ] With the PC map closed and all HUD docks off, follow on the phone. Enable the minimap, track a place, mark it found and verify the next target. Hide the phone and close the HUD. Check that position requests stop when the last consumer leaves.

### 6. Release checks

- [x] Count mounted rows, visible candidates and tile requests at a fixed viewport. Check idle frames and bitmap disposal across three open/close cycles. Verify Mods and retry after a failed WASM request.
- [x] Run `pnpm --dir web/panel verify`, test the embedded WASM and check the app with and without remote. Document map controls, the LAN boundary and desktop-only features in the README.
- [ ] Exercise trainer controls during cold tile loads. Measure frame delivery and peak memory on a phone, desktop private working set, EXE and ZIP sizes. Run `scripts\check.ps1` and a fresh full Windows build with the panel installed.

## Implementation checks

- The initial page is 491,197 bytes before fonts (436,055 JS, 54,684 CSS, 458 HTML). Map adds 102,439 bytes on demand (33,645 JS and 68,794 WASM). Mods requested no map code, module or data.
- Native and WASM tests used the same 10,000 points. At 800 x 600 and span 1,024, both returned 294 visible markers representing 7,742 pins and 16 tiles. The turned 390 x 844 test visited fewer than 100 candidates at span 20,000 and matched exhaustive paint order.
- Chromium and WebKit, simulated PC over plain HTTP, 390 x 844 at 2x: 14 search rows mounted and 154 tile requests in the final interaction run. Both opened Map without a ready trainer, searched for the last pin, issued the supported commands and released the watch on Mods. The dev demo kept the query across Pin Here, reset it on a new base and stopped movement on Mods.
- Three Canvas lifetimes per engine: all loaded bitmaps closed (523 Chromium, 521 WebKit). After settling, no redraw in six frame opportunities, including focus at a corner. These are synthetic checks, not phone FPS or peak memory measurements.
- Limits: 262,144 pins, 4,096 tiles per frame, 96 MiB of retained tile bitmaps and 16 MiB of icons. A viewer requests at most four tiles and two icons at once. The server admits eight map reads; twelve backing jobs can remain across scene changes. A scene spans at most four 16 MiB responses. A tile is at most 8 MiB and 4,096 pixels per side.
- Checks passed: 105 panel tests, 25 scene tests and 20 repository checks. Incremental Windows VM checks passed for 257 client, 16 transport and 7 focused shell tests, Clippy and both app configurations. No live game, paired Android WebView or release build was used.

## Evidence before implementation

A temporary browser probe compiled the existing `camera.rs` and `pins.rs` against `model` with the two marker dimensions supplied separately. On 10,000 synthetic pins it returned 625 clusters at one scale and 10,000 markers at another. Projection and hit tests passed at three angles in Chromium 153 and WebKit 26.4 on a simulated non-secure HTTP origin. The probe was 37,629 bytes. It did not test Canvas rendering, LAN transfer, Android or frame rate.

The local panel build measured 510,062 bytes for JS, CSS and HTML before this work. The current 500 KiB limit leaves about 2 KiB. A dynamic import alone does not change the budget because the Vite check sums all emitted chunks.
