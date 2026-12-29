# Harness of the performance pass

Never merged. It counts; it does not judge: run a build of `master` and one of the branch the same way and compare. It fits Impulse's `world-marks` and impulse-overlay's `depth-pick` with `master` merged into both, and tweak-ui's `5695bcf`; the older reports were measured with the harness of their own day. Where a later build complains about a field, drop it from `audit_source.rs`.

- `instrument.py <impulse> <tweak-ui> <impulse-overlay>` wires the counters and a generated source into the three checkouts: `audit_source.rs` (games, trainers, maps, a trainer that walks, a counting allocator) and `gpui_audit.rs` (frame requests, draws and how long they took, presents, renders by view, who notified, which view each draw was for, what each view itself costs a draw, textures made for a blur or a pour and the pixels a pour shades), and `proton/overlay-counters.patch` (`ov.*`: what the overlay's thread copies, and how long the DLL holds a Present). Undo it with `git checkout . && git clean -fd crates vendor`.
- `game.rs` is a stand-in for a game, a plain window: `rustc game.rs`.
- `store_bench/` measures the heap of reading a generated Wand store, natively.
- `pour/` draws the frames of a popup's pour (`frames.py`, paced as `entrance/pour.rs`) with two versions of `morph.hlsl` and compares pictures and times, under Wine (`morphcmp.c`). `hlslc.c` compiles a shader there: a cross build takes them from `GPUI_SHADERS_DIR`, and the set in the assets repository is older than `effects.hlsl` and `morph.hlsl`.
- `linux/` runs the whole app under Wine 11, `proton/` the overlay inside a game under Proton, `world/` the marks on the game's own world there, see below.
- `newlines.py <old> <new> <path>...` prints the lines of a tree that the older one had nowhere: a review without the moves.
- `kit-benches.patch`: the kit's benches, on tweak-ui's `5695bcf`, all run in its `vendor/gpui`: `cargo test --release -p gpui --lib audit_ -- --ignored --nocapture` (a replayed page, a dotted background, where a layout's nodes landed), `cargo run --release -p gpui --example audit_regions` (a map's region outlines).

## On Windows

Use a scratch data folder: the app writes its files there, and your real one stays as it is. From mid December to mid January the seasonal look is on; for the ordinary one turn it off in Settings.

```powershell
python tools\perf\instrument.py . ..\tweak-ui ..\impulse-overlay
cargo build --release
$env:LOCALAPPDATA = "$env:TEMP\impulse-audit"; mkdir $env:LOCALAPPDATA -Force
$env:IMPULSE_AUDIT = '1'; $env:IMPULSE_AUDIT_OUT = "$env:TEMP\counters.txt"
target\release\Impulse.exe
```

Add `game.exe` with ADD GAME, pick any generated game for it, LAUNCH. `counters.txt` gets a line a second: allocations, live and peak heap, position and value reads, requests, draws and their microseconds, presents, renders by view, causes and own costs. `python linux\diff.py "<line>" "<later line>"` says what the time between them cost. The counter itself takes 5 wakeups and 144 allocations a second.

| Variable | Default | What |
|---|---|---|
| `IMPULSE_AUDIT_CATALOG` | 6649 | records in the catalog |
| `IMPULSE_AUDIT_MODS` | 70 | mods of a trainer |
| `IMPULSE_AUDIT_KINDS` | 0 | 1: every kind of mod, nested ones too, and a few values the game sets by itself |
| `IMPULSE_AUDIT_PINS`, `_REGIONS`, `_CORNERS` | 5000, 40, 400 | the map; `measure.sh` uses 12 regions of 60 corners |
| `IMPULSE_AUDIT_SPEED` | 5 | how fast the player walks, m/s; 0 stands |
| `IMPULSE_AUDIT_WALK` | 0 | 1: the player is the walker of `world/walk`, pins stand at its posts; 2: the trainer tells the height second, as Unity does |
| `IMPULSE_AUDIT_LOG` | 0 | lines a second the trainer writes |
| `IMPULSE_AUDIT_READS` | 0 | 1: the trainer answers reads as a cheat table does; 2: its first number counts up too. F6 and F7 step it |
| `IMPULSE_AUDIT_HEAP` | off | live blocks of 16 KB and more with their stacks, into `counters.heap` each second; `heap.py <exe> <dump> [<earlier dump>]` names their owners; the build's own `Impulse.pdb` must lie beside the executable |
| `IMPULSE_AUDIT_ENGINES` | 1 | 2: a second engine, for a page of trainers beside the first |
| `IMPULSE_AUDIT_SLOW` | off | a draw longer than so many ms writes to stderr what asked for it and what it spent on |
| `IMPULSE_AUDIT_HZ` | off | a display of that rate in place of `DwmFlush` |
| `IMPULSE_AUDIT_NO_LIMIT` | off | a frame over the rate limit asks on every vblank, as before `limit_frames` |
| `IMPULSE_AUDIT_WINDOWS` | off | under Wine only: behave as on Windows (an unhosted game, the overlay over the game) |

## Under Wine

Needs Wine 11, Xvfb at 1920x1080, a window manager (openbox), xdotool, ImageMagick; `env.sh` has the paths. Run `seed.py` once, put the counted executables into `$SP` as `Impulse-before.exe`, `Impulse-after.exe` or `Impulse-after-<name>.exe`, and run one thing at a time. The app runs in an empty network namespace (`start.sh`): a dead proxy alone does not keep it offline, pictures are fetched without one. `CARGO_PROFILE_DEV_OPT_LEVEL=2` makes a draw cost about what it does in a release and keeps `IMPULSE_KNOBS`; `IMPULSE_KNOBS='{"extends":"hud"}'` is the ordinary look in the season.

| Script | What |
|---|---|
| `measure.sh <scenario>...` | a scenario on each build for 8 s: `live covered covered-map live-minimized log map map-use map-pan pane pane-drive hud hud-hover hud-pan side-hover row-hover mods-scroll tip-hover` and more, see the file. `ONLY="before after-x"` picks builds, `TAG` names the result |
| `motion.sh <scenario>...` | the animations, one after another for 8 s: `engines games settings menu dialog switch filter` |
| `rested.sh <scenario>...` | `rested`: a round of all of them, or of `CLICKS`, then 8 s at rest; `cut-menu cut-dialog cut-turn`: minimized in the middle of one |
| `rest.sh`, `idle.sh`, `cycles.sh`, `heap_cycle.sh` | the live heap in front, under the game and after the overlay; the wakeups without a run; the heap after rounds of the map and of the games |
| `cover_cycle.sh`, `follow.sh`, `reads.sh` | what a window draws as the game comes and goes over it; how often the player is asked for; how often a table's values are |
| `opening.sh`, `toggle.sh` | how long the overlay takes to open; whether each press of its hotkey opens or closes it |
| `table.py <tag>`, `moves.py <tag>...` | what `measure.sh` and `motion.sh` found under a tag as one table, the counter's own cost taken off |
| `pairs.py <old build> <new build> <tag>,<tag> <scenario>...` | the mean of several pairs: one pair is off by up to a tenth |
| `two_menus.sh <build>` | one menu closing while another opens elsewhere, every frame of it as a picture; needs ffmpeg |
| `costs.py <result> <build> <build>` | what each view costs a draw in two builds of one result, the largest changes first |
| `walk.sh`, `rows.sh`, `walk_settings.sh`, `tour.sh`, `walkdiff.py` | the same clicks through 37 states of the app, 75 through every control of the mods' rows, 26 through the settings, and the guided tours step by step, with a picture of each; the pixels that differ between two walks |

## Inside a game, under Proton

`impulse-overlay` needs shared textures and fences, which Wine alone does not have on a software GPU; Proton's Wine with DXVK on Mesa's lavapipe goes far enough: the overlay opens in the game, takes its input and copies its layers. The picture itself is grey there (`overlay-counters.patch`), so it counts what is drawn, not how it looks.

Needs a Proton (`PROTON`, no Steam running), Mesa's lavapipe, and in `$SP` the counted executables, `impulse_overlay.dll` and `standin.exe`: the DLL and the demo of impulse-overlay `v0.1.1` with `overlay-standin.patch` (a window of the size `STANDIN` at 60 frames a second, and the DLL's steps written to `/tmp/dllsteps.txt`), its shaders compiled into `OVERLAY_SHADERS`. `linux/seed.py` first, then `seed.sh`.

