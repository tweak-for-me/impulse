//! The overlay's window: the hotkey turns Impulse's window into a transparent layer over the game in
//! front, over its frame and with the input, and back into the window behind the game. Leaving the
//! game for another window turns it back too, and the game in front again brings the overlay back. Where the
//! live game's canvas can draw (IN-GAME), the layer goes inside the game's frame instead (`inside`). It also
//! tells `Glance` whether the live game is in front, and binds the overlay's keys in `Input`.

mod camera;
mod caps;
mod cards;
mod dll;
mod docks;
mod glance;
mod hud;
mod in_game;
mod layout;
mod over;
mod settings;
mod shot;
mod switch;
mod unavailable;
mod warning;
mod wheel_layout;
mod world;

use std::sync::Arc;

use blocking::unblock;
use client::bindings::{Global, Pinning};
use foreground::{Away, Watch};
use futures::{StreamExt, channel::mpsc};
use gpui_kit::{App, AppContext as _, Context, Entity, EventEmitter, Task, WeakEntity, Window};
use model::{Key, Modifiers};
use overlay_window::{HWND, place};

use crate::{
    hotkeys::{GlobalsChanged, Hotkeys},
    input::{self, Action, Bound, Input, Scope},
    run::{GameEvent, Runs},
    settings::Settings,
};
pub use caps::{overlay_hotkey, pin_caps};
pub use dll::{Dll, DllEvent};
pub use hud::{Entered, Hud, Slices, bind_keys};
pub use in_game::{InGame, modes};
use in_game::{InGameEvent, WHEEL_LAYER};
use over::{fullscreen, inside, see_through, update_layer};
pub use settings::OverlaySettings;
use switch::{Ask, switch};
use unavailable::Unavailable;

#[derive(Clone, Copy, PartialEq)]
enum Mode {
    /// `armed`: the game the overlay was left for another window; it comes back with the game.
    Window { armed: Option<HWND> },
    /// Over `game`, with the input, or `inside` its frame; `away`: how the window was before, put back on the way out.
    Over { game: HWND, inside: bool, away: Away },
}

struct Pressed(Global);
/// The key that holds the wheel open went up. `acts`: in the game, not on the way out of it.
struct LetGo {
    acts: bool,
}

/// The live game as the HUD sees it; emitted on change.
#[derive(Clone, Copy, PartialEq)]
pub(super) enum Playing {
    Idle,
    /// The game runs behind another window, or under the overlay.
    Away,
    /// The game's window is in front.
    Front(HWND),
}

pub(super) struct Layer {
    mode: Mode,
    playing: Playing,
    /// `Hotkeys`' app keys, read again as they change.
    keys: Vec<(Global, Key)>,
    // Up with the pins' settings alone: the pins stand in the game behind them.
    peeking: bool,
    pinning: Pinning,
    // The pins' wheel is open and has the mouse.
    wheel: bool,
    held: Modifiers,
    fast: u8,
    asks: mpsc::UnboundedSender<Ask>,
    hwnd: Option<HWND>,
    watch: Option<Watch>,
    input: Entity<Input>,
    // Inside and ready for keys: set once the layer takes input in the game, cleared first on the way out.
    typing: bool,
    // The game in front was in exclusive fullscreen when the overlay went over it.
    exclusive: bool,
    // Under Wine: the overlay was asked for before the canvas was ready; it enters once it is.
    waiting: bool,
    runs: WeakEntity<Runs>,
    in_game: Entity<InGame>,
    unavailable: Entity<Unavailable>,
    _switches: Task<()>,
    _typing: Task<()>,
}

