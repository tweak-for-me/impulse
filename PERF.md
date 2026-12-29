# Performance and memory pass, 2026-12-22 to 29

This fifth pass went over in-game tracking: Impulse's `world-marks` and impulse-overlay's `depth-pick`. The fixes are on those two branches. `perf/audit` holds what belongs to `master` too: 2 commits in Impulse (on `3f1f2267`) and 1 in impulse-overlay (on `11beee6`). Under the first section stand the reports of the earlier passes; their commits are in `master`. To run it again: `tools/perf/README.md`.

**Measured** - counted or timed here, the same way on both builds. **Inferred** - follows from the code and a measurement. **Guess** - neither.

## In-game tracking, 29 December

### 1. Result

On Windows' side the tracking was in good shape: the camera search, the marks and the picked point held in every check, and what I fixed there is small. On Linux it was not. Marks in Direct3D games swam while the camera turned, by up to 16 px, and by up to 30 in a game with several frames on their way; most of them gave no point under the crosshair, or a wrong one; the ways to a camera were never kept, so each start searched again; and a game could freeze for good as the overlay or a trainer went into it. All four are fixed.

After the fixes the marks stand on their places in every Direct3D, Vulkan and OpenGL stand-in, no farther off than the pictures can tell (0.7 px), and each of the 17 depth modes gives the right point, the first click too. Four of the demo's checks still fail under Proton at their last step: a mark on a thing that moves, which no app can make yet (4). Under a stress of worlds, aims, marks and picks on a game that makes its depth and its buffers anew, about 8,700 picked points were right and none wrong, and the ring lay in its place in 363 worlds of 363.

Impulse's own part costs about half of what it did: walking among 30 pins, a tick of the pins, four a second, takes 2.3 ms on average instead of 4.2, as it hands over 2.0 MB a change instead of 8.4. PIN THERE no longer draws all the time it is on.

"Impulse quits with the game it was opened beside", asked for last time, was already in `master` (`63b4d348`). With a real Proton the game's command ends 6.6 to 8.6 s after the game: ended or killed, Impulse in the tray, with the first start's notice open, or opened as the library. A test holds it now.

### 2. Shipped

**impulse-overlay, `depth-pick`**, `7d33b39` to `ea89d9d`. The rows marked L act under Wine and Proton alone, the others on Windows too.

| Commit | Scenario | Before | After | Cost or risk |
|---|---|---|---|---|
| `7ebb18f` a game does not freeze as the DLL comes in, L | a thread started in a game again and again, 1,500 times | the game stood for good after 2 to 45 starts, in every run | none | 3 -> 8 ms a start. Wine makes such a thread inside a signal, on one of the game's own threads; one caught in its `malloc` never wakes. The start now waits for a thread at a safe place, a second at most. A game whose threads all sit in the graphics driver gets no such care |
| `ca5d3af` marks stay on their places in Direct3D games, L | a game with one frame on its way, the farthest a mark is off while the camera turns: Direct3D 11, 9, 9Ex | 16.5, 10.5, 9.5 px | under 1.5 | The camera is read when the game asks for its frame, not when Vulkan shows it. The hooks for it come in up to half a second after a game's camera is found for the first time |
| `27978ac` the same however many frames are on their way, L | Direct3D 12 with three on their way, 12 runs, half of them with a loaded GPU; at a 30 FPS cap with load, 3 runs | 9 of 12 off, by 10.5 to 29.5 px; 3 of 3, by 11.5 to 19.5 | 0.7 px in all 15 | The frames are counted. To start the count the game's Present waits once until its GPU is done, as a camera starts and after each new swap chain: mostly 1-20 ms here, 41 at the most with load, and never over 250 |
| | `check world d3d12`, whose stand-in has three frames on their way since `ea89d9d` | 2 of 6 pass | 6 of 6 | |
| `d690d6c` a click waits until the game's own frames are seen, L | the first click right after a game's camera is found, in 17 depth modes, three times each | 29 of 51 right, the others a wrong point or none | 51 of 51 | Such a click is answered up to half a second later |
| | a Direct3D 11 game that clears its depth for the interface, 6 runs of 9 worlds: clicks that said "sky" | 32, in 5 of 6 runs | 0 | |
| `5f6c716` a Direct3D game gives its depth where it draws, L | a point picked in 13 depth modes of Direct3D 11 and 12 | 10 fail | 13 pass | A second renderer, only while someone waits for a depth. 0.07 ms of CPU a frame for the DLL in all, 0.25-0.35 with PIN THERE's ring |
| `039fc8a` the ways to a camera are found, L | a second start of the same game | the whole memory searched again | found by its ways in about 0.4 s | |
| `c8112a6` the scene is found though the game clears its depth for the interface | such a game on Direct3D 12 or Vulkan | "sky" | the point | A test holds it |
| `de6b1f9` the ring stays while the app writes its next aim | the app's aim read while it is half written | no ring for some frames | the last one stays | Found by reading, held by a test |
| `4dcc792` a clear of the depth is seen though another thread records, Direct3D 11 | four threads with 200,000 calls each at once, three runs: calls not seen | 52,073, 37,963, 22,357 | 8, 0, 8 | The wait is bounded: 1,000 looks at the lock, then as before |
| `7d86cff` still copies are read a page at once | 40,000 still copies of a camera followed, one sample | 40,000 reads, 1,054 ms, 80 MB kept after 100 samples | 5,000, 147 ms, 2.5 MB | The counts and the bytes hold on Windows, the times are Wine's |
| `52fb069` the size of a Vulkan depth image is asked once | images made only to ask for a size | 136 in 35 looked-at frames, 249 us | 4 in 45, 6 us | |
| `eec0996` only barriers that end a depth texture's writing are looked into; `c0d0210` one copy of the depth at a frame's end in Direct3D 11 | a looked-at frame of a game with hundreds of barriers; with several depth textures | each compared with all before it; a copy for each deeper guess | only those that matter; one | Inferred, not timed |

