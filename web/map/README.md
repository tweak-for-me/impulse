# GPUI map and controls probe

One single-threaded WASM module, GPUI window and canvas. No game, account, provider files, real commands or pairing needed. The map is a generated island with 10,000 points. The sheet has 2,000 synthetic items in nested groups. The separate Cargo workspace keeps both out of normal builds. `view` borrows the desktop camera and label painter, not the board. The sheet uses `tweak-ui` controls and measured rows, not the desktop trainer or a live connection. `build.rs` resolves its English captions from the app dictionary.

## Run from the repository root

- `rustup target add wasm32-unknown-unknown` once. Keep the sibling `tweak-ui` checkout on the matching branch.
- `scripts\map-spike.ps1` builds into `target/map-probe/map`. The first build installs the pinned `wasm-bindgen` CLI under `target/map-tools`.
- `uv run --with playwright python -I web/map/probe.py` uses an installed Chrome, a loopback HTTP server, a 390x844 viewport at 2x, and 1x and 4x CPU runs. The server stops with the test. The GPU is still the PC's. Screenshots go to `target/`.
- For a phone: install the panel dependencies with `pnpm --dir web/panel install --frozen-lockfile`, then run `scripts\map-spike.ps1 -Embed` and `cargo build --release`. Start that executable and open **Map** in the remote panel, or visit `/map` on the panel origin. Regular `scripts\panel.ps1` and the repository gate rebuild the panel without the probe. Rebuild the executable after switching.

Drag to pan. Wheel to zoom. Ctrl-drag to turn. On touch, use two fingers for zoom and rotation. `/map?whole` loads the 4096-square JPEG instead of the pyramid. `/map?auto` lets GPUI choose the renderer; the default forces WebGL2 even on localhost.

Open **Mods** on the map, or load `/map?mods` directly. Add `&small` for 100 items. Search by name or number. Tap a section or group to fold it. **Online** toggles the simulated connection. **Replace** creates a fresh sheet with the same IDs. Edits to numbers are drafts until **Apply**. On a slider, swipe vertically to scroll or drag horizontally to preview. Release to set the value. A second finger cancels the preview. Reports arrive after 600 ms; a later request for the same item supersedes the earlier one. Switching screens keeps drafts and confirmed values, cancels pending requests and resets folds, search, scroll and camera. Nothing is stored across reloads.

## Measurements

`window.modsStats()` is null on the map. On the sheet it reports the number of items and matches, outline lines including headers, full outline passes, row builds, current and peak rows per draw (including pinned tab stops), editor creations, scroll offset and simulation counters. `mods-ready` marks the first measured rows. `writes` counts sends since the screen opened, including previous sheets after **Replace**. The Chrome probe accepts `--mods` or `--map` to run just one suite; the default runs both. List timings sample only intervals with both scroll movement and new row builds. The touch test compares 100 and 2,000 items at one viewport size, not all possible row layouts.

`window.mapStats()` reports the camera, frame and pinch counts, candidate cells, drawn markers, cached entries, JPEG decode, BGRA padding and tile paint CPU time in ms (cumulative). Paint includes atlas submission, not GPU completion. `wasmBytes` is linear memory capacity, not RSS or GPU memory. `map-ready` marks the first painted view with all tiles loaded. The gzip size is for comparison. The panel serves the raw module with `no-store`.

`pending` and `failed` describe the current view. `loading` counts all outstanding requests. `errors` and `retries` are cumulative. A trace waits for the view and all requests before and after the gesture, reports post-input decodes separately and rejects errors or retries. Intervals measure browser callbacks with a new GPUI draw, not display presentation. The test checks the backing size: Chrome's device-pixel content box can follow process scale instead of emulated DPR.

The index groups the fixed snapshot once at each zoom step. Each paint queries only cells touching a padded viewport before projecting or shaping. Tiles use at most four simultaneous requests and two decodes per paint. A missing tile can use a loaded ancestor. Failed requests release their slots; only visible tiles retry after 250 ms, 1 s and 5 s. After that reload to retry. The probe trims the cache to the active view and outstanding loads or timers after 64 entries. The single-image test deliberately measures the cost of a full decode on the main thread.

Checks: `cargo test --locked --manifest-path web/map/Cargo.toml --workspace` and `cargo clippy --locked --manifest-path web/map/Cargo.toml -p map-web --target wasm32-unknown-unknown --release -- -D warnings`.