impl Layer {
    pub fn new(
        hotkeys: &Entity<Hotkeys>,
        runs: &Entity<Runs>,
        settings: &Entity<Settings>,
        input: Entity<Input>,
        in_game: Entity<InGame>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let (asks, asked) = mpsc::unbounded();
        let hwnd = crate::hwnd(window);
        if let Some(hwnd) = hwnd {
            Self::hide_from_capture(hwnd, settings, cx);
            Self::watch_foreground(asks.clone(), cx);
        }
        let keys = Self::keys_of(hotkeys.read(cx));
        cx.subscribe(hotkeys, |layer, hotkeys, _: &GlobalsChanged, cx| {
            layer.keys = Self::keys_of(hotkeys.read(cx));
            // Bound anew, a held key would do what is picked.
            cx.emit(LetGo { acts: false });
            layer.bind_keys(cx);
            cx.notify();
        })
        .detach();
        if let Some(mut held) = input.update(cx, |input, _| input.held_modifiers()) {
            cx.spawn(async move |layer, cx| {
                while let Some(held) = held.next().await {
                    if layer.update(cx, |layer, cx| layer.set_modifiers(held, cx)).is_err() {
                        break;
                    }
                }
            })
            .detach();
        }
        let keyed = input.update(cx, |input, _| input.typed_keys());
        let typing = cx.spawn_in(window, async move |layer, cx| {
            if let Some(keyed) = keyed {
                let _ = inside::type_keys(layer, keyed, cx).await;
            }
        });
        cx.observe_window_activation(window, |layer, window, _| layer.activation_changed(window)).detach();
        cx.subscribe(&in_game, |layer, _, event: &InGameEvent, cx| {
            if matches!(event, InGameEvent::Off) {
                layer.off_changed(cx);
            } else if matches!(event, InGameEvent::Canvas(model::CanvasEvent::Ready)) {
                layer.sync_button(cx);
            }
            layer.in_game_event(*event)
        })
        .detach();
        cx.subscribe(runs, |layer, _, event: &GameEvent, _| layer.game_event(event)).detach();
        let switches = cx.spawn_in(window, async move |layer, cx| {
            if let Some(hwnd) = hwnd {
                let _ = switch(layer, hwnd, asked, cx).await;
            }
        });
        let layer = Self {
            mode: Mode::Window { armed: None },
            playing: Playing::Idle,
            keys,
            peeking: false,
            pinning: Pinning::default(),
            wheel: false,
            held: Modifiers::default(),
            fast: 0,
            asks,
            hwnd,
            watch: None,
            input,
            typing: false,
            exclusive: false,
            waiting: false,
            runs: runs.downgrade(),
            unavailable: cx.new(|_| Unavailable::new(in_game.clone())),
            in_game,
            _switches: switches,
            _typing: typing,
        };
        layer.bind_keys(cx);
        layer
    }

    /// Keeps the window out of screen captures while the settings say so.
    fn hide_from_capture(hwnd: HWND, settings: &Entity<Settings>, cx: &mut Context<Self>) {
        let mut hidden = false;
        let mut apply = move |settings: &Settings| {
            let hide = settings.prefs().hide_from_capture;
            if hide != hidden {
                place::hide_from_capture(hwnd, hide);
                hidden = hide;
            }
        };
        apply(settings.read(cx));
        cx.observe(settings, move |_, settings, cx| apply(settings.read(cx))).detach();
    }

    fn watch_foreground(asks: mpsc::UnboundedSender<Ask>, cx: &mut Context<Self>) {
        let changed = move || {
            let _ = asks.unbounded_send(Ask::Foreground);
        };
        cx.spawn(async move |layer, cx| match unblock(move || Watch::start(changed)).await {
            Ok(watch) => {
                let _ = layer.update(cx, |layer, _| {
                    layer.watch = Some(watch);
                    layer.ask(Ask::Recheck);
                });
            }
            Err(e) => log::warn!("overlay: {e}"),
        })
        .detach();
    }

    /// A foreground event can be missed; the overlay losing the input is one too. Inside, the window is only held
    /// active (`inside::enter`): `switch` asks the system.
    fn activation_changed(&self, window: &Window) {
        match (self.is_inside(), window.is_window_active()) {
            (true, true) => self.ask(Ask::Shown),
            (false, false) if self.is_over() => self.ask(Ask::Foreground),
            _ => {}
        }
    }

    /// OFF for the live game: its keys go to the game, and an overlay up leaves.
    fn off_changed(&mut self, cx: &mut Context<Self>) {
        self.bind_keys(cx);
        // The game gone: `Ask::Left` leaves without the game's window getting the input.
        if self.is_over() && self.live(cx).is_some() {
            self.leave();
        }
        cx.notify();
    }

    fn game_event(&mut self, event: &GameEvent) {
        match event {
            GameEvent::Live => self.ask(Ask::Recheck),
            GameEvent::Left => {
                // A wait for the canvas is its run's: the next run's canvas must not open the overlay unasked.
                self.waiting = false;
                self.ask(Ask::Left);
            }
        }
    }

    fn ask(&self, ask: Ask) {
        let _ = self.asks.unbounded_send(ask);
    }