**Impulse, `world-marks`**, `5fd560a9` to `49cf753c`:

| Commit | Scenario | Before | After | Cost or risk |
|---|---|---|---|---|
| `9d829b5d` the pins' picture in the game is no larger than what is in it | walking among 30 pins, the game at 1920x1080: a new part handed over, mean; a tick on the UI thread, mean | 8.4 MB, 5.1 ms; 4.2 ms | 2.0 MB, 1.7 ms; 2.3 ms | At most 3 more surfaces opened in the game per world. In the game its three copies start at 1 MB each instead of 8; at 4K at 2 instead of 16 (computed) |
| | the same for 22 s: allocated a second; live heap; its peak | 19.6, 29.7, 40.5 MB | 9.1, 21.7, 25.7 MB | |
| `49cf753c` PIN THERE's note asks for no frames while it stands | PIN THERE on, 8 s: draws a second; CPU of a core; allocated a second | 28.7; 9.6%; 21.0 MB | 0; 1.8%; 5.9 MB | The CPU includes the software GPU. The note shows at once, no longer behind three others |

**Impulse, `perf/audit`**:

| Commit | Scenario | Before | After | Cost or risk |
|---|---|---|---|---|
| `e9b685bb` a game does not freeze as a trainer or the overlay goes into it, L | exports started in a game through `agent`, up to 300 a run | Direct3D 12: 4 of 4 runs freeze, after 5 to 65; Vulkan: 5 of 6, after 0 to 73; Direct3D 11: none in 1,500 | none in 809, 28 and 1,340 | 15 -> 23 ms a start in a debug build. 28 starts on Vulkan are too few to prove it there. How often a real game froze is not known: one run makes a handful of starts |
| `7d42bd17` a test: Impulse goes with the game it was opened beside | the launcher's script, three ways to break it | nothing told | each is told | |

**impulse-overlay, `perf/audit`**: `8376a0e`, L: of a game's two windows the one its frames are in gets the overlay's input. It is a fault of 0.1.1 as well: with a second window the mouse and the keyboard could miss the overlay for up to a second.

### 3. To check on Windows

1. **A real game on each of Direct3D 11 and 12 and Vulkan**: marks while the camera turns fast, PIN THERE on the ground and on a wall, the game resized and its resolution changed. Its own Direct3D renderers and depth ran here only on top of DXVK and vkd3d, with the pictures handed over as pixels.
2. **PresentMon with the marks on, with PIN THERE on, and without**: the DLL's part should be too small to see (inferred). The GPU's part of a looked-at frame, a copy of the depth and one dispatch, I could not time.
3. **A game that turns its camera off** (a cutscene, a loading screen, a photo mode): how long until the marks are back.

