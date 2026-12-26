//! The overlay's window: the hotkey turns Impulse's window into a transparent layer over the game in
//! front, over its frame and with the input, and back into the window behind the game. Leaving the
//! game for another window turns it back too, and the game in front again brings the overlay back. Where the
//! live game's canvas can draw (IN-GAME), the layer goes inside the game's frame instead (`inside`). It also
//! tells `Glance` whether the live game is in front, and binds the overlay's keys in `Input`.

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

use std::{iter, sync::Arc};

use blocking::unblock;
use client::bindings::Global;
use foreground::{Away, Watch};
use futures::channel::mpsc;
use gpui_kit::{App, AppContext as _, Context, Entity, EventEmitter, Task, WeakEntity, Window};
use model::{Key, Trigger};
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
use in_game::InGameEvent;
pub use in_game::{InGame, modes};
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
            layer.bind_keys(cx);
            cx.notify();
        })
        .detach();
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

    /// The game's window is in front, the overlay not over it.
    pub fn in_front(&self) -> bool {
        matches!(self.playing, Playing::Front(_))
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

    pub fn hotkey(&self) -> Key {
        self.key(Global::Overlay).unwrap_or(Global::Overlay.default_key())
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
        if self.in_game.read(cx).off() {
            return self.input.update(cx, |input, cx| input.bind_overlay(Vec::new(), cx));
        }
        let extras = self.keys.iter().filter(|(global, _)| !global.required()).map(|&(global, key)| (key, Ask::Extra(global)));
        let bound = iter::once((self.hotkey(), Ask::Toggle)).chain(extras).map(|(key, ask)| {
            let asks = self.asks.clone();
            let press: Action = Arc::new(move || {
                let _ = asks.unbounded_send(ask);
            });
            Bound { trigger: Trigger::Key(key), scope: Scope::Hud, hide: false, action: press, release: None }
        });
        let bound = bound.collect();
        self.input.update(cx, |input, cx| input.bind_overlay(bound, cx));
    }

    fn set(&mut self, mode: Mode, cx: &mut Context<Self>) {
        self.mode = mode;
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
