# GPUI map probe

A standalone experiment, not a second panel map. No game, account, provider files, commands or pairing needed. The data is a generated island, 10,000 points, labels and a player at the center. A separate Cargo workspace keeps the experiment out of the desktop build. `view` borrows the desktop camera and label painter directly for this spike. It owns its GPUI stage, not the desktop board. `src/lib.rs` boots a single-threaded web platform, registers fonts and fetches JPEGs.

## Run from the repository root

- `rustup target add wasm32-unknown-unknown` once. Keep the sibling `tweak-ui` checkout on the matching branch.
- `scripts\map-spike.ps1` builds into `target/map-probe/map`. The first build installs the pinned `wasm-bindgen` CLI under `target/map-tools`.
- `uv run --with playwright python -I web/map/probe.py` uses an installed Chrome, a loopback HTTP server, a 390x844 viewport at 2x, and 1x and 4x CPU runs. The server stops with the test. The GPU is still the PC's. Screenshots go to `target/`.
- For a phone: install the panel dependencies with `pnpm --dir web/panel install --frozen-lockfile`, then run `scripts\map-spike.ps1 -Embed` and `cargo build --release`. Start that executable and open **Map** in the remote panel, or visit `/map` on the panel origin. Regular `scripts\panel.ps1` and the repository gate rebuild the panel without the probe. Rebuild the executable after switching.

Drag to pan. Wheel to zoom. Ctrl-drag to turn. On touch, use two fingers for zoom and rotation. `/map?whole` loads the 4096-square JPEG instead of the pyramid. `/map?auto` lets GPUI choose the renderer; the default forces WebGL2 even on localhost.

## Measurements

`window.mapStats()` reports the camera, frame and pinch counts, candidate cells, drawn markers, cached entries, JPEG decode, BGRA padding and tile paint CPU time in ms (cumulative). Paint includes atlas submission, not GPU completion. `wasmBytes` is linear memory capacity, not RSS or GPU memory. `map-ready` marks the first painted view with all tiles loaded. The gzip size is for comparison. The panel serves the raw module with `no-store`.

`pending` and `failed` describe the current view. `loading` counts all outstanding requests. `errors` and `retries` are cumulative. A trace waits for the view and all requests before and after the gesture, reports post-input decodes separately and rejects errors or retries. Intervals measure browser callbacks with a new GPUI draw, not display presentation. The test checks the backing size: Chrome's device-pixel content box can follow process scale instead of emulated DPR.

The index groups the fixed snapshot once at each zoom step. Each paint queries only cells touching a padded viewport before projecting or shaping. Tiles use at most four simultaneous requests and two decodes per paint. A missing tile can use a loaded ancestor. Failed requests release their slots; only visible tiles retry after 250 ms, 1 s and 5 s. After that reload to retry. The probe trims the cache to the active view and outstanding loads or timers after 64 entries. The single-image test deliberately measures the cost of a full decode on the main thread.

Checks: `cargo test --locked --manifest-path web/map/Cargo.toml --workspace` and `cargo clippy --locked --manifest-path web/map/Cargo.toml -p map-web --target wasm32-unknown-unknown --release -- -D warnings`.
