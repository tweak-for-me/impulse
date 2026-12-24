# Performance and memory pass, 2026-12-22 to 24

`perf/audit` holds what is new since the merge: 1 commit on Impulse's `master` (`dcdc4cc`) and 2 on tweak-ui's (`de9ae10`). The first section is this third pass, over the merged changes and the new animations; under it stands the report of the first two. To run it again: `tools/perf/README.md`.

**Measured** - counted or timed here, the same way on both builds. **Inferred** - follows from the code and a measurement. **Guess** - neither.

## The merged changes and the animations, 24 December

### Result

The merged changes are sound: I read them all, and the gains of the first two passes are still there. The new animations draw only while something moves, stop when the window is hidden and leak nothing. Two things cost more than they had to and are fixed: the way a popup pours out of its button, and the settings, whose page was built again in every frame of the way in and out. Nothing else needed a change.

All of it is measured under Wine 11 with a software GPU, on the generated data of the older report. GPU time and GPU memory on Windows are not: see the checks below.

### Shipped

| Commit | Scenario | Before | After | Cost or risk |
|---|---|---|---|---|
| tweak-ui `2d48e29` a popup's pour shades each pixel for the side it is on | texture reads a pixel, modelled from the shader: a menu; the settings' dialog | 22.9; 29.0 | 7.2; 10.7 | In 92 frames of pours 2 pixels differ, by one step of 255 |
| | the software GPU's time for such a frame | 30 ms | 12 ms | Not a claim about a real GPU |
| tweak-ui `e023215` a popup's pour keeps no more of the frame than its reach | the page's menu opened and closed for 8 s: textures made | 109 MB | 28 MB | With both commits 157 pixels of those 92 frames differ, 155 of them by one step, 3 at most. A frame costs the software GPU no more than with the first commit alone |
| | the two textures of that menu, computed | 8 MB at 1280x800, 66 MB in a 4K overlay | 2 MB, 8 at 200% | A large dialog reaches over most of the window: nothing saved there. Two popups on their way at once share the two textures, which then reach over both |
| Impulse `f728d74` the settings' body is drawn again only when it changed | the settings opened and closed | 6.1 ms and 3,281 allocations a draw | 4.4 ms, 2,179 | Turning its pages costs the same. A page must hear of what it shows, as the trap in `.claude/rules/shell.md` says |

### `master` against the branch

Each animation again and again for 8 s, then the states of the older report; 60 Hz, one run at a time, two to four rounds in turned order, their median. The software GPU sets how many draws a second there are, so more of them means a cheaper picture and says nothing about FPS.

| State | Draws/s | Main thread, ms a draw | 95% of the draws within, ms | Allocations a draw |
|---|---|---|---|---|
| the settings opened and closed | 12.1 -> 17.6 | 6.1 -> 4.4 | 16.2 -> 16.5 | 3,281 -> 2,179 |
| the page's menu opened and closed | 28.8 -> 35.2 | 3.6 -> 3.3 | 8.5 -> 7.8 | 2,037 -> 1,969 |
| the settings' pages turned | 32.6 -> 33.2 | 3.1 -> 3.0 | 7.6 -> 6.8 | 1,709 -> 1,662 |
| trainers and tables, one page after the other | 37.5 -> 37.9 | 3.4 -> 3.1 | 6.0 -> 5.1 | 2,390 -> 2,379 |
| two games in turn | 23.4 -> 24.6 | 3.6 -> 3.7 | 9.1 | 2,673 -> 2,665 |
| a two-way switch pressed | 34.0 | 3.0 | 4.9 -> 4.4 | 2,552 |
| the filter of the mods pressed | 34.0 | 2.9 -> 2.7 | 5.2 -> 5.0 | 2,090 -> 2,089 |
| a live run beside the game | 1.0 | 3.9 -> 4.1 | 5.0 -> 5.2 | 1,545 |
| pointer over the mods | 14.5 -> 14.6 | 4.9 -> 4.5 | 6.4 -> 6.0 | 2,088 -> 2,092 |
| mods scrolled | 52.9 | 5.5 -> 5.8 | 6.5 -> 7.8 | 5,237 -> 5,240 |
| overlay open | 13.8 -> 14.0 | 5.9 -> 5.5 | 9.2 -> 8.5 | 1,156 -> 1,149 |

