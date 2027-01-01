pub(super) mod aim;
mod edit;
mod hints;
mod wheel;

use std::mem;

use client::{
    bindings::{Global, Pinning},
    map::Place,
};
use gpui_kit::{Context, Task};

use super::{Coordinates, WorldPins};
use crate::ui::key;
use edit::{Change, Draft};
pub(in crate::overlay) use hints::Hints;
pub(super) use wheel::Wheel;

pub(super) enum Display {
    Unavailable,
    Hidden,
    Visible(Option<Focus>),
}

#[derive(Default)]
enum Mode {
    #[default]
    Idle,
    Wheel(Wheel),
    Moving(Draft),
    Aiming {
        draft: Option<Draft>,
        _request: Task<()>,
    },
}

pub(super) struct Focus {
    pub place: Place,
    pub at: [f64; 3],
    pub hints: Hints,
}

#[derive(Default)]
pub(super) struct Interaction {
    mode: Mode,
    focus: Option<Focus>,
}

impl Interaction {
    pub fn idle(&self) -> bool {
        matches!(self.mode, Mode::Idle)
    }

    pub fn focused(&self) -> Option<&Place> {
        Some(&self.focus.as_ref()?.place)
    }

    pub fn hints(&self) -> Option<&Hints> {
        Some(&self.focus.as_ref()?.hints)
    }

    pub fn wheel(&self) -> Option<&Wheel> {
        if let Mode::Wheel(wheel) = &self.mode { Some(wheel) } else { None }
    }

    pub fn draft(&self) -> Option<&Draft> {
        match &self.mode {
            Mode::Moving(draft) | Mode::Aiming { draft: Some(draft), .. } => Some(draft),
            _ => None,
        }
    }

    pub fn aiming(&self) -> bool {
        matches!(self.mode, Mode::Aiming { .. })
    }

    fn aim(&mut self, request: Task<()>) {
        let draft = match mem::take(&mut self.mode) {
            Mode::Moving(mut draft) => {
                draft.disarm();
                Some(draft)
            }
            Mode::Aiming { draft, .. } => draft,
            Mode::Idle => None,
            wheel @ Mode::Wheel(_) => {
                self.mode = wheel;
                return;
            }
        };
        self.mode = Mode::Aiming { draft, _request: request };
    }

    pub fn end_aim(&mut self) {
        if let Mode::Aiming { draft, .. } = &mut self.mode {
            self.mode = draft.take().map_or(Mode::Idle, Mode::Moving);
        }
    }

    fn wheel_enabled(&self, uses_wheel: bool) -> bool {
        uses_wheel && matches!(self.mode, Mode::Idle | Mode::Wheel(_)) && self.hints().is_some_and(|hints| !hints.can.is_empty())
    }

    pub fn turn_wheel(&mut self, point: [i16; 2]) -> bool {
        let (Mode::Wheel(wheel), Some(focus)) = (&mut self.mode, &self.focus) else { return false };
        wheel.turn(point, &focus.hints)
    }

    fn update_focus(&mut self, display: Display) -> bool {
        // The wheel has the mouse to give back: `publish` closes it.
        if matches!(display, Display::Unavailable) && self.wheel().is_none() {
            self.mode = Mode::Idle;
        }
        let next = match display {
            Display::Visible(focus) => focus,
            Display::Hidden | Display::Unavailable => None,
        };
        let previous = mem::replace(&mut self.focus, next);
        let (old, new) = (previous.as_ref().map(|f| &f.hints), self.focus.as_ref().map(|f| &f.hints));
        if let Mode::Wheel(wheel) = &mut self.mode
            && old.map(|h| &h.can) != new.map(|h| &h.can)
        {
            // A sector moved under the cursor: wait for another movement.
            wheel.pick = None;
        }
        old != new
    }
}

