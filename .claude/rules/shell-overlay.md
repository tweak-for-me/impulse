---
paths:
  - "crates/shell/src/overlay/**"
---

# shell overlay

`overlay/`: the overlay over the game and inside it. `Layer` is the window's mode (`over` over the game and back, `over/inside.rs` its IN-GAME side); `InGame` owns the live run's canvas and resolves the mode; `Dll` the in-game overlay's release here and its fetch; `Hud` is the view and its `Docks`; `Glance` the panes over the game while Impulse is behind it; `Notes` the notes over the game.

## Invariants
- Hotkey, foreground events, activation loss and UI asks are `Ask`s run one at a time by the one `switch` task. Win32 calls that move, show, raise, lower or cloak our window run there (or in `Glance`'s call task), never inside a GPUI update: they run GPUI's callbacks at once.
- The overlay goes over the live game only, never the desktop or another app; a window hidden or minimized before goes back so as it leaves. Without the foreground it leaves again.
- One set of keys in both modes, bound in `Input` as `Scope::Hud`: they act, hidden from other apps, only while the live game is in front or the HUD is up. Inside the game `Input` sends each key to the HUD, hidden from the game but for what the system acts on (Alt, Win and their shortcuts): the DLL's block misses some games' input (Unity 6's raw input buffers). The game keeps the focus.
- `InGame` asks for the canvas off the UI thread; any `Err` falls back to over the game quietly. A generation bumps whenever the canvas drops, so a late answer is dropped. Under Wine the overlay never goes over the game: a canvas refused or not ready 10 s after it came opens the `Unavailable` dialog, which offers OFF for that game.
- `Glance` alone tells the live map to follow the player, and only while a map pane's dock shows, over the game or in the open overlay. Inside, its panes lie in the canvas's frame as the HUD does, never in the window's client area: a game may draw another size than its window. Read as the panes are placed, never per frame.
- A window near a game is placed by `overlay_window::place` alone. `Glance`'s window over the game is made and followed in its call task, and its frame callback holds a `Weak` of it: the window goes with `Glance`, not with GPUI's.
- The map never names the overlay: the `Hud` hands `Maps` the shot (PIN HERE WITH A SHOT) and keeps SHOW ON MAP's `Spot` until `Maps::reveal` takes it.
- A dock's settings write their owners' state (prefs, `LiveMap`, `Hotkeys`' keys), never a copy. Dock layout is one for all games (`docks.json`).
- A closed dock is drawn on for a moment as its last picture (the kit's `genie`): `hold` is not asked for it, and what it showed may go at once. It keeps `full` till it is gone, so one shown again on its way comes back as it left.
- A new dock: a `Spec` in `DOCKS` (`layout.rs`), an arm in `Hud::render`, its `Tweaks` in `Hud`'s list by dock id.

## Traps
- Raise only after GPUI's fullscreen switch, or the layer's rect is saved for the way back. Restore first: a minimized or hidden window has no rect. The switch is set, never toggled blind.
- The game's area is read before the focus goes: it may minimize itself without it. Out of exclusive fullscreen the screen may take another size: the monitor's is read after.
- Never read the foreground from a foreground event, it may be late: `switch` reads `foreground::window()`.
- `exclusive` is read once per entry, before our window covers the game: Windows answers for the whole session, seconds late.
- Windows skips our keyboard hook while we are in front if we registered raw input: tao's raw input stays off (`DeviceEventFilter::Always` in `wand`'s webview).
- Over the game the window is transparent and the kit's `Surface` paints a background too: `see_through` clears both.
- GPUI's `update_in` and `*_in` callbacks run in the window that drew the entity last, not the task's: `Layer` is updated through `update_layer`.
- The first canvas ask waits (60 s at most) for a window of a game's size: an Unreal game holds a hidden window in front while it loads.
- Posted mouse input (`foreground::post_input`) carries no modifiers; typed keys bring no key-ups, IME or dead keys.
- The window stays cloaked until a frame of the new layout shows (`reveal`, 500 ms at most).

## Decisions
- IN-GAME by default, the first run's tile ticked: the first start says what is downloaded, and nothing is before its Finish. Unticked is OFF.
- Over the game the HUD takes the focus and covers the game's frame, as inside; inside, the main window sits cloaked and never activated behind the game, mirrored into layer 0: one HUD, two ways in. Meanwhile previews show Impulse's icon: the window's picture is the HUD's. Stop mirroring before reveal.
- All passive cards are drawn by one window off the screen, and go into the canvas or a window over the game as whole textures: beside a busy game popups of their own got half the pictures and held the UI thread. Under Wine only into the canvas.
- No brackets on a HUD card: themes differ in rounding.
- A game whose clicks pass the DLL's block keeps OVER THE GAME.
- The notes never show while the overlay is up, and all go as it comes up or the run ends.
- A mod's note comes from `RunEvent`, not `TrainerEvent::Set`: that also tells a batch (the mods put back, a reset, a collection) and a refused value going back.
- Under the game the window draws nothing (`Window::set_cover`), as nobody sees it: Alt+Tab shows its last frame until the game leaves the front.