    /// The process of the game a trainer is live in.
    fn live(&self, cx: &App) -> Option<u32> {
        self.runs.upgrade()?.read(cx).pid()
    }

    pub fn is_over(&self) -> bool {
        matches!(self.mode, Mode::Over { .. })
    }

    pub fn peeking(&self) -> bool {
        self.peeking
    }

    /// Clears the overlay away but for the pins' settings, until it leaves or `on` is false.
    pub fn peek(&mut self, on: bool, cx: &mut Context<Self>) {
        self.peeking = on && self.is_over();
        cx.notify();
    }

    /// The game's window is in front, the overlay not over it.
    pub fn in_front(&self) -> bool {
        matches!(self.playing, Playing::Front(_))
    }

    /// The game is in front and nothing of ours has taken the mouse from it.
    pub fn game_has_mouse(&self) -> bool {
        self.in_front() && !self.is_over() && !self.pinning.aiming && !self.pinning.editing && !self.wheel
    }

    /// Over the live game, in front or brought forward; back if over it.
    pub fn toggle(&self) {
        self.ask(Ask::Toggle);
    }

    pub fn leave(&self) {
        self.ask(Ask::Leave);
    }

    /// Over the live game, as `toggle`, but never back: a toggle asked meanwhile is not undone.
    pub fn enter(&self) {
        self.ask(Ask::Enter);
    }

    /// As `global`'s key: a click that does what it does.
    pub fn press(&self, global: Global) {
        self.ask(Ask::Extra(global));
    }

    /// The live game's overlay is OFF.
    pub fn off(&self, cx: &App) -> bool {
        self.in_game.read(cx).off()
    }

    pub fn hotkey(&self) -> Option<Key> {
        self.key(Global::Overlay).or(Global::Overlay.default_key())
    }

    /// The game in front was in exclusive fullscreen as the overlay went over it: the layer may not show over it.
    pub fn exclusive(&self) -> bool {
        self.exclusive
    }

    pub fn key(&self, global: Global) -> Option<Key> {
        self.keys.iter().find(|(bound, _)| *bound == global).map(|&(_, key)| key)
    }

    fn keys_of(hotkeys: &Hotkeys) -> Vec<(Global, Key)> {
        Global::ALL.into_iter().filter_map(|global| Some((global, hotkeys.global(global)?))).collect()
    }

    /// The overlay's and the extras' keys act while the live game is in front or the HUD is up, and only then are
    /// they taken from the other apps.
    fn bind_keys(&self, cx: &mut Context<Self>) {
        self.sync_button(cx);
        if self.in_game.read(cx).off() {
            return self.input.update(cx, |input, cx| input.bind_overlay(Vec::new(), cx));
        }
        let send = |ask| -> Action {
            let asks = self.asks.clone();
            Arc::new(move || {
                let _ = asks.unbounded_send(ask);
            })
        };
        let mut bound = Vec::new();
        for &(global, key) in &self.keys {
            if !global.active(self.pinning) {
                continue;
            }
            let (press, release) = match global {
                Global::Overlay => (Ask::Toggle, None),
                Global::PinFast => (Ask::Speed(true), Some(send(Ask::Speed(false)))),
                Global::PinWheel => (Ask::Extra(global), Some(send(Ask::LetGo))),
                _ => (Ask::Extra(global), None),
            };
            let action = send(press);
            bound.extend(global.triggers(key).map(|trigger| Bound {
                trigger,
                scope: Scope::Hud,
                hide: false,
                action: action.clone(),
                release: release.clone(),
            }));
        }
        self.input.update(cx, |input, cx| input.bind_overlay(bound, cx));
    }

    fn sync_button(&self, cx: &App) {
        let game = self.in_game.read(cx);
        let Some(layers) = game.layers() else { return };
        let button = [Global::PinPut, Global::PinWheel]
            .into_iter()
            .filter(|global| !game.off() && global.active(self.pinning))
            .find_map(|global| hidden_button(self.key(global)?, self.held));
        layers.hide_button(button.unwrap_or(0));
    }

    fn set_modifiers(&mut self, held: Modifiers, cx: &mut Context<Self>) {
        self.held = held;
        cx.emit(held);
        // Rebinding would release a held wheel key.
        if self.pinning.wheel || self.pinning.aiming {
            self.sync_button(cx);
        }
    }