On a real Linux desktop: one Direct3D 11 and one Direct3D 12 game under Proton, the marks while turning, a click with PIN THERE as the first thing, and a game started and joined ten times.

### 4. Found but not shipped

- **Under Proton, for up to half a second after a game's camera is found for the first time**, its Present is not heard yet, and marks can lead by the frames on their way. A click waits for it. Hearing it sooner needs a wake from the drawing thread for half a second in a game's life.
- **A mark on a thing that moves leads by the frames on their way, under Proton**: the thing's place is read as the frame is shown. By 2.5 to 7.5 px at the worst in the last step of the demo's `check d3d9, d3d9ex, d3d11, d3d12`, 11 of 12 runs over the limit of 1.5. Only the demo makes such a mark, the SDK has no call for it. Before it gets one, the place should be read as the game asks, like the camera.
- **The depth of a Direct3D 9 game under Proton** is still looked at in Vulkan, where the game's frame begins and ends anywhere, so a point can be a neighbour frame's (inferred: the demo has no such game).
- **The first show of the pins** takes 31-56 ms with 30 pins, 125 ms with 100, once, on the UI thread: all pictures are drawn at once.
- **A camera lost with no known way** (a game's first run): a search that falls into a loading screen follows stale copies, and the next comes after 10, 20, 40, then 60 s. Cutting it short did not help, see 5.
- **`Fit` accepts a constant offset** below a quarter of the player's distance from the world's zero. A trainer that tells a position with an offset would put the pins that much off; I know of none.
- **No depth, so no PIN THERE**: a Vulkan game with a unified image layout or a multisampled depth; a Direct3D 11 device of feature level 10, which has no compute shader.
- **An app of the SDK whose aim moves every few milliseconds** sees no ring until it rests for about three frames. Impulse's aim stands still.
- **Small**: all recording threads of a game share one lock in a frame that is looked at; the search samples at normal priority while tens of thousands of copies are left; a full atlas, a new frame size or a lost camera ends an edit under way; labels of near pins overlap; two Direct3D swap chains inside one window of a game under Proton would be counted as one (not tried).
- **`Cargo.lock` on `master`** still names impulse-overlay's crates 0.1.0 beside 0.1.1: a build with `--locked` fails, and any other rewrites the file.

### 5. Disproved

- **Reading a game's memory under Proton stops its threads.** 1 GB/s of reads or 9,700 queries a second change nothing in a spinning thread of the game.
- **The search should stop its reads as soon as the camera is lost.** Tried: found again after 9.4 s and more instead of 6.7. Taken back.
- **`Fit` should stop at the first frame that fits.** Noise. Taken back.
- **The overlay leaks while it draws.** The game grew by 76-128 KB/s with anything drawn. It is the software GPU, which keeps one block of 536 bytes a frame: the DLL's own heap stands at 7,408 bytes in 14 blocks over 10,000 frames.
- **The marks hold the game's Present for 17-19 ms.** The software GPU again; the overlay's part is in 2.
- **`ca5d3af` broke `check d3d12`.** It failed before as well, 2 of 2: for the mark on the thing that moves, see 4, and for the stand-in's second queue, see the last one here.
- **A 30 FPS cap shows a frame twice and upsets the count.** Not with this Proton, on Direct3D 9, 11 and 12.
- **A new size upsets the count in Direct3D 12.** With the ordinary `ResizeBuffers`, a new size each second: 0.7 px in 6 series. The stand-in itself then takes a queue for each buffer, which hardly a game does, and marks are up to 32 px off in single pictures: vkd3d shows a buffer the other queue has not drawn yet, so the game's own picture is an old one. When the stand-in waits for that queue before its Present, all are at 0.7.

### 6. Not covered

GPU time and memory, FPS, private working set. Windows' own DXGI and real drivers; the hand-over of shared textures there, which this machine cannot do. Real games, their cameras and anti-cheats; other overlays in the same game. HDR.

### Gates

- **impulse-overlay, `depth-pick`**, on `ea89d9d`: fmt and clippy clean in four variants (with and without the depth, 64 and 32 bits). The demo's checks under Proton: 44 of 44, that is marks on six APIs, picks in all 17 depth modes, alone and with marks, input, regions, Vulkan and OpenGL. `check d3d9, d3d9ex, d3d11, d3d12` fail there at their last step, before and after, see 4 and 5. With the DLL behaving as on Windows 30 of 33 pass, those four among them; the other three are `check sdk`, which needs shared textures. `check over` needs DirectComposition, which Wine does not have. Unit tests: 91 of the DLL's pass, one more than before, and the same 28 of all crates fail before and after, each for what Wine lacks.
- **Impulse, `world-marks`**: fmt, `checks`, clippy, clippy without default features: clean. `client` and `shell`: 571 tests pass.
- **Impulse beside the walking game**, on the merged trees: the camera lost and back, at another address, the game ended and started three times (threads, handles and heap steady), the height told second, other hotkeys, an own map, 100 pins in 400 m, PIN THERE put, edited, moved, saved and deleted, the map's tabs turned during a run.
- **`master` merged into both branches**, kept here and not pushed: 3 files conflicted in Impulse, 8 in impulse-overlay. The overlay's is made on the final state, with `8376a0e` in it: 44 of 44 checks, and with a second window of the game 0.7 px in 6 of 6 runs, where the merge before `27978ac` was off in all 6 by 9.6 to 25.5. The merged trees pass the same gates. In Impulse 1,173 tests pass under Wine and 47 fail, the same as in the older reports.
- **`perf/audit`**: fmt, `checks`, clippy clean in both; the agent's tests, the launcher's test with dash and with bash, `check input`.
- **Release build** of the merged Impulse, cross-built here in 7.5 minutes: it starts under Wine with an empty profile, its first run stands on the screen after 2.5 s, minimized it takes no CPU and wakes 2.2 times a second, and it comes back whole.

## The in-game overlay and 0.16.0, 28 December

### 1. Result

The overlay is as fast as it was meant to be, but for one thing: while it was open in a game, every move of the pointer drew all of Impulse's window again and kept nothing. That is fixed: 16.3 -> 6.9 ms and 7,120 -> 2,070 allocations a draw.

In the game the overlay adds about 11 µs of CPU to a frame it draws in and 2.6 µs to one it does not: a quarter of a percent of a frame at 240 FPS. Impulse behind the game draws a walking player's minimap 12 times a second at about 0.5 ms each, and nothing while the player stands. I read all of impulse-overlay and all that is new in Impulse, tweak-ui and the remote panel. The older states and the animations cost what they did on the 24th; only the rows of the mods got a little dearer, for a reason (4).

The runs under Proton also showed three faults of the overlay on Linux. They are fixed, and one of the fixes saves work there.

The app was measured under Wine 11, the overlay under Proton Experimental with DXVK, both with a software GPU and the generated data of the older report. What the overlay costs a real GPU is not known: see 3.

### 2. Shipped

The first acts on Windows too (inferred), the others under Wine only.

| Commit | Scenario | Before | After | Cost or risk |
|---|---|---|---|---|
| tweak-ui `9b520d3` the pointer posted to a held window no longer redraws all of it | the overlay open in a game, the pointer moving; ms and allocations a draw; draws of the whole window a second; CPU of a core. Two pairs | 16.3; 7,120; 16; 188% | 6.9; 2,070; 0; 148% | Under Wine it shows only with `4f41bc55`. On Windows the pointer is over the game, not over Impulse's window, and Microsoft documents the same answer: "a leave notification is generated immediately" ([TRACKMOUSEEVENT](https://learn.microsoft.com/en-us/windows/win32/api/winuser/ns-winuser-trackmouseevent)). The pointer's shape in the game still changes with each move, without a draw (read, not seen: the picture is grey here) |
| Impulse `4f41bc55` the open overlay leaves the clicks and the focus to the game | the overlay open over a game in a window, one click in it: KDE and GNOME, each on X11 and Wayland, and metacity | the click goes to Impulse's own window, the overlay closes, the game loses the focus | the overlay stays, the game keeps the focus | While the overlay is open Impulse's own window takes no clicks and no focus; both come back as it closes |
| | openbox, a game in a window; a fullscreen one | closes 76-190 ms after it opened; its hotkey never closes it, 5 of 5 | stays; closes | |
| Impulse `84a93259` the cards' window stays off the screen over a fullscreen game | KDE on X11, a fullscreen game, the minimap on | a second minimap in the corner of the screen | gone | With a second screen on KDE's Wayland the cards still go into the game |
| Impulse `14dcc8a1` a hotkey that comes all at once after a pause is not lost | nine chords sent at once, 6 s apart | 4 lost | 0 lost | The hook's thread wakes every 3 s. A chord pressed by hand was never lost: 20 of 20 before |
| tweak-ui `faa88c2` no Present for a window kept off every screen under Wine | with `84a93259`, walking with the minimap: presents a second; wakeups; CPU of a core | 13.0; 1,359; 15.1% | 1.0; 1,000; 12.8% | The CPU includes the software GPU: on a real one the gain is its copies and the compositor's work (inferred) |

### Measured: the overlay in a game

1600x900, a stand-in game at 60 frames a second, 8 s each, with the five commits. The clock in Impulse's own window draws once a second in every state (about 4 ms, 1,800 allocations); it is left out of the first four rows.

| State | Draws/s | Main thread, ms a draw | Allocations a draw | Heap, peak MB |
|---|---|---|---|---|
| no card | 0 | | | 14.3, 16.9 |
| minimap, the player stands | 0 | | | 16.4, 17.2 |
| minimap, the player walks | 12.1 | 0.5 | 56 | 16.4, 17.1 |
| minimap, nearby and tracking, the player walks | 12.1 | 0.5 | 60 | 16.6, 17.3 |
| the overlay open, the map in it, the player walks | 3.4 | 4.8 | 1,308 | 24.6, 30.6 |
| the same, the pointer moving | 16.5 | 6.9 | 2,070 | 24.2, 30.1 |

In the game, where the DLL runs, on Vulkan (under DXVK it draws there), 600 drawn frames: the scene 4 µs, its quads 1.4, the commands 2.0, the semaphore 0.8, the fence 1.5, the rest 1.0. The first import of a picture takes 8 ms once. Handing the commands to the driver takes 7 ms here, over 99% of the whole: that is the software GPU drawing, not a cost of the overlay. A Present with nothing to draw, by the overlay's own bench: 2.6 µs, 99% of them within 6.2.

### Measured: the app, the last pass's build against the new one

8 s each, 60 Hz. The first five are means of three pairs; one pair is off by up to a tenth.

| State | Draws/s | Main thread, ms a draw | Allocations a draw |
|---|---|---|---|
| a live run beside the game | 1.0 | 3.9 -> 3.9 | 1,546 -> 1,623 |
| pointer over the mods | 12.7 -> 12.9 | 4.2 -> 4.5 | 2,071 -> 2,180 |
| mods scrolled | 38.8 -> 38.6 | 6.8 -> 7.4 | 5,177 -> 5,659 |
| map, the player walks | 3.0 | 5.6 -> 5.7 | 1,730 -> 1,792 |
| map dragged | 25.0 -> 25.4 | 4.3 -> 4.4 | 989 -> 1,044 |
| pointer over the library | 13.0 -> 13.1 | 3.5 -> 3.7 | 2,193 -> 2,219 |
| pointer over a tip | 10.1 | 3.9 -> 4.0 | 1,481 -> 1,538 |
| map used | 11.0 | 7.2 -> 7.0 | 2,242 -> 2,243 |
| under the game, with or without the map; minimized | 0 | | |
| trainers and tables, one page after the other | 24.8 -> 26.4 | 4.4 -> 3.9 | 2,512 -> 2,480 |
| two games in turn | 16.5 -> 16.4 | 5.0 -> 5.0 | 2,856 -> 2,953 |
| the settings' pages turned | 23.9 -> 25.6 | 3.8 -> 3.4 | 1,889 -> 1,814 |
| the page's menu opened and closed | 23.8 -> 23.0 | 3.7 -> 3.6 | 2,115 -> 2,153 |
| the settings opened and closed | 14.8 -> 15.8 | 5.5 -> 4.4 | 2,948 -> 2,287 |
| a two-way switch pressed | 21.5 -> 23.5 | 4.5 -> 4.3 | 2,588 -> 2,432 |
| the filter of the mods pressed | 24.1 | 3.6 -> 3.4 | 2,131 -> 2,057 |

Live heap in front: 14.2 MB in both.

### 3. To check on Windows

1. **The pointer over the open overlay**: Impulse's CPU while it moves in circles, before and after `9b520d3`. Its main thread should have less than half the work (inferred, see 2). The pointer's shape should still change over a text field and a link.
2. **A real game with the overlay**: PresentMon's frame and GPU time with the overlay off, with the minimap, and open; one game each on Direct3D 11, 12 and Vulkan. The CPU part should be too small to see (inferred). I could not time the GPU's part, and I only read the Direct3D and OpenGL paths.
3. **A game in HDR with a card on**: while it draws in HDR, the DLL's own thread asks Windows for the display's white level about twice a second (`draw/hdr.rs`, `refresh`), with `QueryDisplayConfig`. If the frame times show a spike every half second, ask only when the swap chain or its monitor changes. That it shows is a guess.
4. **On Linux, a real desktop**: a game in a window with a click in the overlay; on KDE with X11 a fullscreen game with the minimap; the overlay's hotkey on a controller's button, after ten seconds without a key.

### 4. Found but not shipped

- **The open overlay copies its whole picture for every draw, twice**: 1.4 megapixels here, 33 MB at 4K (computed). Copying only the changed part needs `MirrorFrame` to carry the damage, the SDK to take it and a new tag of impulse-overlay. It matters only while the overlay is open and the pointer moves, about 16 draws a second here; the cards are copied by their own size already.
- **A mod's row costs a little more to draw**: each row and each of its hotkeys has a menu under the right button now. Closed, they add 0.27 ms and 368 allocations to a draw while scrolling, 4% of it. Keeping a closed menu's states in one place would win about 1% and make its opening harder to follow.
- **No Present for the open overlay's own window under Wine either**: 3.5 -> 0 presents a second, 25.6 -> 18.0% of a core with the software GPU. But KDE without compositing raises that window over a game in a window, and the player would see black where the overlay is.
- **Left on Linux, as before**: in i3 the overlay closes at once over a game in a window, and over a fullscreen game that was there before Impulse its hotkey works only after a first click in the game; on KDE with X11 and compositing off, over a game in a window, Impulse's own window covers the game.
- **Small**: two passes over the library a draw while the menu of the page's picture is open (`same_title`); the notice of what is new is laid out again every second, with the clock.

### 5. Disproved

- **Several cards mean several rounds of copies.** They share one window and go over in one round: three cards draw as often as one, at the same 0.5 ms.
- **The hint keeps the overlay drawing.** 30 draws a second for the 5.5 s it is up, then none.
- **The DLL holds the game's Present for 7-23 ms.** It is the software driver, see above.
- **0.16 keeps 2 MB more heap.** That was the open notice of what is new.
- **The position's followers** (the tracking strip, the nearby list, the next card's look): noise at 4 positions a second.