impl WorldPins {
    pub(super) fn adjust(&mut self, action: Global, cx: &mut Context<Self>) {
        let game = &self.game;
        if self.interaction.aiming() && action == Global::PinCancel {
            return self.cancel(cx);
        }
        let Mode::Moving(draft) = &mut self.interaction.mode else { return };
        let Some(map) = game.live.read(cx).copy(cx).filter(|map| draft.belongs_to(map)) else { return self.cancel(cx) };
        let Some(units) = game.coordinates(map, cx) else { return self.cancel(cx) };
        let Some(camera) = game.in_game.read(cx).scene().and_then(|scene| scene.camera()) else { return self.cancel(cx) };
        let at = match draft.adjust(action, game.layer.read(cx).fast > 0, camera, units) {
            Change::Preview => return,
            Change::Cancel => return self.cancel(cx),
            Change::Delete => None,
            Change::Save => Some(draft.at),
        };
        let saved = game.maps.update(cx, |maps, cx| maps.finish_live(&draft.place, at, cx));
        let message = match (saved, at) {
            (false, _) => key::WORLD_RETRY,
            (true, None) => key::WORLD_DELETED,
            (true, Some(_)) => key::OVERLAY_PIN_SAVED,
        };
        game.notes.update(cx, |notes, cx| notes.pin_notice(message, cx));
        if saved {
            self.cancel(cx);
        }
    }

    /// Direct shortcuts are independent of which hints the user chose to show.
    pub(super) fn apply_action(&mut self, action: Global, cx: &mut Context<Self>) {
        let game = &self.game;
        let Some(Focus { place, at, .. }) = &self.interaction.focus else { return };
        match action {
            Global::PinWheel if self.interaction.idle() && self.interaction.wheel_enabled(game.uses_wheel(cx)) => {
                let aim = self.aimed(cx);
                if let Some(wheel) = game.layer.update(cx, |layer, cx| Wheel::open(layer, aim, cx)) {
                    self.interaction.mode = Mode::Wheel(wheel);
                    cx.notify();
                }
            }
            _ if Global::FOCUS.contains(&action) => {
                let accepted = game.maps.update(cx, |maps, cx| maps.act_live(place, action, cx));
                if accepted
                    && action == Global::PinEdit
                    && let Some(map) = game.live.read(cx).copy(cx)
                {
                    let draft = Draft::new(map.clone(), place.clone(), *at);
                    self.close_wheel(cx);
                    self.interaction.mode = Mode::Moving(draft);
                }
            }
            _ => {}
        }
    }

    pub(super) fn close_wheel(&mut self, cx: &mut Context<Self>) {
        if self.wheel().is_some() {
            self.interaction.mode = Mode::Idle;
            self.game.layer.update(cx, |layer, cx| layer.take_mouse(false, cx));
            cx.notify();
        }
    }

    pub(super) fn cancel(&mut self, cx: &mut Context<Self>) {
        self.close_wheel(cx);
        self.interaction.mode = Mode::Idle;
    }

    pub(super) fn publish(&mut self, display: Display, cx: &mut Context<Self>) {
        if self.interaction.update_focus(display) {
            cx.notify();
        }
        let wheel = self.interaction.wheel_enabled(self.game.uses_wheel(cx));
        if !wheel {
            self.close_wheel(cx);
        }
        let pinning = Pinning {
            aiming: self.interaction.aiming(),
            editing: self.interaction.draft().is_some(),
            focused: self.interaction.hints().map(|hints| hints.shortcuts).unwrap_or_default(),
            wheel,
        };
        let previous = self.game.layer.update(cx, |layer, cx| layer.set_pinning(pinning, cx));
        if previous.aiming != pinning.aiming {
            self.game.notes.update(cx, |notes, cx| if pinning.aiming { notes.aiming(cx) } else { notes.aimed(cx) });
        }
    }
}

#[test]
fn the_ring_keeps_a_hidden_draft_but_cannot_outlive_a_lost_one() {
    let draft = Draft::new(crate::map::fixture::blank().into(), Place::Mine("a".into()), [0.; 3]);
    let mut input = Interaction { mode: Mode::Moving(draft), focus: None };
    input.aim(Task::ready(()));
    input.update_focus(Display::Hidden);
    assert!(input.aiming() && input.draft().is_some());
    input.end_aim();
    assert!(matches!(input.mode, Mode::Moving(_)));
    input.aim(Task::ready(()));
    input.update_focus(Display::Unavailable);
    assert!(input.idle());
    input.aim(Task::ready(()));
    input.update_focus(Display::Unavailable);
    assert!(input.idle(), "the game has its button back");
}
