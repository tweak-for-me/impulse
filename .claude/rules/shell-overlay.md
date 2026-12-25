---
paths:
  - "crates/shell/src/overlay/**"
---

# shell overlay

`overlay/`: the overlay over the game and inside it. `Layer` is the window's mode (`over` over the game and back, `over/inside.rs` its IN-GAME side); `InGame` owns the live run's canvas and resolves the mode; `Hud` is the view and its `Docks`; `Glance` the panes over the game while Impulse is behind it; `Notes` the notes over the game.

## Invariants
- Hotkey, foreground events, activation loss and UI asks are `Ask`s run one at a time by the one `switch` task. Win32 calls that move, show, raise, lower or cloak our window run there (or in `Glance`'s call task), never inside a GPUI update: they run GPUI's callbacks at once.
- The overlay goes over the live game only, never the desktop or another app; a window hidden or minimized before goes back so as it leaves. Without the foreground it leaves again.
- One set of keys in both modes, bound in `Input` as `Scope::Hud`: they act, hidden from other apps, only while the live game is in front or the HUD is up. Inside the game `Input` sends each key to the HUD, hidden from the game but for what the system acts on (Alt, Win and their shortcuts): the DLL's block misses some games' input (Unity 6's raw input buffers). The game keeps the focus.
- `InGame` asks for the canvas off the UI thread; any `Err` falls back to over the game quietly. A generation bumps whenever the canvas drops, so a late answer is dropped. Under Wine the overlay never goes over the game: a canvas refused or not ready 10 s after it came opens the `Unavailable` dialog, which offers OFF for that game.
- `Glance` alone tells the live map to follow the player, and only while a map pane's dock shows, over the game or in the open overlay. Its rect is read on the mirror's start, `Resized` and `Playing`, never per frame.
- The map never names the overlay: the `Hud` hands `Maps` the shot (PIN HERE WITH A SHOT) and keeps SHOW ON MAP's `Spot` until `Maps::reveal` takes it.
- A dock's settings write their owners' state (prefs, `LiveMap`, `Hotkeys`' keys), never a copy. Dock layout is one for all games (`docks.json`).
- A new dock: a `Spec` in `DOCKS` (`layout.rs`), an arm in `Hud::render`, its `Tweaks` in `Hud`'s list by dock id.

## Traps
- Windows refuses `SetForegroundWindow` without the last input, and a hooked press gives none: `take_input` sends an empty input and attaches to the front window's input first.
- Raise only after GPUI's fullscreen switch, or the layer's rect is saved for the way back. Restore first: a minimized or hidden window has no rect. The switch is set, never toggled blind. `lower` never goes behind a topmost window.
- Never read the foreground from a foreground event, it may be late: `switch` reads `topmost::foreground()`.
- `exclusive` is read once per entry, before our window covers the game: Windows answers for the whole session, seconds late.
- `give_back` restores a minimized game with `ShowWindowAsync`: a hung game must not hang the caller.
- Windows skips our keyboard hook while we are in front if we registered raw input: tao's raw input stays off (`DeviceEventFilter::Always` in `wand`'s webview).
- Over the game the window is transparent and the kit's `Surface` paints a background too: `see_through` clears both.
- GPUI's `update_in` and `*_in` callbacks run in the window that drew the entity last, not the task's: `Layer` is updated through `update_layer`.
- The first canvas ask waits (60 s at most) for a window of a game's size: an Unreal game holds a hidden window in front while it loads.
- Posted mouse input (`topmost::post_input`) carries no modifiers; typed keys bring no key-ups, IME or dead keys.
- The window stays cloaked until a frame of the new layout shows (`reveal`, 500 ms at most).

## Decisions
- Over the game the HUD takes the focus; inside, the main window sits cloaked and never activated behind the game, mirrored into layer 0: one HUD, two ways in.
- No brackets on a HUD card: themes differ in rounding.
- No DLL of ours in a game: one whose clicks pass the DLL's block keeps OVER THE GAME.
- The notes never show while the overlay is up, and all go as it comes up or the run ends.
- A mod's note comes from `RunEvent`, not `TrainerEvent::Set`: that also tells a batch (the mods put back, a reset, a collection) and a refused value going back.
- Under the game the window draws nothing (`Window::set_cover`), as nobody sees it: Alt+Tab shows its last frame until the game leaves the front.