The machine itself slowed down between the rounds (two games in turn: 3.2 ms in the first, 5.1 and 5.4 in the fourth), so only what held in every round counts: the first two rows. The states below the settings' pages run the same code in both builds.

Against the last pass's build, before the animations, `master` allocates 1 to 3% more a draw in the same states (a live run 1,506 -> 1,545, the pointer over the mods 2,051 -> 2,093, scrolling 5,161 -> 5,244), part of it the new moving marks; the CPU time moved within the noise.

Live heap 8 s after the last animation, MB, before the animations -> with them and these fixes: untouched 14.0 -> 14.2, menus 14.0 -> 14.1, games turned 14.1 -> 15.6, the settings opened 17.4 -> 18.4, their pages turned 17.0 -> 17.2. One round or four, the same.

### Checked and left alone

- **A turn of pages** (settings, trainers and tables, games) paints the old page from a kept picture. Its frames cost no more than a frame of scrolling, and the picture goes when the turn ends.
- **Minimized in the middle of a menu, a dialog or a turn**: from then on no draw and no present. What the animation held stays until the next draw.
- **The 0.1-1.5 MB of heap that stay**: the buffers of a frame keep the size of the largest recent one. Giving them back sooner would allocate them again at the start of every turn.
- **The slowest frames, 10-40 ms here, are the first of a turn or an opening.** The press moves the focus, and a moved focus redraws the whole window, the page behind the dialog too; opening and closing the settings does it three times. That is GPUI's own rule, and how it invalidates stays as it is.
- **The season's snow and lights.** Impulse alone in front with them: 36 frames a second here, up to 75 by the code, each a present of the kept scene: no view drawn, the main thread at 1.4% of a core. With the ordinary look nothing at all. By the code they stand still during a run, with the map open, in the overlay and in an inactive window, so no game pays for them. What a frame costs a real GPU is not known.
- **A switch at rest that fills its cell itself**: 253 -> 207 allocations a draw for all the switches in view, no difference in the frame, and it broke a rule of the kit. Reverted.
- **The lines of text a replayed view carries over**: 7-29 us a draw. Nothing to win.
- **Title editions and the mark on mods Save does not keep**: editions are looked up by id when the library changes, not by a pass over the catalog, and the mark is a flag read for the rows in view.

### Pictures

The same clicks on `master` and the branch: 37 states of the app, both guided tours in 28 steps, and 26 states of the settings with the body kept and not kept. They are the same to the pixel but for the walking player on the map, the times in the log and two names in the open language list that sit one pixel lower. These are in the ordinary look. In the seasonal one, filmed frame by frame on both: the settings opened, turned and closed, the page's menu, and one menu closing while another opens elsewhere. No difference seen.

### To check on Windows

1. **A pour on a real GPU.** PresentMon's GPU time while the page's menu opens and closes ten times, in the window and in the overlay, `master` against the branch: it should fall (inferred). In a 4K overlay up to 64 MB less GPU memory while a menu is on its way (computed).
2. **The look of a pour**: menus, selects, tips' popups and dialogs at 100% and 150%, and one menu opened while another still closes. No difference should show.
3. **The season on a laptop**: Task Manager's GPU column with Impulse in front, no run, the New Year look on and off.
4. **The settings, by hand**: whatever changes while a page is open and was not pressed there - an update found, a component downloaded, the sign-in, Drive's sync, a phone that connects - must show at once. This is the change that could leave something stale; I checked each page's sources in the code and 26 states in pictures.

### Gates

On the final commits.

