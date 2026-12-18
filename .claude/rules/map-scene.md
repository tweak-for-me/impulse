---
paths:
  - "crates/map-scene/**"
  - "web/panel/src/map/scene*.ts"
---

# map-scene

The map's numbers both renderers share: the camera, pin grouping, hit tests, a frame's visible markers and tiles. It builds natively for `shell` and as a `cdylib` for the panel's WASM. It knows `model` and no window, GPUI, I/O or clock.

## Invariants
- Grouping follows the zoom step (`pins::step_of`) and `apart`, never the camera's position: a pan keeps every group. A frame only culls.
- `hit` tests the markers the last `frame` listed, so a pick matches what was drawn.
- Work is bounded by `MAX_PINS` and `MAX_TILES`; a frame past the tile bound lists none, a scene past the pin bound is refused. A host's NaN or infinity is replaced, never propagated.
- The WASM exports (`exports.rs`) are the only code that may be `unsafe`, one `no_mangle` attribute each; a scene is per module instance, with no state shared across instances. Offsets they return stay valid until the next call.
- `web/panel/src/map/scene.ts` is the exports' only caller; its contract comment and `scene.test.ts` change with them.

## Traps
- Tests use the same `map_scene.wasm` as Vite. Take its path from Cargo's artifact, since a VM may override the target directory.
- Memory grows: a host makes its array views again after each call.
- `f64::clamp` with runtime limits pulled 26 KiB of panic formatting into WASM. Fit uses `max` and `min`; level clamps the integer.

## Decisions
- No `wasm-bindgen`: plain exports over flat `f64` arrays keep the module free of imports and glue.