| Script | What |
|---|---|
| `batch.sh <build> <scenario>...` | `none walk stand three hud hud-map hud-walk hud-hover`: the cards and the open overlay in the stand-in game for 8 s each. `API=vulkan` and so on picks the game's, `REST=8` leaves out the hint the cards start with |
| `dll.sh <build> <scenario>` | how long the DLL holds a drawn Present. Over 99% of it is lavapipe's `vkQueueSubmit`: read `/tmp/dllsteps.txt` for the overlay's own part |
| `wm.sh <openbox, metacity, xfwm4, i3, mutter, kwin_x11>`, `wl.sh <kwin, mutter>` | a window manager on the X display, `COMP=off` without its compositor; a Wayland session without a screen. `KWIN`: a copy of `kwin_wayland` without its file capability |
| `line.sh <build> <size> <wm>...`, `life.sh` | the overlay opened, clicked in, closed and opened again: whose focus it is after each step, and whether the overlay is open. `wl-kwin` and `wl-mutter` are the Wayland ones |
| `cover.sh <build> <size> <wm>...`, `kde.sh` | what the screen shows with the overlay open: the game with it, or Impulse's own window; every window and its place |
| `quick.sh <build> <wm>` | nine chords sent all at once, about 6 s apart: how many the hook took |
| `two-screens.sh <build>` | the game on the right one of two screens: where the cards' window stands |

