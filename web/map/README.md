# GPUI pin drawer trial

The remote panel stays on Vue. Only this opt-in map runs in a single-threaded WASM module, GPUI window and WebGL2 canvas. The desktop and browser compile the same camera, labels, group counts, marker artwork, grouping, hit testing and card header. The generated island, 10,000 synthetic `model::Pin` records, tile loader, gesture routing and drawer live in the probe. No game, account, provider files, live commands or pairing. `build.rs` resolves English captions from the app dictionary.

## Try it

- `rustup target add wasm32-unknown-unknown` once. Use the sibling `tweak-ui` checkout on the matching branch.
- From the repository root, `scripts\map-spike.ps1` builds into `target/map-probe/map`. The first build installs the pinned `wasm-bindgen` CLI under `target/map-tools`. Serve only `target/map-probe` on a private test origin and open `/map/`.
- To try the panel link, install panel dependencies with `pnpm --dir web/panel install --frozen-lockfile`, then run `scripts\map-spike.ps1 -Embed` and `cargo build`. Open **Map** in that executable's remote panel. Regular `scripts\panel.ps1` and the repository gate rebuild the panel without the probe. Rebuild the executable after switching.

Tap a numbered circle to zoom, or a pin head for the drawer. Tap another pin to switch. **Found** and **Track this pin** only change local state until reload. No navigation or game commands. Drag the heading down to dismiss, tap empty map space or the cross, or use Back or Escape. Drag the map to pan. Pinch and twist with two fingers. With a mouse, wheel to zoom and Ctrl-drag to turn.

`?whole` loads a 4096-square JPEG instead of the pyramid. `?auto` lets GPUI choose the renderer; the default forces WebGL2 even on localhost. The old combined mod-list experiment is available in Git at `0bf62e78`, not in this build.

## Checks

- `cargo test --locked --manifest-path web/map/Cargo.toml --workspace`
- `cargo clippy --locked --manifest-path web/map/Cargo.toml -p map-web --target wasm32-unknown-unknown --release -- -D warnings`
- `uv run --with playwright python -I web/map/probe.py` runs Chrome over loopback HTTP at 390x844 and DPR 2. `--drawer` runs only the drawer checks; `--map` only the camera, tile and WebGL checks, including 4x CPU throttling. Screenshots go to `target/`. The GPU is still the PC's. The server stops with the test.

`window.mapStats()` reports camera, frame and pinch counts, candidate cells, drawn markers, sample hit positions, selected ID, drawer offset, local actions, cached entries, JPEG decode, BGRA padding and tile paint CPU time in ms (cumulative). Paint includes atlas submission, not GPU completion. `wasmBytes` is linear memory capacity, not RSS or GPU memory. `map-ready` marks the first painted view with all tiles loaded. The gzip size is for comparison. The panel serves the raw module with `no-store`.

`pending` and `failed` describe the current view. `loading` counts all outstanding requests. `errors` and `retries` are cumulative. A trace waits for the view and all requests before and after the gesture, reports post-input decodes separately and rejects errors or retries. Intervals measure browser callbacks with a fresh GPUI draw, not display presentation. The test checks the backing size: Chrome's device-pixel content box can follow process scale instead of emulated DPR.

The index groups the fixed snapshot once per zoom step. Painting and picking use only a padded viewport. Found updates one cell per level. Tiles use at most four simultaneous requests and two decodes per paint. A missing tile can use a loaded ancestor. Failed requests release their slots; only visible tiles retry after 250 ms, 1 s and 5 s. After that reload to retry. The cache trims to the active view and outstanding loads or timers after 64 entries. The single-image test deliberately measures the cost of a full decode on the main thread.
