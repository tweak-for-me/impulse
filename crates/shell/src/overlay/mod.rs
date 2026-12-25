//! The overlay's window: the hotkey turns Impulse's window into a transparent layer over the game in
//! front, topmost on its monitor and with the input, and back into the window behind the game. Leaving the
//! game for another window turns it back too, and the game in front again brings the overlay back. Where the
//! live game's canvas can draw (IN-GAME), the layer goes inside the game's frame instead (`inside`). It also
//! tells `Glance` whether the live game is in front, and binds the overlay's keys in `Input`.

mod caps;
mod docks;
mod glance;
mod hud;
mod in_game;
mod inside;
mod layout;
mod notes;
mod over;
mod settings;
mod shot;
mod toast;
mod track;
mod unavailable;
mod warning;
mod wine;

use std::{iter, sync::Arc};

use anyhow::Result;
use blocking::unblock;
pub use caps::{overlay_hotkey, pin_caps};
use futures::{StreamExt, channel::mpsc};
use gpui_kit::{App, AppContext as _, AsyncWindowContext, Context, Entity, EventEmitter, Task, WeakEntity, Window};
pub use hud::{Entered, Hud, bind_keys};
use in_game::InGameEvent;
pub use in_game::{InGame, modes};
use over::{enter, fullscreen, leave, see_through, update_layer};
pub use settings::OverlaySettings;
use topmost::{Away, Watch};
use unavailable::Unavailable;

use client::bindings::Global;
use model::{Key, Trigger};

use crate::{
    hotkeys::{GlobalsChanged, Hotkeys},
    input::{self, Action, Bound, Input, Scope},
    placement::reveal,
    run::{GameEvent, Runs},
    settings::Settings,
};

#[derive(Clone, Copy, PartialEq)]
enum Mode {
    /// `armed`: the game the overlay was left for another window; it comes back with the game.
    Window { armed: Option<isize> },
    /// Over `game`, with the input, or `inside` its frame; `away`: how the window was before, put back on the way out.
    Over { game: isize, inside: bool, away: Away },
}

/// What the window is asked to do; one switch runs at a time, in order.
#[derive(Clone, Copy)]
enum Ask {
    Toggle,
    /// Over the live game; nothing while over it.
    Enter,
    Leave,
    Foreground,
    /// The game went live, or the foreground watch started.
    Recheck,
    /// The game left: an overlay over it or armed for it goes, without the focus going to its window.
    Left,
    Extra(Global),
    /// Inside: Impulse's window was asked for (the taskbar, the tray).
    Shown,
    /// Inside: the game's frame has a new size.
    Refit,
    /// Inside: the canvas is gone.
    Lost,
}

struct Pressed(Global);

/// The live game as the HUD sees it; emitted on change.
#[derive(Clone, Copy, PartialEq)]
pub(super) enum Playing {
    Idle,
    /// The game runs behind another window, or under the overlay.
    Away,
    /// The game's window is in front.
    Front(isize),
}

pub(super) struct Layer {
    mode: Mode,
    playing: Playing,
    /// `Hotkeys`' app keys, read again as they change.
    keys: Vec<(Global, Key)>,
    asks: mpsc::UnboundedSender<Ask>,
    hwnd: Option<isize>,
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
        let mut excluded = settings.read(cx).prefs().hide_from_capture;
        if excluded && let Some(hwnd) = hwnd {
            topmost::exclude_from_capture(hwnd, true);
        }
        cx.observe(settings, move |layer, settings, cx| {
            let hidden = settings.read(cx).prefs().hide_from_capture;
            if hidden != excluded
                && let Some(hwnd) = layer.hwnd
            {
                topmost::exclude_from_capture(hwnd, hidden);
            }
            excluded = hidden;
        })
        .detach();
        let keys = Self::keys_of(hotkeys.read(cx));
        cx.subscribe(hotkeys, |layer, hotkeys, _: &GlobalsChanged, cx| {
            layer.keys = Self::keys_of(hotkeys.read(cx));
            layer.bind_keys(cx);
            cx.notify();
        })
        .detach();
        if hwnd.is_some() {
            let asks = asks.clone();
            cx.spawn(async move |layer, cx| match unblock(move || watch(&asks)).await {
                Ok(watch) => {
                    let _ = layer.update(cx, |layer, _| {
                        layer.watch = Some(watch);
                        let _ = layer.asks.unbounded_send(Ask::Recheck);
                    });
                }
                Err(e) => log::warn!("overlay: {e}"),
            })
            .detach();
        }
        let keyed = input.update(cx, |input, _| input.typed_keys());
        let typing = cx.spawn_in(window, async move |layer, cx| {
            if let Some(keyed) = keyed {
                let _ = inside::type_keys(layer, keyed, cx).await;
            }
        });
        // A foreground event can be missed; the overlay losing the input is one too. Inside, the window is only held
        // active (`inside::enter`): `switch` asks the system.
        cx.observe_window_activation(window, |layer, window, _| {
            let ask = match (layer.is_inside(), window.is_window_active()) {
                (true, true) => Ask::Shown,
                (false, false) if layer.is_over() => Ask::Foreground,
                _ => return,
            };
            let _ = layer.asks.unbounded_send(ask);
        })
        .detach();
        cx.subscribe(&in_game, |layer, _, event: &InGameEvent, cx| {
            // OFF for the live game: its keys go to the game, and an overlay up leaves.
            if matches!(event, InGameEvent::Off) {
                layer.bind_keys(cx);
                // The game gone: `Ask::Left` leaves without the game's window getting the input.
                if layer.is_over() && layer.live(cx).is_some() {
                    layer.leave();
                }
                cx.notify();
            }
            layer.in_game_event(*event)
        })
        .detach();
        cx.subscribe(runs, |layer, _, event: &GameEvent, _| {
            let ask = match event {
                GameEvent::Live => Ask::Recheck,
                // A wait for the canvas is its run's: the next run's canvas must not open the overlay unasked.
                GameEvent::Left => {
                    layer.waiting = false;
                    Ask::Left
                }
            };
            let _ = layer.asks.unbounded_send(ask);
        })
        .detach();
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
        let _ = self.asks.unbounded_send(Ask::Toggle);
    }

    pub fn leave(&self) {
        let _ = self.asks.unbounded_send(Ask::Leave);
    }

    /// Over the live game, as `toggle`, but never back: a toggle asked meanwhile is not undone.
    pub fn enter(&self) {
        let _ = self.asks.unbounded_send(Ask::Enter);
    }

    /// As `global`'s key: a click that does what it does.
    pub fn press(&self, global: Global) {
        let _ = self.asks.unbounded_send(Ask::Extra(global));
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

    fn seen(&mut self, front: Option<isize>, window: &Window, cx: &mut Context<Self>) {
        let playing = match self.live(cx) {
            None => Playing::Idle,
            // Without the foreground hook the HUD would stay over whatever comes in front next.
            Some(pid) => match front {
                Some(front) if self.watch.is_some() && !self.is_over() && topmost::owner(front) == pid => Playing::Front(front),
                _ => Playing::Away,
            },
        };
        if playing != self.playing {
            self.playing = playing;
            // Under the game nothing is drawn.
            window.set_cover(match playing {
                Playing::Front(game) => Some(game),
                Playing::Idle | Playing::Away => None,
            });
            cx.emit(playing);
        }
    }
}

