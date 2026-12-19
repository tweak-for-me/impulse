# Shared GPUI views for the desktop, HUD and remote panel

Status 2026-12-19: A ported and measured. B1/B2 and K1 through K3a exercised in desktop Chrome. Next: text input (K3b), accessibility and touch targets (K3c), then B3 (real phone). No production extraction until the owner accepts the phone results, size and startup.

## Goal

Write the map and mod controls once in Rust. Compose them for desktop, HUD and touch instead of maintaining a second frontend. The panel target is a single WASM application, not one GPUI download per screen. Keep the working Vue panel until the replacement passes; keep the standalone Vue kit for other apps.

## Decided (owner)

- The web map is the desktop map's view compiled to wasm, not a second renderer.
- Web map: browse, search, filters, card, Found, Track/Stop, Teleport, Pin Here. No editing, packs, media, hotkeys.
- Fork = `git subtree` of `zed-industries/gpui` tag `v0.3.0` at tweak-ui `vendor/gpui`, `--squash`. Our changes are tweak-ui commits, one per fork change. Updates: `git subtree pull --prefix vendor/gpui <url> <tag> --squash`.
- Base update first, on its own branches (Impulse from master, tweak-ui from master). Rust goes to the latest stable (1.100.1) with it.
- tweak-ui is the base of all the owner's apps, Linux and macOS included: platform work there is deferred, never dropped. Now: Windows + wgpu (web, Linux); Metal later.
- Proton is checked later, together with its open issue; not an A exit.
- B has no size budget up front: measure, then decide.

## Facts (checked 2026-12-18)

- tweak-ui: `gpui-pre` 0.3.14 (snapshot of zed@f126950, published by Longbridge) + `gpui-kit` 0.11.0; `gpui-pre`, `-windows`, `-apple` patched from vendored crates.io copies. Fork vs clean: +4.5k / -0.9k lines in 47 files.
- Official `gpui` 0.3.0 (2026-12-09). Crates renamed: `gpui_platform_windows`, `gpui_renderer_d3d11`, `gpui_platform_apple`, `gpui_renderer_wgpu`, `gpui_platform_web`. `gpui-pre` is retired. No `links = "gpui"` at this tag.
- `gpui-kit` 1.0.0 (2026-12-14) pins `gpui`, `gpui_platform`, `gpui_platform_apple`, `gpui_platform_web` `=0.3.0`. Its own breaks barely touch us: async `open_window` (gallery 1; Impulse 2: `app/src/main.rs`, `shell/src/overlay/glance/popup.rs`). Needs Rust 1.100+ (tweak-ui pins 1.99.1).
- gpui 0.3.0 API changes on our side: `open_window` returns a `Task` and takes a `'static` builder (a dropped task cancels the open); `ShapedRun::glyphs` is `ShapedGlyphs`; `should_truncate_line` became `truncation_range`; `is_action_available_in` takes `cx`.
- Web platform: single-threaded on stable (`WebPlatform::new_with_backend(false, ..)`), no SharedArrayBuffer, WebGL2 over plain HTTP. WebGPU needs a secure context. The canvas is made and appended to `body` (no mount API); one window, no popup/dialog windows. Fonts: only what we register (`.SystemUIFont` = IBM Plex Sans); CJK through an approximate Canvas fallback. `img(url)` goes through browser fetch and is decoded in wasm on the UI thread.
- Touch on web: one-contact recognizer (tap = click, pan = scroll, long press). No pinch emitted on web, no raw touch events for elements. `on_pinch` exists (native platforms emit it); `PinchEvent` has no rotation.
- `gpui_renderer_wgpu` has none of the fork's primitives (Backdrop, nose, transformed polychrome sprite = tile rotation, `Shadow::outside`); instance layouts must match even for a no-op.
- Size reference: gpui-kit's whole web gallery is 29.8 MB raw / 9.0 MB gzip. Ours is unmeasured.
- Android WebView: WebGPU since M121 (Android 12+, Qualcomm/ARM), secure origins only. A page on the phone's own `http://localhost` (served by the app) is secure and may still open `ws://` to the PC.

## Stage A: the base on gpui 0.3.0

The old fork keeps building until the switch. A3 and A4 are one cut: tweak-ui works on a branch, Impulse's CI takes it through the `tweak-ui` action's `ref` input in the PR, both merge together (CI defaults to tweak-ui `master`).