    fn set_pinning(&mut self, pinning: Pinning, cx: &mut Context<Self>) -> Pinning {
        let previous = std::mem::replace(&mut self.pinning, pinning);
        if previous.editing != pinning.editing {
            self.fast = 0;
        }
        if previous != pinning {
            self.bind_keys(cx);
        }
        previous
    }

    /// The pins' wheel takes the mouse from the game or gives it back. Not in `Pinning`: keys bound anew would let its held key go.
    fn take_mouse(&mut self, take: bool, cx: &App) -> bool {
        let layers = self.in_game.read(cx).layers();
        self.wheel = take && layers.is_some();
        let Some(layers) = layers else { return false };
        layers.interact(WHEEL_LAYER, take);
        if !self.is_inside() {
            layers.block(take);
        }
        true
    }

    fn set(&mut self, mode: Mode, cx: &mut Context<Self>) {
        self.mode = mode;
        self.peeking = false;
        self.publish(cx);
        cx.notify();
    }

    /// Tells `Input` the overlay as the keys see it.
    fn publish(&self, cx: &mut Context<Self>) {
        let hud = match self.mode {
            Mode::Window { .. } => input::Hud::Off,
            Mode::Over { inside: true, .. } if self.typing => input::Hud::Inside,
            Mode::Over { .. } => input::Hud::Over,
        };
        self.input.update(cx, |input, cx| input.set_hud(hud, cx));
    }

    /// `set` with the window's look: over a game it is transparent and frameless.
    fn turn(&mut self, mode: Mode, window: &mut Window, cx: &mut Context<Self>) {
        let over = matches!(mode, Mode::Over { .. });
        log::debug!(
            "overlay: {}",
            match mode {
                Mode::Over { inside: true, .. } => "opens inside the game",
                Mode::Over { .. } => "opens over the game",
                Mode::Window { .. } => "closes",
            }
        );
        self.set(mode, cx);
        see_through(over, window, cx);
        // Set, not toggled: a blind toggle inverts a window that is already there.
        if window.is_fullscreen() != over {
            window.toggle_fullscreen();
        }
    }

    fn seen(&mut self, front: Option<HWND>, window: &Window, cx: &mut Context<Self>) {
        let playing = match self.live(cx) {
            None => Playing::Idle,
            // Without the foreground hook the HUD would stay over whatever comes in front next.
            Some(pid) => match front {
                Some(front) if self.watch.is_some() && !self.is_over() && foreground::owner(front) == pid => Playing::Front(front),
                _ => Playing::Away,
            },
        };
        if playing != self.playing {
            self.playing = playing;
            // Under the game nothing is drawn.
            window.set_cover(match playing {
                Playing::Front(game) => Some(game.0 as isize),
                Playing::Idle | Playing::Away => None,
            });
            cx.emit(playing);
        }
    }
}

impl EventEmitter<Playing> for Layer {}
impl EventEmitter<Pressed> for Layer {}
impl EventEmitter<LetGo> for Layer {}
impl EventEmitter<Modifiers> for Layer {}

fn hidden_button(key: Key, held: Modifiers) -> Option<u8> {
    let (modifiers, bare) = key.parts();
    if modifiers != Modifiers::default() && modifiers != held {
        return None;
    }
    // The raw input mask cannot wait for other keys to complete a shortcut.
    let mut keys = bare.vks();
    let vk = keys.next()?;
    (model::mouse::BUTTONS.contains(&vk) && keys.next().is_none()).then_some(vk)
}

#[test]
fn raw_buttons_follow_the_same_modifiers_as_the_hook() {
    use model::mouse::MBUTTON;

    let none = Modifiers::default();
    let ctrl = Modifiers { control: true, ..none };
    let both = Modifiers { shift: true, ..ctrl };
    let hidden = |mods| [none, ctrl, both].map(|held| hidden_button(Key::new(mods, MBUTTON), held));
    assert_eq!(hidden(ctrl), [None, Some(MBUTTON), None]);
    assert_eq!(hidden(none), [Some(MBUTTON); 3]);
    assert_eq!(hidden_button(Key::new(ctrl, b'G'), ctrl), None);
    for vks in [&[0x11, 0x58, 5][..], &[0x11, 5, 0x58], &[0x11, 0x0A]] {
        let key = Key::from_chord(model::Chord::from_vks(vks).unwrap()).unwrap();
        assert_eq!(hidden_button(key, ctrl), None);
    }
}
