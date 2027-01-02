---
paths:
  - "crates/shell/src/overlay/**"
---

# shell overlay

`overlay/`: the overlay over the game and inside it. `Layer` is the window's mode (`over` over the game and back, `over/inside.rs` its IN-GAME side); `InGame` owns the live run's canvas and resolves the mode; `Dll` the in-game overlay's release here and its fetch; `Hud` is the view and its `Docks`; `Glance` the panes over the game while Impulse is behind it; `Notes` the notes over the game; `GameCamera` the game's camera, looked for and followed; `WorldPins` the live map's pins in the game's own world.

## Invariants
- Only a changed body program reopens the canvas. Settings travel with the marks. A custom shader can draw only stock chevrons while the next one loads. Never give it the next body's numbers.
- Hotkey, foreground events, activation loss and UI asks are `Ask`s run one at a time by the one `switch` task. Win32 calls that move, show, raise, lower or cloak our window run there (or in `Glance`'s call task), never inside a GPUI update: they run GPUI's callbacks at once.
- The overlay goes over the live game only, never the desktop or another app; a window hidden or minimized before goes back so as it leaves. Without the foreground it leaves again.
- One set of keys in both modes, bound in `Input` as `Scope::Hud`: they act, hidden from other apps, only while the live game is in front or the HUD is up. Inside the game `Input` sends each key to the HUD, hidden from the game but for what the system acts on (Alt, Win and their shortcuts): the DLL's block misses some games' input (Unity 6's raw input buffers). The game keeps the focus.
- `InGame` asks for the canvas off the UI thread; any `Err` falls back to over the game quietly. A generation bumps whenever the canvas drops, so a late answer is dropped. Under Wine the overlay never goes over the game: a canvas refused or not ready 10 s after it came opens the `Unavailable` dialog, which offers OFF for that game.
- `Glance` alone tells the live map to follow the player, and only while a map pane's dock shows, over the game or in the open overlay. Inside, its panes lie in the canvas's frame as the HUD does, never in the window's client area: a game may draw another size than its window. Read as the panes are placed, never per frame.
- A window near a game is placed by `overlay_window::place` alone. `Glance`'s window over the game is made and followed in its call task, and its frame callback holds a `Weak` of it: the window goes with `Glance`, not with GPUI's.
- The map never names the overlay: the `Hud` hands `Maps` the shot (PIN HERE WITH A SHOT) and keeps SHOW ON MAP's `Spot` until `Maps::reveal` takes it.
- A dock's settings write their owners' state (prefs, `LiveMap`, `Hotkeys`' keys), never a copy. Dock layout is one for all games (`docks.json`).
- A closed dock is drawn on for a moment as its last picture (the kit's `genie`): `hold` is not asked for it, and what it showed may go at once. It keeps `full` till it is gone, so one shown again on its way comes back as it left.
- `WorldPins` tells which pins show and how they look, four times a second; the DLL keeps them on their places in each frame, by the camera it reads itself. A part of the atlas that a mark on the screen shows never changes: a full atlas starts over with no marks shown. A shot hides them too (`InGame::veil`), and the next tick brings them back.
- PIN THERE (`world/interaction/aim.rs`) is a mode its key turns on and off. `GameProfile::aim` raises its ring alone: the pins, the wheel and their keys go by the middle of the screen. The DLL draws the ring on the surface and how far it is by itself, counted as the pins' labels are, both no farther than `FARTHEST`: a starry sky may have a depth; `Global::PinPut`, bound only for the mode and hidden from the game by our hook and, a mouse button, by the DLL too, asks the game's depth for the point once, and the pin ends the mode. The pin goes on the map it was aimed by (`LiveMap::ground`) or nowhere: the big board may hold another. Over the game nobody has the depth: `Surface::Unsupported`. A map in the trainer's coordinates takes the point through `Fit::to_game`.
- `GameCamera` is one per game, not per map: a tab's switch never searches anew. It looks for the camera only while someone needs it: pins on a trainer's map once the trainer tells where the player is (a menu has none), or a lease on one of the run's camera trackers (`eye`, `fitted`): a board whose map has no frame yet holds one while closed too, for the camera turns only in play. One found is followed until the run ends, wanted or not. The SDK then searches while the game is in front with the cursor hidden, asks to look around after 10 s of that and gives up after a minute; `GameCamera::find`, the button in the map's pins sidebar, forgets the kept ways and searches at once. Where nothing of ours is inside the game, `InGame::open_world` opens the same world in a window over it (the SDK's own thread): what follows is one code for both.
- The keys of the pin under the crosshair (`world/drawing/focus.rs`) act on that pin or do nothing, never on NEARBY's. The map decides which actions work; hiding a hint never disables its shortcut. A failed write keeps the draft.
- What the pin aimed at or moved tells is `WorldPins::hints`, made with the marks; the bar of keys (`cards/keys.rs`, a pane of `Glance`) draws it and decides nothing. Its dock is `bare`: no toggle, the settings alone tell whether it shows.
- The wheel holds the aimed pin and takes the game's input until key-up. `Hints::can` gives the enabled actions, evenly spaced from the top. Input is in pixels from the layer's corner. Only filled sectors pick, never the hub or gaps (`wheel_layout`).
- `Interaction` owns the draft, PIN THERE and the wheel. The ring can move a draft; neither can share the wheel. `Layer::set_pinning` binds the wheel only with actions on an aimed pin. Hide a modified raw button only with those modifiers. Never rebind on modifier changes: rebinding releases a held key.
- The pins' sidebar shows only what works in the game on it: the overlay tells it (`InGame::works`) as the game runs, else by its mode. A choice that does not work there stays kept, for the settings are of all games.
- `Layer::peek` clears the HUD away but for the pins' settings; the pins stand meanwhile, none aimed at.
- How a pin looks is data (`map/markers/world/design.rs`: a `Design` by `Style`, its name in `pins/style.rs`), and one drawing (`Images::world_pin`) serves the game and the settings' examples: nothing asks for a style by its name, only where its label goes (`LabelAt`). `crowd` joins pins by their way from the camera, never by the picture, so a turn regroups nothing. At the crosshair the pins of one way part, grouping on or off: a catalog gives several the same place. How far they part is in a mark's anchor, and `Shown::at` stays the place.
- A 3D model (`Settings::solid`) is an addition to the flat pin, never in place of it: one stands under all the pins of a place, and the flat ones hang over it in the style chosen, lifted so that nothing of them lies on it. One with the icon on itself (`Solid::has_icon`) has just the count and the label over it. Far pins have no model with `Settings::dynamic` on, but for the tracked one; the one moved and all in a game whose overlay shows no bodies (`Scene::bodies`) have none either. `Drawing` filters the setting once and all after it goes by that. What stands never depends on the aim: a body is aimed at otherwise than a dot, and the two would take turns.
- What stands behind a wall fades in the DLL, by `Shown::slack` alone. The tracked pin, the one aimed at and one whose height the map does not tell have none. With it on, the depth's hooks are in the game while pins show, not from the first PIN THERE on.
- `WorldPins::tick` shares one camera sample with `client::camera::Menu`. Only in games played with the cursor hidden, a visible cursor or mouse that no longer turns the camera suggests a menu. A recognised visible cursor hides pins until it goes, even over animation. Pause detection during the HUD, wheel, PIN THERE or an edit. Unsure means play.
- The native roster owns each dock’s `Behaviour`. An interactive plugin dock stays out of `Glance`; its qualified id keeps its layout across updates and removal. The HUD reserves room for STOP.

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
- Under Wine nothing is cloaked, a window is made clear instead. A window manager may raise Impulse's own over the game and give it the click, or the focus as it turns fullscreen: inside, it is `passive` there. The cards' window lies left of every screen: a fullscreen game ends KWin's compositing on X11, and what was clear shows.

## Decisions
- IN-GAME by default, the first run's tile ticked: the first start says what is downloaded, and nothing is before its Finish. Unticked is OFF.
- Over the game the HUD takes the focus and covers the game's frame, as inside; inside, the main window sits cloaked and never activated behind the game, mirrored into layer 0: one HUD, two ways in. Meanwhile previews show Impulse's icon: the window's picture is the HUD's. Stop mirroring before reveal.
- All passive cards are drawn by one window off the screen, and go into the canvas or a window over the game as whole textures: beside a busy game popups of their own got half the pictures and held the UI thread. Under Wine only into the canvas.
- No brackets on a HUD card: themes differ in rounding.
- A game whose clicks pass the DLL's block keeps OVER THE GAME.
- The notes never show while the overlay is up, and all go as it comes up or the run ends.
- A mod's note comes from `RunEvent`, not `TrainerEvent::Set`: that also tells a batch (the mods put back, a reset, a collection) and a refused value going back.
- Under the game the window draws nothing (`Window::set_cover`), as nobody sees it: Alt+Tab shows its last frame until the game leaves the front.