- **A0 baseline** on master: `scripts\smoke.ps1 gpui-before`, a release `mem:` and one map pan run.
  - Done 2026-12-18 (master e4245981, Rust 1.100.1): shots `target\smoke\gpui-before`; release, `smoke.ps1 -Exe` at 1280x800: library after 7 s private 53 MB / committed 131 / GPU 51+2; map open private 62 / 141 / 51+5; after 6 wheel zooms private 73 / 165 / 63+4, CPU 1.83 s total (main 1.36 s).
- **A1** tweak-ui: subtree add `vendor/gpui` at `v0.3.0`. Nothing uses it yet. The outer workspace does not take its members.
- **A2** fork changes onto `vendor/gpui`, one commit each. Ported from the diff (clean 0.3.14 vs fork), not the README: the README misses some. A Scene schema change lands with its renderer consumers in the same commit (D3D11 and wgpu; a no-op with a matching instance layout is fine). Each commit: `cargo check` for the Windows target and for `wasm32-unknown-unknown` on the web crates, plus `vendor/gpui`'s tests.
  - Dropped, upstream solved them: the BoundsTree replacement, the `max_lines` cache key, the truncated measure cache, prepaint mask handling, the Apple shader redirect.
  - Core: letter-spacing/uppercase through shaping; `focus_outline`; smooth wheel + reflow; focus reveal and nested autoscroll; deferred draw order; tab-stop log; `is_truncated`; cached views (upstream already tracks accessed entities: only the gaps, readers and last-frame replay); tour (spotlight, `cache_views`, `capture_focus`, `hold_outside`); a11y Click focuses; a11y debug opt-out; `aria_disabled`; `no_hover` and readbacks; `attach_tracked`; decoded image moved; image 404 at debug.
  - Scene + D3D11: Backdrop with the opaque prefix; `Shadow::outside` and nosed shadows; Nose; `paint_image_transformed`; `paint_surface` + NV12; `mirror_frames`; `mirror_cursor`; `hold_active`.
  - Windows platform: frame demand (vsync on demand; upstream's deferred re-entrant draw counts on the next vsync invalidating every window, so a deferred draw re-arms demand itself); `keystroke_in` and layout-explicit keys; fullscreen min size and DPI; `PopUp` = `WS_POPUP`; quiet redraw of a destroyed window; Wine (no `icuuc`, DirectWrite fallback, optional Direct Manipulation, composition fallback).
  - In the diff but not in the README: file filters, pick a path without opening, Wine client-area resize, a11y raise bypass, a file drag counted as pointer input (the drop host needs it). Kept where the app uses them.
  - wgpu's part of the Scene changes (for B, also Linux): transformed polychrome sprite, nose SDF, outside shadow; Backdrop drawn without blur.
- **A3** tweak-ui switch: gpui-kit 1.0; `[patch.crates-io]` to `vendor/gpui` (`gpui`, `gpui_platform`, `gpui_platform_windows`, `gpui_renderer_d3d11`, `gpui_sum_tree`, later `gpui_platform_web`, `gpui_renderer_wgpu`); `vendor/gpui-pre*` deleted; Rust 1.100+; gallery `open_window`. `vendor/README.md` shrinks to what/why per change. Gate.
- **A4** Impulse: the same patch; `gpui_platform_windows` for `keystroke_in`; async `open_window` (hidden first frame, last-window shutdown; Glance re-checks its pane after the await and closes a window that came too late). Gate; `smoke.ps1 gpui-after` against A0; the A0 numbers; live: overlay (mirrored frames first and idle, IN-GAME), a video clip, touchpad pinch/inertia, an idle window wakes on input and after a re-entrant paint (present/wake counters), an external file drag started from the keyboard.

- Status 2026-12-18: A1-A4 committed on `chore/gpui-0.3` in both repos, not pushed (tweak-ui through f743b691, Impulse 26ce62e9, e4e459cb). Both gates green. Smoke diffs are data changes. Swarm review fixed: deferred keys as paths (upstream's priorities above 1023), `ImgResourceLoader` back to upstream's type, a stale mirrored frame, Glance's in-flight popup. Left as before the port: D3D11 surface/backdrop pipelines made eagerly, a `List` not passing its row's reveal outward, a `group_hover` across a cached child replayed in a redrawn parent, cache replay inside a rolled-back prepaint. 2026-12-19: mono probe filtered (0fbbea4b); overlay delay fixed (tweak-ui 764f12ce), user confirmed, real app-cloaked window tested (6/6 mirror frames, 38.7 ms pre-reveal). The in-game canvas was unsupported for the logged runs, so still check a supported game. A0 repeat with the release at c4ccf983 + 764f12ce: library 50 / 117 / 40+2 MB, map 56 / 125 / 40+5, after six zooms 70 / 159 / 60+5, CPU 1.53 s (main 1.16 s); confirmed map screenshot target/smoke/gpui-after-mem/map.png. One run, not a frame-time benchmark. Remaining: live checks.

Exit: both gates green, screenshots match, no worse memory or pan, overlay and video work live. Later, with the Proton issue: the release build under Proton through `impulse-proton` (text, a transparent popup, resize).

## Stage B: spike, the map in a phone browser

On A's branches. Throwaway code is fine; the numbers stay.

- **B1** `gpui_platform_web`: two pointers emit `PinchEvent` (centroid, scale step) plus rotation (a field or its own event, picked in the spike). One gesture owner in the recognizer: a second contact cancels the one-finger pan and tap; 1 to 2 to 1 fingers without jumps or clicks; cancel and lost capture end it. The desktop stage takes pinch through the same `on_pinch`.
- **B2** a minimal `map-view` (stage only: tiles, markers, labels, player) on a synthetic 10k-pin snapshot; the wasm entry is its own crate; `remote` only serves its built files at `/map` (own HTML, canvas in `body`, a back link to the panel).
- **B3** follows K2. On a real Android phone in Chrome and the app WebView over LAN HTTP, measure the combined module (raw/gzip, time to first usable control cold and warm, memory over a long session). Include people who never open the map. Check the app's Back, insets, keyboard, pause/resume, reconnect, recovery from WebGL loss and readable text in every shipped locale. Use only synthetic data and an isolated session.

Pass: owner accepts size and startup; controls work by touch, keyboard and assistive technology, including interrupted edits. Check stable list focus and drafts under recycling and live updates, no unintended writes on scroll. No frame over 33 ms in a dense pan or in tile churn; tiles rotate without seams. Time decode, border and upload separately. Tile large source images on the PC before delivery.
Fallback: keep the shipped Vue panel. If only the map passes, it can stay a separate GPUI page. If WebGL2 is unavailable, the user must still see an explanation, not a blank screen.

### B results, 2026-12-19

- B1: tweak-ui 6c067fca. Web-only `PinchEvent::rotation`, live centroid and scale. The initial centroid anchors hit testing, including releases outside the canvas. The recognizer, not the browser adapter, decides whether a release was a tap. The stage claims single-finger drag for diagonal panning (normal touch scroll locks to an axis). Timed post-pinch input exposed an unwanted fling; the regression test now moves 30 px in 10 ms. 576 GPUI tests passed, 2 ignored. Stable wasm32 requires `--no-default-features` on `gpui_platform_web`.
- B2: `web/map/README.md`. Standalone workspace, original 4096-square fixture, 341 JPEG tiles, 10,000 points indexed once. The phone viewport initially visited 112 cells and drew 69 markers or groups. Only `camera.rs` and `label.rs` are borrowed from the desktop. The temporary `PaintLook` and JPEG edge padding are not the shared desktop API: consolidate at C, not by refactoring the board during the probe. No real map feed, actions or search yet. The normal panel build has neither the button nor the module. `scripts/map-spike.ps1 -Embed` builds both before replacing dist. Chrome against the real loopback `remote` server passed panel / Map / panel via the link and via `impulseBack`, including HTML, wasm and JPEG types and no-store. No device data or pairing.
- `map_bg.wasm`: 13,969,729 bytes, 4,402,967 gzip. Only the raw module is served. Do not infer Wi-Fi startup from local HTTP. Large uncached transfers must fit the server's 10 s write deadline.
- PC Chrome, WebGL2, insecure HTTP over loopback, RTX 4060, 390x844 at DPR 2. Initial ready 1406 ms, reload 157 ms. The 4x CPU test starts in a warm browser process; reload 419 ms. Chrome's device-pixel content box followed the process scale, not emulated DPR. The probe asserts a 780x1688 backing store and native CDP motion. Synthetic pointer offsets were half the native offsets at this scale, so set them explicitly in the synthetic trace.
- Two 90-frame warm pan/pinch traces each at 1x and 4x CPU: 90/90 samples each, median 5.5-5.6 ms, worst 6.1 / 8.5 ms. Zoom-level churn 90/90, 60 / 32 new decodes, p90 6.2 / 11.9 ms, worst 8.0 / 16.1 ms. No interval above 33 ms. These are intervals between browser samples with a fresh GPUI draw, not GPU presentation times. No retries or remaining requests at the end. CDP pan and turn, third contact, survivor pan, cancellation, release outside, context restore and interrupted fetch passed. Cyrillic and CJK labels visible. No obvious tile gaps in the rotated shot (`target/map-turned-1.png`), not proof for every fallback.
- Linear memory capacity (not process or GPU memory): 12.6 MiB initially, 14.2 MiB warm, 27.9 MiB in churn. Single 4096 JPEG: 252.9 MiB, 140.7 ms decode, 58.0 ms border and BGRA conversion, 23.3 ms paint including atlas submission. Do not use this synchronous path on the phone: split large images into tiles before sending them.
- B3 open. The isolated API 36 emulator rendered and panned with software WebGL but Chrome displayed an ANR. Neither a phone nor the app WebView was tested. Still need both on real hardware, LAN cold and warm load, sustained memory, touch, insets, lifecycle, reconnect, context recovery, locale coverage and a separate IME probe (no search field in this fixture). Owner acceptance pending.

## Stage K: Rust kit and combined probe

- **K1: kit foundation.** `tweak-ui` as a library on stable `wasm32-unknown-unknown`, without video. Keep the existing native features, the same GPUI patches, components and assets. Disable `gpui-kit/web-threads` for the single-threaded build (no nightly, workers or cross-origin isolation). Every direct dependency must agree: Cargo unifies features. Use the same portable monotonic time as GPUI, including spots and both toast hosts. Browser stages draw the theme without opening files or starting decoder threads. Keep widget APIs and native media behavior. Add a target-specific library check to the kit gate. Verify a real app links, loads over HTTP and responds to input in Chrome. No size tuning here.
- **K1 assets.** On wasm, upstream `Assets` fetches icons over HTTP instead of embedding them. Offer a small opt-in `WidgetAssets` using the upstream `icon_assets!` macro for the widget glyphs. Keep the app's fonts and art in the host. Verify native parity for paths and browser rendering without fetches.
- **K2: combined synthetic fixture.** One WASM entry, GPUI window, canvas and session, switching between the existing 10k-marker map and a synthetic 2,000-row sheet. Drop inactive uploads, timers and subscriptions. No data from an installed app or game. Use actual kit controls (toggle, press, number, slider, selection, readout), search, nested groups and measured rows. Only visible rows and bounded neighbors mount. Rebuild the outline on structural changes or query, never on scroll or readout changes. Count mounts and full passes. Compare the small and large sheets at a fixed viewport. Simulate delayed updates, disconnect and sheet replacement.
- **Kit input before B3.** Check horizontal slider drag vs vertical scroll, cancel and capture loss, focus/reveal, numeric keyboard, IME composition, screen reader semantics and touch targets. A drag must never turn a scroll into a value change. Fix at the reusable widget or platform boundary, not in a sample. Review the input design separately before changing behavior.

### K1 results, 2026-12-19

- Commits: tweak-ui `b476cad0`, `e894e12c`; desktop lock `42cc5349`. Both gates passed. Two rounds of kit review, issues reproduced and fixed. No changes to the production panel, map or mod list.
- Stable Rust 1.100.1, single-threaded target. Kit gate now includes wasm32 clippy. A separate release host with the same vendored crates ran on Chrome over insecure HTTP, WebGL2, 390x844 at 2x. No thread dependency or cross-origin isolation. 17,838,615 bytes raw, 5,387,133 gzip for this fixture (button, spot, two toast hosts, stage, one font, widget icons and clipboard check). Not the combined panel or an additive cost over B2.
- Touch, mouse, touch each activated once. Both toasts expired. The cached stage changed from noisy to image/video base and back. Only HTML, JS and WASM were requested. The regular timer re-arms after an early wake. A zero-width stage releases its texture and can expand again. At 1280x1 the noise ground used to allocate a 48,002x40 texture; each axis now fits the 2048-pixel WebGL2 minimum including borders. All three regression tests failed before the fixes.
- A clipboard write on insecure HTTP previously threw `writeText` on undefined and stopped GPUI input. Chrome now continues with the API absent. On localhost a simulated write rejection was handled too, without touching the machine clipboard. Test actual input and Cut semantics separately in K2. No phone result yet.

### K2 design

- Extend only the opt-in `web/map` workspace. Keep the default map and its measurements. A kit button in one GPUI window swaps the active entity. `?mods` opens directly on the sheet, `?small` uses 100 instead of 2,000 items. Do not open the map, fetch tiles or build its index for a mods-only visit. No protocol, production panel or desktop changes.
- The session keeps synthetic values and drafts by stable item ID. The mounted sheet owns its search, folds, scroll, measured outline, visible editors, subscriptions and simulation tasks. Drop these on exit. Replacement discards drafts and invalidates the old identity even for the same item IDs. Disconnect cancels pending writes without replay. Simulation only: delayed replies, readout ticks, and explicit Apply for numbers. No implicit submit on blur or recycling.
- Use kit `MeasuredRows` including tab neighbors and focus pinning. Build keys, tab indices and filtered two-level outline on structural changes, not on individual updates. Compare mount counts and full passes under the same scroll. Exercise all six row types, folds, search, recycling, interrupted requests and switching without a reload. Measure on Chrome at 1x and 4x CPU, not as a substitute for B3.
- Map exit must release ready images from the window atlas, cancel fetches and retry waits, and ignore late completions. Check switching during load as well as after a completed draw. The separate kit input review remains before B3.

### K2 results, 2026-12-19

- The opt-in `/map` page now includes both views, also with `scripts/map-spike.ps1 -Embed`. Normal panel builds still include neither. `/map?mods` builds no map and requests no tiles. One GPUI source identity, no threads, no live data. Both `chore/gpui-0.3` branches published. Keep the coordinated CI ref for the PR.
- Release `map_bg.wasm`: 24,918,275 bytes raw, 7,457,088 gzip for comparison. The server still sends raw bytes. This includes actual inputs and the kit, not production views or all locale assets. The 2,000-item sheet reached its first measured rows in 211-219 ms on loopback in a warm Chrome process (707-709 ms at 4x CPU throttling). Linear memory capacity: 8.81 MiB for the sheet alone, 17.81 MiB after switching and tile recovery, up to 29 MiB during tile churn. Not a LAN, cold launch or process memory measurement.
- Desktop Chrome over HTTP, WebGL2, 390x844 at DPR 2, two interleaved runs per size and CPU rate: 90/90 intervals per scroll had movement and fresh row builds. For 2,000 items the median was 5.5-5.6 ms at 1x and 6.0-6.2 ms at 4x (p90 8.3-8.6 ms, worst 16.5 ms at 4x). Map churn worst 18.5 ms at 4x. No intervals over 33 ms in these traces. These are browser intervals, not GPU presentation times.
- A sheet with 2,000 items has 2,120 lines including section and group headers. Over 2,880 px of scroll, the 100- and 2,000-item fixtures each peaked at 17 mounted rows, including tab stops, and created seven editors. No full passes or writes on scroll. One run with an editor focused peaked at 20; typing after scrolling still edited the original item.
- Tested two-level folds, filtering to the last item, a Japanese IME composition via CDP, simulated acknowledgments after 600 ms, new drafts while waiting, disconnect without replay, replacement under the same IDs and repeated screen changes. No canvas replacement. Four blocked fetches received abort. A headless GPUI test checks actual atlas entries with the stage and images retained; it fails without explicit eviction. This does not measure GPU memory.
- The map used to consume the switch button's touch before it could become a tap. Gate the start of a window-level gesture by hit testing, not just its coordinates. After the fix the return trip works by touch. Map stats now belong to each stage; readiness is monitored per entry.

### Kit input findings before B3

- Desktop Chrome, insecure HTTP: the slider responds to a mouse but a 150 px horizontal touch swipe sent nothing. A vertical swipe starting on it scrolled the list with zero writes. Review direction arbitration and cancellation in the shared widget and recognizer before changing them. Include stepped sliders, tap, fling interruption and capture loss.
- The browser mirror reports `inputMode=text` for a number field. The accessibility tree exposes the canvas and mirror, not the controls. Verify touch target sizes, keyboard focus reveal and screen reader actions on real hardware. Synthetic IME is not an Android keyboard test.
- A synthetic Ctrl+X on selected `32` cleared the field with no clipboard API. `gpui-base` removes the selection immediately after a fire-and-forget write. Fix or disable destructive Cut when copying cannot succeed, at the reusable input boundary. No clipboard content was read or written in this test.

### K3: kit input, before B3

- **K3a: slider touch.** GPUI owns direction, slop, cancellation, taps and flings. Register a track by its hitbox, axis and stable per-mount identity. Only a drag along the track may take the gesture. A cross-axis swipe remains a normal pan from the original contact, including on stepped tracks. Route events to the current frame's owner, not a callback retained from the initial frame. No gesture transfers to a new control at the same location. Preserve immediate map drags.
- The kit keeps its controlled value, look geometry, range knobs, keyboard and mouse behavior. Draw a local preview on touch moves. Apply once at the release position, never on interruption, a second contact, disable, replacement or unmount. A tap still picks a value. The stock `gpui-base` 1.0 track claims touch and writes on down, then treats cancellation as release; it cannot provide this behavior. No app-specific gesture code.
- Check both axes, steps, range knobs, scrolling, interrupted flings, terminal coordinates, gesture loss and same-ID replacement. Use native headless tests plus the combined release probe in Chrome. A synthetic adjustment is not a live write.
- **K3b: text input.** Review keyboard hints, IME ownership and clipboard safety at the editor and platform boundaries. Never remove text on an unavailable or denied copy. Preserve composition, selection and focus across mirror updates. Include replacing a selected digit with itself before typing another: one Chrome run produced `4` instead of `14` over a selected `1` after switching views. Check the mirror's unchanged-text path as well as selection timing.
- **K3c: accessibility and touch targets.** Review a browser adapter for the GPUI accessibility tree, including role, value, focus, action dispatch and lifecycle under recycling. Verify touch sizes and assistive technology on device. Do not ship an inaccessible replacement for the panel.

### K3a results, 2026-12-19

- `Window::on_axis_drag` reserves one axis for the enabled mount. The initial contact records the knob, without focusing or previewing. Motion and release use the same slop test. Losing to the scroll, a second finger or capture loss cancels the reservation. A touch that catches a fling is never offered to the track.
- On a stepped track, touch scroll and momentum must not take the wheel path. The kit keeps the preview separate from committed steps. A redraw can update the other knob, but cannot redirect a drag to it. A change of bounds, step count, orientation or number of knobs invalidates the contact. A tap that began while disabled cannot write after reconnect.
- The original release stayed at 50 on a horizontal drag. Native regression tests also caught the reconnect tap and a value update that switched the grabbed knob. The Chrome test compares the rendered rail during preview and after each interruption, including a late release after capture loss. Replacing the sheet mid-drag reuses item IDs but must not accept the release.

- tweak-ui `35bf9238` and `bd48abfb`. Both gates passed, GPUI 579 passed (2 ignored), kit 39 slider tests, probe 19 native tests. Chrome passed both suites on the final build. At 4x CPU, two 2,000-item traces peaked at 17 rows with zero extra outline passes or writes. Worst interval 18.5 ms without builds running; a preliminary run during compilation reached 36.6 ms. Release WASM: 24,925,355 bytes raw, 7,461,290 gzip. Still no phone result.

## Stage C: production views (detail and review after B3)

- Move portable wire types out of `client::api` once. No GPUI, I/O, accounts, local paths or provider IDs in the protocol crate. Keep the existing JSON layout and TS generation during coexistence. Version any additions. `client` retains validation and the server-side link. One connection per panel; one owner for reconnect, hello/version, stale sheet and session checks. The PC alone owns commands, persistence and live state. Never replay offline writes.
- Shared views consume render data and emit targeted actions, not WebSocket frames or references to desktop services. No desktop round trip through JSON. Wire and rendering needs are different: a remote snapshot intentionally lacks some native capabilities. The PC and phone keep their own focus, folds, scroll and filters.
- The old map branch (`poc/web-interactive-map`, 88d1cf92) is a reference for the data feed and commands only. Its Vue map and `map-scene` are not on this branch.
- Keep `Control::of`'s conversion from `Cheat` and `Span` in a native adapter. Test both serialization directions on Rust/TS fixtures and build the schema on wasm32. Before cutover, run synthetic data through the actual LAN feed with a slow consumer. Measure bytes, frequency, full passes and invalidated rows. Respect the 1 MiB outgoing write buffer. Keep bounded map snapshots separate from frequent pose/progress updates. Serve live data only to paired devices, with opaque handles and no caching. Test revocation. The public test tiles must never be replaced with private data.
- First a Board-free render projection and target-qualified intents (today `Stage` holds `Entity<Board>` and `input.rs` mutates it); only then does the stage move. Replace the probe's `#[path]` imports from `shell` with the shared crate. Check rotated tiles and labels on both renderers.
- `map-view`: GPUI + tweak-ui. Stage, search/filters, read-only card with actions, per-view camera/filters/selection. Text, assets and intents supplied by each host. `shell` adapts the live `Board` and adds editing, Compare, media and hotkeys. `Board` stays the owner. Group counts come from the PC; one teleport confirmation for both hosts.
- `mods-view`: extract the shared row, controls, editor drafts, grouping, filtering and measured list from `CheatList` in slices. Keep `Library`, `Trainers`, `Runs`, `Hotkeys`, `GamePicker`, key editing and read leases in `shell`. Preserve List/Table and the HUD, add a touch layout. Respect remote pin and visibility rules. Key drafts by sheet and item, focus by occurrence. Late reports never overwrite an active edit or turn a blur into a write. Distinguish requested, reported and acknowledged values. Reset and collections stay authoritative on the PC.
- Update `GRAPH`, crate docs, rule globs, UI text checks and locale coverage with each boundary change. Compare native screenshots, keyboard navigation, overlays, memory and work per frame with the baseline before switching each host.

## Stage D: panel cutover

- Compose one web root for the library, run controls, mods and map. Share library presentation only where it removes duplication. No second session or full navigation when switching views. Use a thin browser entry for startup, device pairing, display insets, haptics, Back and lifecycle. Preserve the HTTP-only cookie and same-origin WebSocket. Keep the Android shell and LAN HTTP/WebGL2 path.
- Resolve theme tokens from the same theme source, not a reverse translation of CSS. Only send the display data the panel needs. Share translations for shared controls. Test startup with missing WebGL, connection loss, version mismatch and re-pairing, plus parity with the current phone and wide layouts.
- Retire the Vue panel and its build, generated TS and checks only after their replacements pass. Keep the independent Vue kit. No two production frontends to maintain.

## Stage E: optimize the shipped shape

Measure before tuning. Compare the final module with the Vue baseline (510 KB JS + CSS) and B2. Consider precompression, cache policy for fingerprinted public code, deduplicating text dependencies, unused codecs and release settings. Do not cache private state. Recheck startup, frame time, memory and executable size. WebGPU on a secure Android origin is a separate decision.

## Review

2026-12-18 architecture swarm on this plan: 6 findings and 6 leads, each checked against the code and folded in above (A3+A4 as one cut, Scene changes with their renderers, diff over README, re-entrant paint re-arms demand, Glance pending open, Proton in the exit, B's tile churn and gesture owner, the wasm entry apart from `remote`, the Board-free projection before the stage moves, one wire schema owner).

2026-12-19 architecture reviews: checked the kit build and clock choices, shared ground and `Picked` contract, consumer feature unification, protocol direction, feed limits, probe source includes and private asset boundary. Recorded in K1 and C. These reviews do not replace per-slice design review at K2/C.

K2 review: the two screens intentionally share the opt-in embedded build. Fixed map input hit testing, moved frame and tile counters into the stage, and tested atlas release, superseded replies and tile failure recovery after switching and zooming. Dragging off the switch did not move the map: the recognizer sends drag moves only after a claimed start. Kept a CDP regression check.

## Debts

- Metal: the fork's Scene fields (Backdrop, nose, transformed sprite, outside shadow) in `gpui_platform_apple`; a Mac build fails until then. Listed in `vendor/README.md`.