- **tweak-ui**: fmt of the kit, clippy for Windows and wasm32, clippy of the fork for Windows: clean. 391 kit tests, 619 of the fork's `gpui` tests and 27 of its Windows tests under Wine pass; the 12 `direct_write` tests are left out, as before. `web/` `pnpm verify`: clean. Clippy for Linux fails with the same 4 errors in `ui/src/stage/video/mod.rs` as on `master`. `morph.rs` is not formatted by the fork's own rules, on `master` neither, and no gate looks.
- **Impulse**: fmt, clippy for Windows, clippy with `--no-default-features`: clean. Under Wine 1,101 tests pass and 39 fail, name by name those of the older report; `the_installer_is_streamed_into_place` is left out, it hangs on `master` too. `checks` on Linux: 20 pass. `web/panel` `pnpm verify`: clean.
- **The changed shader** compiles with Microsoft's own compiler (`d3dcompiler_47`), as a release and as a debug build, with the warnings of `master` and no new one, and draws the same picture.
- **Release build** of the final commits, cross-built here in 6.5 minutes: it starts under Wine with an empty profile, its first run stands on the screen after a second, minimized it takes no CPU time, and the window comes back whole.

### Note on the harness

- Until this pass the app under test was not wholly offline: pictures are fetched without a proxy (`fetch::guarded`), so the dead one did not stop their requests to Steam's public art. They failed, nothing was downloaded, and no WeMod or Wand host is in any log. The app now runs in an empty network namespace (`start.sh`).
- `effects.hlsl` and `morph.hlsl` can be compiled here now (`tools/perf/pour/hlslc.c`), so the snow and the lights, which the older report had to leave out, can be seen and counted.

## The report of 22 and 23 December

`perf/audit` held 17 commits on Impulse's `master` (`906a648`) and 18 on tweak-ui's (`ef4d801`), both the refactored ones. They came to `master` squashed; the hashes below are in the history of `perf/audit-tools`. The first pass ran on the `master` of the 22nd's morning; the second took in what that report had left as "Found but not shipped" and checked the refactoring.

### 1. Result

On the same generated data the main thread now spends 16 ms a second on the open map instead of 134, 64 instead of 204 on the open overlay and 9 instead of 19 on the minimap; a window that is minimized or wholly under the game draws nothing. At rest under the game the live heap is 11.1 MB instead of 14.0, and 15.5 MB instead of 28.1 once the overlay has been open. What the first report left as "found but not shipped" is shipped or decided (section 4), and two defects of `master` went with it: under Wine no window came up at the first start after an update, and the open overlay's minimap stood still. The refactoring of both repositories is checked: I found no regression, and the largest difference I measured is 3% more allocations in one state.

All of it is measured under Wine 11 with a software GPU and generated data. Nothing here is a claim about private working set, FPS or GPU time on Windows: section 3 has the checks.

### 2. Shipped

#### Whole states

The refactored `master` against the whole branch: an optimized build with the same counters, 8 s a state, one run a build, 60 Hz, the ordinary look (`hud`, the seasonal one off). 15 games, 70 mods, 6,649 records in the catalog, a map of 5,000 pins and 12 regions of 60 corners, the player walks 5 m/s. A wakeup is a voluntary context switch of any of our threads, the software GPU's among them, so on a real one there are fewer on both sides. "Main thread" is draws times the CPU time of one. The CPU of the whole process includes the software GPU's threads, on a real one those are gone. The counter's own 5 wakeups and 144 allocations a second are taken off; 0 allocations stands for under 50.

