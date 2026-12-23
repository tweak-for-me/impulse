# Harness of the performance pass

Never merged. It counts; it does not judge: run a build of `master` and one of the branch the same way and compare. It fits `master` at `906a648` with tweak-ui's `ef4d801`, and `perf/audit` on top of both. Where a build complains about a field, drop it from `audit_source.rs`.

- `instrument.py <impulse> <tweak-ui>` wires the counters and a generated source into a pair of checkouts: `audit_source.rs` (games, trainers, maps, a trainer that walks, a counting allocator) and `gpui_audit.rs` (frame requests, draws, presents, renders by view, who notified, which view each draw was for, what each view itself costs a draw). Undo it with `git checkout . && git clean -fd crates vendor`.
- `game.rs` is a stand-in for a game, a plain window: `rustc game.rs`.
- `store_bench/` measures the heap of reading a generated Wand store, natively.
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
| `IMPULSE_AUDIT_HEAP` | off | live blocks of 16 KB and more with their stacks, into `counters.heap` each second; `heap.py <exe> <dump> [<earlier dump>]` names their owners |
| `IMPULSE_AUDIT_HZ` | off | a display of that rate in place of `DwmFlush` |
| `IMPULSE_AUDIT_NO_LIMIT` | off | a frame over the rate limit asks on every vblank, as before `limit_frames` |
| `IMPULSE_AUDIT_WINDOWS` | off | under Wine only: behave as on Windows (an unhosted game, the overlay over the game) |

## Under Wine

Needs Wine 11, Xvfb at 1920x1080, a window manager (openbox), xdotool, ImageMagick; `env.sh` has the paths. Run `seed.py` once, put the counted executables into `$SP` as `Impulse-before.exe`, `Impulse-after.exe` or `Impulse-after-<name>.exe`, and run one thing at a time. `CARGO_PROFILE_DEV_OPT_LEVEL=2` makes a draw cost about what it does in a release and keeps `IMPULSE_KNOBS`; `IMPULSE_KNOBS='{"extends":"hud"}'` is the ordinary look in the season.

| Script | What |
|---|---|
| `measure.sh <scenario>...` | a scenario on each build for 8 s: `live covered covered-map live-minimized log map map-use map-pan pane pane-drive hud hud-hover hud-pan side-hover row-hover mods-scroll tip-hover` and more, see the file. `ONLY="before after-x"` picks builds, `TAG` names the result |
| `rest.sh`, `idle.sh`, `cycles.sh`, `heap_cycle.sh` | the live heap in front, under the game and after the overlay; the wakeups without a run; the heap after rounds of the map and of the games |
| `cover_cycle.sh`, `follow.sh`, `reads.sh` | what a window draws as the game comes and goes over it; how often the player is asked for; how often a table's values are |
| `opening.sh`, `toggle.sh` | how long the overlay takes to open; whether each press of its hotkey opens or closes it |
| `table.py <tag>` | what `measure.sh` found under that tag as one table, the counter's own cost taken off |
| `walk.sh`, `rows.sh`, `tour.sh`, `walkdiff.py` | the same clicks through 37 states of the app, 75 through every control of the mods' rows, and the guided tours step by step, with a picture of each; the pixels that differ between two walks |