## Marks in the game's world, under Proton

Two things to run there, beside `proton/env.sh`'s: impulse-overlay's own demo and its checks, and Impulse beside a game with hills, a walker and posts where the generated map has its pins. Two displays (`:99`, `:98`) with a prefix each let two checks run at a time. `OV` is a checkout of impulse-overlay that is never pushed, `OVERLAY_SHADERS` its shaders compiled (`pour/hlslc.c`), `TARGET` the build folder.

| Script | What |
|---|---|
| `standin.py <checkout>`, `build.sh <checkout> <name> [tests]` | the shaders from `OVERLAY_SHADERS`, as a cross build has no `fxc`; the DLL with the depth, the demo and every crate's tests |
| `lanes.sh <name> checks.txt`, `check.sh <name> <check>`, `units.sh <name>` | the demo's checks two at a time, those that can pass under Proton; one of them; the unit tests. To compare two states with the same demo, put the older DLL beside the newer `demo.exe` |
| `native.patch`, on `stress.patch` | on Windows the DLL draws in Direct3D itself, here only through Vulkan. This makes it behave as on Windows on top of DXVK and vkd3d: its own hooks and renderers of Direct3D 9, 11 and 12. This machine shares no textures between devices, so the pictures go over as pixels. It also counts the DLL's heap, a line every 10 s. Its checks are in `native.txt`; `check sdk` cannot pass here |
| `stress.patch`, `lanes.sh <name> stress.txt` | `demo stress <mode> <seconds>`: worlds, aims, marks and picks over and over on a game that makes its depth and its buffers anew; every picked point and ring is checked. `TURN` ms a world, `WITHOUT` leaves parts out |
| `switches.patch`, `offs.sh <times> <d3d9, d3d9ex, d3d11, d3d12> <name>...` | how far a mark is off while the camera turns, in builds of two states with the same demo; switches for the game: frames on their way, a load for its GPU, the interval, a queue that waits for the CPU, a second window, a new size each second, see the file |
| `leak.sh`, `smaps.py`, `leaks.c` | how the game's memory grows with one part left out at a time; which mappings do; which blocks nobody frees and who asked for them (`cc -shared -fPIC leaks.c -ldl`, `LD_PRELOAD`) |
| `freeze.sh build`, `freeze.sh run` | a thread started in the stand-in game again and again, by `overlay-inject` or by Impulse's `agent`: after how many starts the game stands for good |
| `follow.py`, `takes.py`, `frame.py`, `asked.py` | counters and timers for one part each: the search's reads of still copies, the images made only to ask for a size, the parts of a drawn frame, the count of frames on their way and its one wait |
| `reads/` | what reading a game's memory costs the game's own threads |
| `walk/build.sh`, `walkrun.sh <build> <name> <seconds>` | the game with the hills; Impulse beside it: what it draws, allocates and costs, with a picture. `DO='. $W/there.sh'` and the like play a scenario, see the file |
| `pins.py <checkout>` | what a tick of the pins costs on the UI thread, by part, into the log |
| `sheet.sh` | the middles of several pictures in one |
