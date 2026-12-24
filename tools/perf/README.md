# Harness of the performance pass

Never merged. It counts; it does not judge: run a build of `master` and one of the branch the same way and compare. It fits `master` at `dcdc4cc` with tweak-ui's `de9ae10`, and `perf/audit` on top of both. Where a build complains about a field, drop it from `audit_source.rs`.

- `instrument.py <impulse> <tweak-ui>` wires the counters and a generated source into a pair of checkouts: `audit_source.rs` (games, trainers, maps, a trainer that walks, a counting allocator) and `gpui_audit.rs` (frame requests, draws and how long they took, presents, renders by view, who notified, which view each draw was for, what each view itself costs a draw, textures made for a blur or a pour and the pixels a pour shades). Undo it with `git checkout . && git clean -fd crates vendor`.
- `game.rs` is a stand-in for a game, a plain window: `rustc game.rs`.
- `store_bench/` measures the heap of reading a generated Wand store, natively.
- `pour/` draws the frames of a popup's pour (`frames.py`, paced as `entrance/pour.rs`) with two versions of `morph.hlsl` and compares pictures and times, under Wine (`morphcmp.c`). `hlslc.c` compiles a shader there: a cross build takes them from `GPUI_SHADERS_DIR`, and the set in the assets repository is older than `effects.hlsl` and `morph.hlsl`.
- `linux/` runs the whole app under Wine 11, see below.
- The kit's benches are on `perf/audit-tools` of tweak-ui, all run in `vendor/gpui`: `cargo test --release -p gpui --lib audit_ -- --ignored --nocapture` (a replayed page, a dotted background, where a layout's nodes landed), `cargo run --release -p gpui --example audit_regions` (a map's region outlines).

## On Windows

Use a scratch data folder: the app writes its files there, and your real one stays as it is. From mid December to mid January the seasonal look is on; for the ordinary one turn it off in Settings.

```powershell
python tools\perf\instrument.py . ..\tweak-ui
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
| `two_menus.sh <build>` | one menu closing while another opens elsewhere, every frame of it as a picture; needs ffmpeg |
| `costs.py <result> <build> <build>` | what each view costs a draw in two builds of one result, the largest changes first |
| `walk.sh`, `rows.sh`, `walk_settings.sh`, `tour.sh`, `walkdiff.py` | the same clicks through 37 states of the app, 75 through every control of the mods' rows, 26 through the settings, and the guided tours step by step, with a picture of each; the pixels that differ between two walks |