| State | CPU, % of a core | Wakeups/s | Draws/s | Main thread, ms/s | Allocations/s | MB/s | Live heap, MB |
|---|---|---|---|---|---|---|---|
| live run beside the game | 4 | 173 -> 111 | 1 | 3.9 -> 3.1 | 2,358 -> 1,506 | 0.53 -> 0.35 | 14.0 -> 13.9 |
| the same, under the game | 5 -> 0 | 198 -> 34 | 1 -> 0 | 4 -> 0 | 2,358 -> 0 | 0.53 -> 0 | 14.0 -> 11.1 |
| under the game, map left open | 178 -> 0 | 4,295 -> 34 | 28 -> 0 | 129.1 -> 0 | 35,866 -> 0 | 40.1 -> 0 | 22.2 -> 14.7 |
| minimized | 0 | 84 -> 2.2 | 0 | 0 | 0 | 0 | 14.0 -> 11.1 |
| trainer writes 5 lines/s | 25 -> 5 | 773 -> 256 | 6 -> 1 | 12.2 -> 3.3 | 6,512 -> 1,596 | 1.7 -> 0.35 | 13.9 |
| map open behind the game | 185 -> 20 | 4,212 -> 524 | 28 -> 3 | 133.8 -> 16.3 | 35,807 -> 5,092 | 40.1 -> 4.3 | 22.2 -> 22.3 |
| map used: pan, zoom, hover | 236 -> 92 | 9,971 -> 4,482 | 37.1 -> 12.9 | 211.5 -> 85.1 | 63,386 -> 28,493 | 48.9 -> 17.4 | 25.5 -> 21.1 |
| minimap over the game | 24 -> 12 | 2,846 -> 1,357 | 31.5 -> 13.4 | 19.2 -> 9.1 | 3,882 -> 2,037 | 0.76 -> 0.40 | 16.1 -> 16.0 |
| minimap, player at 40 m/s | 26 -> 20 | 2,883 -> 2,571 | 31.9 -> 26.1 | 19.5 -> 15.7 | 4,601 -> 2,494 | 0.98 -> 0.44 | 16.0 |
| overlay open | 301 -> 133 | 6,227 -> 2,888 | 33.6 -> 14 | 203.6 -> 64 | 56,559 -> 15,957 | 50.1 -> 13.8 | 28.8 -> 28.6 |
| overlay, pointer over the mods | 310 -> 250 | 6,370 -> 5,355 | 34.8 -> 27.6 | 282.6 -> 143.5 | 177,601 -> 53,266 | 79.7 -> 30.4 | 30.0 -> 28.7 |
| pointer over the library | 150 -> 74 | 3,046 -> 1,837 | 28.1 -> 15 | 125.9 -> 52.1 | 90,095 -> 32,711 | 26.0 -> 7.5 | 14.0 -> 13.9 |
| pointer over the mods | 52 | 2,049 -> 1,903 | 16.2 -> 14.8 | 88.1 -> 57.3 | 75,307 -> 30,268 | 16.3 -> 6.8 | 15.7 -> 15.9 |
| mods scrolled | 182 -> 172 | 5,729 -> 5,799 | 52.6 -> 52.9 | 267.7 -> 259.2 | 273,685 -> 273,203 | 59.6 -> 60.8 | 16.2 |

- With the overlay open the count is 14 draws a second and not the 3 of the first report, because its minimap now follows the player (`830db66`): on `master` it stands still.
- One of 24 runs with the map open under the game drew on, exactly like the map beside the game. I could not make it happen again, on a busy machine either. Most likely the harness failed to move the window under the game (inferred); the row is a repeated run.
- Live heap at rest, MB, twice each: in front 15.5 -> 15.5, under the game 17.2 -> 13.7, the same after the overlay was opened and closed 28.1 -> 15.5, in front again 28.2 -> 18.2. The minimap is on in these, so they start higher than the table's.

#### Impulse

Each row is from when its commit was made and can differ a little from the table above, which is the final build. "Debug" marks a row measured in the first pass: the `master` of the 22nd's morning, a debug build, the counts carry over and the CPU time does not.

