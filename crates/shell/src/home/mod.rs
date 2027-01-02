//! A plugin's home in place of the library and the game page. What no plugin can take from it is Impulse's own: the bar
//! with STOP and the way to the desktop, B held for the same, and the foot that says what each button does.

mod frame;
mod hands;

use client::library::GameId;
use gpui_kit::{
    App, Context, Div, Entity, EventEmitter, FocusHandle, KeyDownEvent, Render, SharedString, Subscription, Task, Window, div, prelude::*,
};
use model::panels::Pad;
use tweak_ui::{
    far,
    widgets::{Dialogs, Reach, Side},
};

use crate::{
    drop::Covered,
    library::{GameChosen, Library},
    overlay::Layer,
    panels::Panel,
    run::{RunEvent, Runs},
    ui::{Credit, Run, redraw_on},
};
use frame::caps;
use hands::Hands;

#[derive(Clone, PartialEq)]
pub struct Shown {
    /// The plugin's contribution it is.
    pub id: String,
    pub title: SharedString,
    pub credit: Credit,
    pub panel: Entity<Panel>,
}

/// The user went to the desktop: what the home still waits for is of no use.
pub struct Left(pub String);

/// What the buttons are named by: what was pressed last.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Hand {
    Keys,
    Pad,
}

pub struct Home {
    runs: Entity<Runs>,
    layer: Entity<Layer>,
    settings: Run,
    covered: Covered,
    shown: Option<Shown>,
    /// The home left for the desktop.
    left: Option<String>,
    /// A game opened from elsewhere led to the desktop: Escape goes back.
    returns: bool,
    /// What the home itself asked to open is no way out of it.
    asked: Option<GameId>,
    hand: Hand,
    /// A key made for a controller's button is no sign of the keyboard.
    acting: bool,
    hold: Option<Task<()>>,
    /// The bar's controls, above what the plugin draws.
    bar: Reach,
    stops: [FocusHandle; 3],
    focus: FocusHandle,
    hands: Option<Hands>,
    _events: Vec<Subscription>,
}

impl EventEmitter<Left> for Home {}

impl Home {
    pub fn new(
        library: Entity<Library>,
        runs: Entity<Runs>,
        layer: Entity<Layer>,
        settings: Run,
        covered: Covered,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        redraw_on(&[&library, &runs], cx);
        let mut events = vec![
            cx.subscribe(&library, |home, library, _: &GameChosen, cx| {
                let own = home.is_far(cx) && home.asked.is_some() && home.asked.as_ref() == library.read(cx).open_id();
                if home.up(cx).is_some() && !own && !home.layer.read(cx).is_over() {
                    home.leave(cx);
                    home.returns = true;
                }
            }),
            cx.subscribe_in(&runs, window, |home, _, event: &RunEvent, window, cx| {
                if event.changes_state() {
                    home.listen(window, cx);
                }
                if matches!(event, RunEvent::Ended) {
                    home.focus(window, cx);
                }
            }),
            cx.observe_in(&layer, window, |home, _, window, cx| home.listen(window, cx)),
            cx.observe_window_activation(window, |home, window, cx| home.listen(window, cx)),
            // What had it left the screen, as a button of an empty library does: `Root` takes it first.
            cx.on_focus_lost(window, Self::focus),
        ];
        events.extend(Dialogs::of(window, cx).map(|dialogs| dialogs.observe(window, cx, Self::focus)));
        Self {
            runs,
            layer,
            settings,
            covered,
            shown: None,
            left: None,
            returns: false,
            asked: None,
            hand: Hand::Keys,
            acting: false,
            hold: None,
            bar: Reach::default(),
            stops: std::array::from_fn(|_| cx.focus_handle()),
            focus: cx.focus_handle(),
            hands: None,
            _events: events,
        }
    }

    pub fn set(&mut self, shown: Option<Shown>, window: &mut Window, cx: &mut Context<Self>) {
        if self.shown != shown {
            self.shown = shown;
            self.name_bumpers(cx);
            self.focus(window, cx);
            self.listen(window, cx);
            cx.notify();
        }
    }

    /// The way to the home there is: its name and the plugin it is from.
    pub fn entry(&self) -> Option<(SharedString, &Credit)> {
        self.shown.as_ref().map(|shown| (shown.title.clone(), &shown.credit))
    }

