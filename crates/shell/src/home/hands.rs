//! A controller's buttons: what the home knows of itself, and for all else the key that does the same, so a dialog of
//! Impulse's answers to them too.

use futures::{StreamExt, channel::mpsc};
use gamepad::{Button, Event, Watch};
use gpui_kit::{App, Context, InputEvent, KeyDownEvent, KeyUpEvent, Keystroke, Task, Window};
use model::panels::Pad;
use tweak_ui::widgets::HOLD;

use super::{Hand, Home};

pub(super) struct Hands {
    _watch: Watch,
    _heard: Task<()>,
}

impl Hands {
    fn start(window: &Window, cx: &mut Context<Home>) -> Option<Self> {
        let (tell, mut told) = mpsc::unbounded();
        let watch = Watch::start(move |event| _ = tell.unbounded_send(event));
        let watch = watch.inspect_err(|e| log::warn!("no controller is heard: {e}")).ok()?;
        let heard = cx.spawn_in(window, async move |home, cx| {
            while let Some(event) = told.next().await {
                if home.update_in(cx, |home, window, cx| home.felt(event, window, cx)).is_err() {
                    break;
                }
            }
        });
        Some(Self { _watch: watch, _heard: heard })
    }
}

impl Home {
    /// Only for the home of a window in front: in the game the controller is the game's.
    pub(super) fn listen(&mut self, window: &Window, cx: &mut Context<Self>) {
        let wanted = window.is_window_active() && self.up(cx).is_some() && !self.layer.read(cx).is_over();
        if wanted != self.hands.is_some() {
            self.hands = if wanted { Hands::start(window, cx) } else { None };
            self.hold = None;
        }
    }

    fn felt(&mut self, event: Event, window: &mut Window, cx: &mut Context<Self>) {
        let button = match event {
            Event::Pressed(button) | Event::Repeated(button) => button,
            Event::Released(Button::B) => {
                // Let go before its time it is a step back.
                if self.hold.take().is_some() {
                    self.escape(window, cx);
                    cx.notify();
                }
                return;
            }
            Event::Released(_) => return,
        };
        self.by(Hand::Pad, cx);
        let covered = (self.covered)(window, cx);
        match button {
            Button::Up => self.key("up", covered.then_some("shift-tab"), window, cx),
            Button::Left => self.key("left", covered.then_some("shift-tab"), window, cx),
            Button::Down => self.key("down", covered.then_some("tab"), window, cx),
            Button::Right => self.key("right", covered.then_some("tab"), window, cx),
            Button::A => self.key("enter", None, window, cx),
            Button::B if covered || self.up(cx).is_some_and(|panel| panel.read(cx).is_picking()) => self.key("escape", None, window, cx),
            Button::B => self.hold(window, cx),
            Button::X | Button::Y | Button::Lb | Button::Rb if covered => {}
            Button::X => _ = self.press(Pad::X, false, cx),
            Button::Y => _ = self.press(Pad::Y, false, cx),
            Button::Lb => _ = self.press(Pad::Bumpers, true, cx),
            Button::Rb => _ = self.press(Pad::Bumpers, false, cx),
        }
    }

    fn hold(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.hold = Some(cx.spawn_in(window, async move |home, cx| {
            cx.background_executor().timer(HOLD).await;
            _ = home.update_in(cx, |home, window, cx| {
                home.hold = None;
                home.toggle(window, cx);
            });
        }));
        cx.notify();
    }

    /// `key` as if typed, then `or` if nothing took it. After this update: what answers may be the home itself.
    fn key(&mut self, key: &'static str, or: Option<&'static str>, window: &mut Window, cx: &mut Context<Self>) {
        let home = cx.entity();
        window.defer(cx, move |window, cx| {
            home.update(cx, |home, cx| {
                if !home.focus.contains_focused(window, cx) && !(home.covered)(window, cx) {
                    home.focus_panel(window, cx);
                }
                home.acting = true;
            });
            if !typed(key, window, cx)
                && let Some(or) = or
            {
                typed(or, window, cx);
            }
            home.update(cx, |home, _| home.acting = false);
        });
    }
}

/// Down and up: a control is pressed as the key is let go. Whether something took it.
fn typed(key: &'static str, window: &mut Window, cx: &mut App) -> bool {
    let keystroke = Keystroke::parse(key).expect("a key's name");
    let down = KeyDownEvent { keystroke: keystroke.clone(), is_held: false, prefer_character_input: false };
    let taken = !window.dispatch_event(down.to_platform_input(), cx).propagate;
    window.dispatch_event(KeyUpEvent { keystroke }.to_platform_input(), cx);
    taken
}