| Commit | Scenario | Before | After | Cost or risk |
|---|---|---|---|---|
| `0117b61` draw nothing under the game (fork: `742b12e`) | live run, the game over all of the window | 1 draw/s, 2,360 allocations/s, 195 wakeups/s | 0, 0, 34, of them 8 ours and the rest Wine's mouse tracking | Alt+Tab and the taskbar's preview show the last frame. Only a game in front that covers the window whole counts |
| | the same with the map left open | 28.0 draws/s, 40 MB/s, 4,397 wakeups/s | 0, 0, 33 | |
| `866d2b4` a cheat table is read only while its values are seen | under the game | 1 read/s of the table's whole address list | 0 | A relative hotkey reads its value on the press and does nothing if it cannot be read. With a phone connected it is still read |
| `830db66` the open overlay's minimap follows the player | overlay open | stands still | follows | 4 position reads/s while the overlay is open, 0 once Impulse is in front |
| `c6a8d56` the player's walk is drawn half a device pixel at a time | the map open behind the game | 27.9 draws/s | 3.0 | Tiles, pins and the marker sit on whole pixels, so less does not show |
| | minimap over the game | 31.5 draws/s | 13.2 | The clock's among them |
| | minimap, player at 40 m/s | 31.9 draws/s | 25.2 | Little to win when it really moves |
| `cc04b5c` a record in the closed log redraws nothing | the trainer writes 5 lines/s | 6.0 draws/s, 6,512 allocations/s | 1.0, 2,390 | The status bar's counts have their own event |
| `34bea38` a mod's row is drawn again alone (fork: `8a0abc0`, kit: `4169133`) | pointer over the mods' rows | 5.5 ms and 4,519 allocations a draw, 15.8 MB/s | 3.9 ms, 2,045, 6.8 MB/s | See "The mods list" |
| `8a5d5b2` only the sides of a region in view are stroked | minimap, player at 40 m/s, 40 regions of 60 corners | 0.86 ms a draw, 9.8 MB/s | 0.66, 1.3 | Pictures identical. How large a real map's regions are is unknown |
| | the same with 400 corners | 1.39 ms, 55 MB/s | 0.87, 4.5 | |
| `b444c31` a map dock that moves redraws alone | overlay open, pointer over the mods: renders of the map's view, of the minimap (debug) | 26/s, 26/s | 2.4, 0.6 | |
| `a959de9` what changes on the open map no longer redraws the page under it | the map's buttons, pins and groups pressed twice a second (debug) | 3.1 page renders/s beyond the clock's | 1.6 | Small |
| `9af84d8` an open map nobody sees asks the trainer for nothing | map left open, minimized (debug) | 1.0 position reads/s | 0 | In the overlay it counts as seen |
| `5132b7c` the clock ticks only while it is drawn | live run, minimized (debug) | 13.8 wakeups/s | 0.2 | One timer to the next second, armed by a draw |
| `3434500` `blocking` stays at 1.6 | idle after any burst of work (debug) | 4 threads at 2.0 wakeups/s each | 0 | 1.7.0 never ends an idle worker: 64 jobs at once leave 64 threads and 130 wakeups/s for good (native). Drop the pin once a release ends them |
| `4884242` no spare room in a game's lists | 6,649 generated games | 519-779 KB unused | 0 | Parsing 40.8 ms instead of 56.5 with one id a game, single runs in debug |
| `4085847` the list is built without copying the catalog's records | start (debug) | 19.2-21.2 MB peak heap | 16.1-16.5 | |
| `1885858` ADD GAME uses the list's own catalog | each ADD GAME (debug) | one more catalog, 5.7 MB | 0 | Without a list it still reads one |
| `dcf9494` of Wand's store only the keys that are read are kept | generated store of 4.2 MB, native release | 51-101 MB peak heap, 85-142 ms | 14-59 MB, 18-60 ms | What fills the 4 MB is a guess |
| `6a6c150` a library over 1 MiB reaches the phone | 12,000 games (debug) | the socket is reset, the phone asks again each second | arrives | A socket may hold 16 MiB unsent, not 1 |

#### tweak-ui (the kit and the GPUI fork)