impl EventEmitter<Playing> for Layer {}
impl EventEmitter<Pressed> for Layer {}

fn watch(asks: &mpsc::UnboundedSender<Ask>) -> std::io::Result<Watch> {
    let asks = asks.clone();
    Watch::start(move || {
        let _ = asks.unbounded_send(Ask::Foreground);
    })
}

// Window calls on our own window run GPUI's callbacks at once, so they are made here, between updates.
// The window in front is read here too: a foreground event may be late.
async fn switch(layer: WeakEntity<Layer>, hwnd: isize, mut asked: mpsc::UnboundedReceiver<Ask>, cx: &mut AsyncWindowContext) -> Result<()> {
    while let Some(ask) = asked.next().await {
        let (mode, live, size, off) = layer.read_with(cx, |layer, cx| {
            let in_game = layer.in_game.read(cx);
            (layer.mode, layer.live(cx), in_game.size(), in_game.off())
        })?;
        let front = topmost::foreground();
        // The overlay goes over the live game only, never the desktop or another app.
        let of_live = |window: isize| live.is_some_and(|pid| topmost::owner(window) == pid);
        match (mode, ask) {
            (_, Ask::Extra(slot)) => layer.update(cx, |_, cx| cx.emit(Pressed(slot)))?,
            // OFF: no ask brings the overlay, the tray's neither.
            (Mode::Window { .. }, Ask::Toggle | Ask::Enter) if off => {}
            (Mode::Window { armed }, Ask::Toggle | Ask::Enter) => {
                let in_front = front.filter(|&front| of_live(front));
                let armed = armed.filter(|&game| topmost::is_window(game) && of_live(game));
                if let Some(game) = in_front.or(armed).or_else(|| live.and_then(topmost::window_of)) {
                    // From Impulse or the tray: the game comes forward under the layer.
                    if in_front.is_none() {
                        topmost::give_back(game);
                    }
                    enter(&layer, hwnd, game, size, cx).await?;
                }
            }
            // A loss asked before an earlier leave finds another mode and is dropped.
            (Mode::Over { game, inside: true, away }, Ask::Toggle | Ask::Leave | Ask::Lost | Ask::Left) => {
                inside::leave(&layer, hwnd, game, Some(away), cx).await?
            }
            // A focus taken by our own calls is no ask.
            (Mode::Over { game, inside: true, .. }, Ask::Shown) if front == Some(hwnd) => {
                inside::leave(&layer, hwnd, game, None, cx).await?
            }
            (Mode::Over { game, inside: true, .. }, Ask::Refit) => inside::fit(hwnd, game, size),
            (Mode::Over { game, inside: false, away }, Ask::Toggle | Ask::Leave) => {
                leave(&layer, hwnd, of_live(game).then_some(game), None, away, cx).await?
            }
            (Mode::Over { inside: false, away, .. }, Ask::Left) => leave(&layer, hwnd, None, None, away, cx).await?,
            (Mode::Window { armed: Some(_) }, Ask::Left) => layer.update(cx, |layer, cx| layer.set(Mode::Window { armed: None }, cx))?,
            (Mode::Over { game, inside: false, away }, Ask::Foreground) => match front.filter(|&front| front != hwnd) {
                // Alt-Tab to the game itself: back to it, as with the hotkey.
                Some(_) if !of_live(game) => leave(&layer, hwnd, None, None, away, cx).await?,
                Some(front) if front == game => leave(&layer, hwnd, Some(game), None, away, cx).await?,
                Some(front) => leave(&layer, hwnd, Some(front), Some(game), away, cx).await?,
                None => {}
            },
            (Mode::Window { armed: Some(game) }, Ask::Foreground) => {
                if !topmost::is_window(game) || !of_live(game) {
                    layer.update(cx, |layer, cx| layer.set(Mode::Window { armed: None }, cx))?;
                } else if front == Some(game) {
                    enter(&layer, hwnd, game, size, cx).await?;
                }
            }
            _ => {}
        }
        let front = topmost::foreground();
        update_layer(&layer, cx, |layer, window, cx| layer.seen(front, window, cx))?;
    }
    Ok(())
}