### 6. Not covered

GPU time and memory, FPS, private working set. Real games, anti-cheats, and other overlays in the same game (Steam, Discord, RTSS). HDR. The Direct3D 9, 11, 12 and OpenGL paths of the DLL were read, not run. The remote panel was read, not measured, and its `pnpm verify` not run: nothing here touches it. The Android app was not looked at.

### Gates

On the final commits, on Linux and under Wine; `scripts\check.ps1` itself was not run, there is no Windows here.

- **tweak-ui**: fmt of the kit and of the fork's changed files, clippy for Windows and wasm32, clippy of the fork for Windows: clean. 424 kit tests, 620 of the fork's `gpui` tests and 30 of its Windows tests under Wine pass; the 12 `direct_write` tests are left out, as before.
- **Impulse**: fmt, clippy for Windows, clippy with `--no-default-features`: clean. `checks`: 20 pass. The launcher's tests pass with dash and with bash. Under Wine 1,137 tests pass and 47 fail: 41 as in the older reports, 4 of the new ones pass once what this Wine lacks is there, and 2 test Windows' own file rights. None is in a crate that changed.
- **The final code**, a build with the counters, in six runs with a game, in a window and fullscreen, under openbox, KWin, Metacity and Mutter: the overlay opens, stays through a click, closes with its hotkey and opens again; the game keeps the focus.
- **Release build** of the final commits, cross-built here in 15 minutes beside another build: it starts under Wine with an empty profile, the window is up after 1.5 s; minimized it takes no CPU time, and it comes back whole.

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