| Commit | Scenario | Before | After | Cost or risk |
|---|---|---|---|---|
| `4735e71` the system's font fallback stays under Wine when no listed family is there | first start after an update | no window in 6 of 6 tries | a window in 8 of 8 | Windows never took that path (inferred) |
| `f1505fd` a tip that only waited goes without a draw | pointer over the library | 29.8 draws/s, 93,900 allocations/s | 15.0, 34,100 | |
| | the same: rebuilds of the mods list, the hero and the pane | 14.6/s | 1.0 | |
| `c584382` a view cached inside a replayed one replays too | overlay left alone | 28,500 allocations/s, 7.4 ms a draw | 16,400, 6.1 | |
| `b2581f5` a hidden window keeps no frame | under the game, live heap | 14.0 MB | 11.1 | The first draw back is a whole one, 15-20 ms (inferred) |
| `7926718` the vsync thread sleeps until a window wants a frame (upstream #711 and #757 on our frame demand) | idle or minimized (debug) | every vblank: 60/s, 144/s at 144 Hz | 2.0/s | A cloak ends without a message, so a cloaked window that is not mirrored keeps it on every vblank, as before |
| `b888f3e` a frame over the rate limit waits for its time | minimap, player at 40 m/s, this commit off and on (debug) | 45 requests/s at 60 Hz, 90 at 144 Hz | 28, 27 | `PlatformWindow::limit_frames` does nothing on other platforms |
| `28ac037` one frame request for each frame drawn | the run's clock (debug) | 2.0 requests a draw | 1.0 | The handler read the power state through an app update, whose flush asked again |
| `5d2fd3a` a cached view replays without a copy of each primitive (upstream #310) | 4,740 primitives, native release | 330 us a frame | 150 us | |
| `007a0b9` a window's scenes give back what one large frame grew | live heap after the map closed; after the overlay closed (debug) | 21.5 MB; 26.9 MB | 18.1; 20.4 | A buffer shrinks to twice a frame's need once it is four times that |
| `2a05f4c` a dotted stage's points stay on the GPU | `stage: clean` | 5.03-5.26 ms a draw, 16.0 MB at 100%, 19.0 at 125% | 4.41-4.58, 14.0, 14.0 | At 125% every dot is now the same size; at 100% the picture is the same |
| `802ccf8` a node's place is kept in one cache (upstream #333) | 2,041 elements, native release | 43.7 us | 37.1 | |
| `caf966f` a clickable without a hover style listens to no mouse move (upstream #803) | page; overlay with the pointer moving | 2,355; 5,724 allocations a draw | 2,296; 5,540 | |
| `a50aafb` a touchpad scroll past an edge draws nothing (upstream #384) | | | | No touchpad here: its test only |
| `ee19ea8`, `d1c51b9` a cached view is drawn again when its prepaint is retried (upstream #559); a notify of a released entity leaves no entry (upstream #799) | | | | Correctness, each with its test. #799: a picture that landed after its view was gone left an entry for good |

#### The mods list

It was the largest cost left: every hover, and the clock once a second, built all rows in sight again. GPUI could keep only a view of a fixed size, and a mod's row is as tall as its text. The fork now has `ViewElement::cached_tall` (a view kept at its last height while what it drew holds), the kit `Row::memo`, and the list uses it in one line. A hover draws the row under the pointer; whatever notifies the list still draws all of them.

The risk: a hover or the clock used to bring a row up to date even when nothing had said that it changed, and now it stays as it was. I went through everything a row shows and found nothing that changes without saying so; the rule for new code is a trap in `.claude/rules/shell.md`.

| State | Main thread, ms a draw | Allocations a draw | MB/s |
|---|---|---|---|
| pointer over the mods, window | 5.5 -> 3.9 | 4,519 -> 2,045 | 15.8 -> 6.8 |
| pointer over the mods, overlay | 7.3 -> 5.2 | 5,059 -> 1,930 | 50.3 -> 30.4 |
| the clock's draw, once a second | 4.0 -> 3.1 | 2,300 -> 1,506 | 0.52 -> 0.35 |
| overlay left alone | 4.6 -> 4.6 | 1,171 -> 1,140 | 13.8 -> 13.8 |
| mods scrolled | 4.6 -> 4.9 | 5,057 -> 5,165 | 59.2 -> 60.8 |

Before is the branch without this change. Scrolling pays for it, about 5% a draw, and stays under `master`'s 5.1 ms. While the pointer is over the list the live heap is 1 MB higher (a second chunk of the element arena, inferred), at rest it is the same. 75 pictures of every control in the list, the table and the overlay - hover, tips, typing, sliders, menus, hotkeys, folds, pins, filter, Tab, scrolling - are the same on `master` and the branch to the pixel.

#### What behaves differently

- Alt+Tab, the taskbar's preview and a capture of Impulse show its last frame while the game covers it.
- A relative hotkey reads its value first. If the table cannot be read at that moment, the press is dropped instead of using an old value.
- The overlay's minimap follows the player while the overlay is open.
- At fractional scales the dots of Clean and Noisy are all the same size.

#### The refactoring, checked

I read the whole difference from the morning's `master` to `906a648` and `ef4d801` and found no regression. What I measured before and after it: a live run 2,337 and 2,355 allocations a draw, the open map 28.0 and 28.0 draws/s, a trainer that logs 6,466 and 6,474 allocations/s, the live heap 13.9 and 13.9 MB. The largest difference is the overlay under the pointer, 5,705 and 5,891 allocations a draw, 3%, one run each. The menus, settings, map and overlay all work. A walk through 37 states of `master` and the branch gives the same pictures but for the clock, the log's times and the walking player, and both guided tours, taken step by step from the top of the page and from the end of the mods, are the same to the pixel.

Two things I saw and left alone:

- If two of WebView2's processes die at the same moment, a request sent between the two `Cmd::Died` in `crates/wand/src/transport/bridge.rs` could get the wrong answer. From the code only, I could not make it happen.
- Start the guided tour with the mods scrolled down, and its hotkey step frames an empty spot: the key cap it means is scrolled under the page's fixed header (`hero::pinned`). It is older than the refactoring.

#### Gates

On the final commits.

- **tweak-ui**: fmt of the kit and of the fork's changed files, clippy for Windows and wasm32, clippy of the fork for Windows: clean. 349 kit tests, 612 of the fork's `gpui` tests and 27 of its Windows tests under Wine pass. 12 `direct_write` tests are left out, 8 of them fail on `master` too for missing fonts. `web/` is untouched, its `pnpm verify` is clean. Clippy for Linux fails with 4 errors in `ui/src/stage/video/mod.rs`, on `master` too.
- **Impulse**: fmt, clippy for Windows, clippy with `--no-default-features`: clean. Under Wine 1,078 tests pass and 39 fail, name by name the 39 that fail on the refactored `master` (1,072 pass there): `plugins` 24, `agent` 9, `checks` 2, `launchers` 2, `disk` 1, `pe` 1. `the_installer_is_streamed_into_place` is left out, it hangs on `master` too. `checks` on Linux: 20 pass. `web/panel` `pnpm verify`: clean.
- **Release build** of the final commits: `cargo build --release`, cross-built here in 10 minutes. It starts under Wine with an empty profile, the window is up after 1.5 s; the first notices, the set-up, the guided tour, the settings, a change of look, minimize and restore all work. Minimized it wakes 2.2 times a second; idle in front, in the ordinary look, it uses 0.07% of a core and as many wakeups of its own (30 more are Wine's mouse tracking).

### 3. To check on Windows

Build both with `cargo build --release`. `$go` below is `scripts\ui.ps1 -Exe target\release\Impulse.exe -Steps`.

1. **Idle threads.** `$go 'wait:20000;threads:warm;wait:30000;threads:idle'`. `VSyncProvider` should read 0.00 s; `master` reads more the faster the display is.
2. **Under the game.** Start a run, let the game cover Impulse, wait a minute and compare the two processes in Task Manager or with `mem:`: the CPU time should stand still and the private working set be a few MB lower than on `master`, more once the overlay was opened. Alt+Tab shows the last frame, and coming back shows a fresh window at once.
3. **Memory.** `mem:` 20 s after start; open and close the map; open and close the overlay; `mem:` 15 s after each (the NT heap is late).
4. **Startup peak.** `$go 'wait:1000;mem:1;wait:500;mem:2;wait:500;mem:3;wait:1000;mem:4;wait:17000;mem:5'` with your profile. The peak of private memory should fall by 15-40 MB if the store's read sets it (inferred).
5. **Wand's store.** Sign in with Wand, and a trainer whose hotkeys you changed in Wand shows them. I had no real store.
6. **A real Cheat Engine table.** Its values follow while the list is in sight, stand still under the game, and are right at once when you come back. A relative hotkey pressed in the game steps from the value the game has now.
7. **The mods list, by hand**, in the window and in the overlay: number fields, sliders, selection menus, pins, hotkeys and folds while hovering, scrolling and typing. This is the change with the most ways to go wrong; I checked each on Wine.
8. **IN-GAME overlay**, 10 times in and out, with the minimap: the first frame shows, nothing stays stale, the minimap follows, the window is right when the overlay leaves. The mirror path never ran here.
9. **No lost frame.** Restore from minimized and from the tray, another virtual desktop and back, monitor off and on, sleep and wake, a second monitor pulled. The window must be fresh at once; at worst half a second after a cloak that ends without a message.
10. **Smoothness.** Walk and drive with the minimap on a 144 Hz display. If the walk looks stepped, `STEP` in `map/stage/motion.rs` from 0.5 to 0.25 doubles its frames at walking pace. PresentMon's `msBetweenDisplayChange` beside `msBetweenPresents` tells whether the frames are spread evenly.
11. **Looks.** `scripts\smoke.ps1 before` on `master`, `after` on the branch: no difference but the clock. At 125% look at the dots of Clean and Noisy.

### 4. Found but not shipped

Everything the first report listed is now shipped, or is here with the reason.

**For the next update of the fork**
- **#475**, a timer costs one thread-pool callback instead of three: with the minimap up about 30 of the pool's 75 wakeups a second would go (inferred). It changes return types in files we changed too. My own smaller version panicked whoever awaited a dropped timer.
- **#309**, painting text: 10-30 us a draw here (estimate from their numbers), in conflict with much of our text code.
- **#688, #291, #739**: nothing Impulse does would show it.

**Not worth it**
- **At least 64 decoded tiles stay while a map is open** (17 MB): the code keeps them on purpose, or a burst of loads pushes out what a zoomed out view shows meanwhile.
- **An element arena's second chunk** (1 MB) stays after a large frame: mostly pages never touched (inferred), so it costs little real memory.
- **The remote's views are built without a phone**: I tried leaving them out. It saves 3,900 allocations once at start and 8 a hotkey press, for more code than that is worth.
- **The phone's map asks 4 positions a second, the media cache is walked every 10 minutes, Drive sync serializes every map every 5**: each far below what can be measured here.
- **The New Year look above 75 Hz**: the window is woken on every vblank and drops the rest. Noise for a month a year.
- **The scrollbar's fade redraws its page for 0.5 s**: it is in `gpui-base` from crates.io, not in our fork.

**Only on Windows**
- **The mirrored window also presents where nobody sees it.** Needs the overlay DLL.
- **Frame pacing**, a guess: draws start from `DwmFlush` through a `WM_PAINT`, the lowest priority message, and present with interval 0. That alone could spread the times between presents while the display stays even. Check 10 tells whether there is anything to fix.

### 5. Disproved

- **The minimap redraws at the display's rate**: no, inactive windows stop at 30 fps. The waste was the wakes in between and frames that showed nothing.
- **Group grids are built eagerly**: outdated, they are windowed.
- **A held back frame that asks with a deadline** (my first version of `b888f3e`): no gain at 60 Hz, 60.0 against 59.8 requests/s. Reworked into a limit the demand knows.
- **A timer as the platform's callback inside `Task`**: a dispatcher that drops its timers then panics whoever awaits one. Reverted.
- **Parsing less of Wand's store is enough**: not for UTF-16 in the log (101.2 -> 101.2 MB), where the replay sets the peak.
- **A kept row makes scrolling cheaper**: no. A row that moved is drawn again, and keeping it costs a little on top.
- **Leaks**: none in 12 openings of a 5,000 pin map and 30 game switches.

### 6. Not covered

- Windows itself: private memory, GPU, presents, DWM, DirectWrite, video, WebView2.
- The seasonal look's snow and lights. Their shader cannot be built here, so they were invisible and their cost is not measured. By their code they present up to 75 frames a second in the active window without drawing a view, and stand still during a run, with the map open and in the overlay. Measured with the look on: minimized nothing is presented, and the window comes back whole.
- The IN-GAME mirror (needs the overlay DLL), a real Cheat Engine, two trainers in one game, a real catalog, map or account.
- The phone's panel was read and its checks run, not profiled. Android, macOS and touch not at all.