    /// The home on the page now. One that leaves Impulse's own bars as they are has no STOP over it, so it gives way to a run.
    pub fn up(&self, cx: &App) -> Option<&Entity<Panel>> {
        let shown = self.shown.as_ref().filter(|shown| self.left.as_ref() != Some(&shown.id))?;
        (shown.panel.read(cx).is_large() || !self.runs.read(cx).is_active()).then_some(&shown.panel)
    }

    /// It takes the whole window, in sizes for one who sits across the room.
    pub fn is_far(&self, cx: &App) -> bool {
        self.up(cx).is_some_and(|panel| panel.read(cx).is_large())
    }

    pub fn asks(&mut self, game: GameId) {
        self.asked = Some(game);
    }

    /// To the desktop under it.
    pub fn leave(&mut self, cx: &mut Context<Self>) {
        let Some(shown) = self.shown.as_ref().filter(|_| self.up(cx).is_some()) else { return };
        self.left = Some(shown.id.clone());
        (self.hands, self.hold) = (None, None);
        cx.emit(Left(shown.id.clone()));
        cx.notify();
    }

    pub fn toggle(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.returns = false;
        if self.up(cx).is_some() {
            self.leave(cx);
        } else {
            self.left = None;
            self.focus(window, cx);
            self.listen(window, cx);
            cx.notify();
        }
    }

    /// One step back: in the home, from it to the desktop, or to the home a game led away from.
    pub fn escape(&mut self, window: &mut Window, cx: &mut Context<Self>) -> bool {
        match self.up(cx).cloned() {
            Some(panel) => {
                if !panel.update(cx, |panel, cx| panel.back(cx)) {
                    self.toggle(window, cx);
                }
                true
            }
            None if self.returns && self.shown.is_some() => {
                self.toggle(window, cx);
                true
            }
            None => false,
        }
    }

    /// After this update: the page says what covers it, and it may be the one that asks.
    fn focus(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        cx.defer_in(window, |home, window, cx| {
            if !(home.covered)(window, cx) {
                home.focus_panel(window, cx);
            }
        });
    }

    fn focus_panel(&self, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(panel) = self.up(cx).cloned() {
            panel.update(cx, |panel, cx| panel.focus(window, cx));
        }
    }

    fn name_bumpers(&self, cx: &mut Context<Self>) {
        let (Some(shown), Ok(caps)) = (&self.shown, caps(self.hand, Pad::Bumpers, cx).try_into()) else { return };
        shown.panel.update(cx, |panel, cx| panel.set_bumpers(caps, cx));
    }

    fn by(&mut self, hand: Hand, cx: &mut Context<Self>) {
        if self.hand != hand && !self.acting {
            self.hand = hand;
            self.name_bumpers(cx);
            cx.notify();
        }
    }

    fn keys(&mut self, event: &KeyDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        self.by(Hand::Keys, cx);
        let Some(panel) = self.up(cx).cloned() else { return };
        let (keys, typing) = (&event.keystroke, panel.read(cx).is_typing(window, cx));
        let held = &keys.modifiers;
        let (plain, one) = (!held.modified(), held.number_of_modifiers() == 1);
        let used = match keys.key.as_str() {
            "enter" if one && held.control => self.press(Pad::X, false, cx),
            "enter" if one && held.shift => self.press(Pad::Y, false, cx),
            "q" | "e" if plain && !typing => self.press(Pad::Bumpers, keys.key == "q", cx),
            // What the plugin draws had no use for it.
            "up" if plain => self.bar.go(Side::Top, window, cx),
            "left" if plain => self.bar.go(Side::Left, window, cx),
            "right" if plain => self.bar.go(Side::Right, window, cx),
            "down" if plain => {
                self.focus_panel(window, cx);
                true
            }
            _ => false,
        };
        if used {
            cx.stop_propagation();
        }
    }

    fn within(&self, body: Div, cx: &mut Context<Self>) -> Div {
        body.size_full().track_focus(&self.focus).on_key_down(cx.listener(Self::keys))
    }

    fn press(&self, pad: Pad, back: bool, cx: &mut Context<Self>) -> bool {
        self.up(cx).cloned().is_some_and(|panel| panel.update(cx, |panel, cx| panel.pad(pad, back, cx)))
    }
}

impl Render for Home {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        self.bar.clear();
        let Some(panel) = self.up(cx).cloned() else { return div().into_any_element() };
        if !panel.read(cx).is_large() {
            return self.within(div().child(panel), cx).into_any_element();
        }
        let frame = far(|| self.frame(panel, window, cx));
        self.within(div().child(frame), cx).into_any_element()
    }
}
