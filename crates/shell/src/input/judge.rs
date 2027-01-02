//! The hook thread's side: whom each key is for as it is pressed: a capture, a binding, the HUD inside the game, or the
//! app in front.

use std::{
    cell::OnceCell,
    sync::{Arc, atomic::Ordering::Relaxed, mpsc::Receiver},
};

use foreground::Held;
use futures::channel::mpsc;
use keyhook::{Capture, Matcher, Step, Stroke};
use model::{Modifiers, Trigger, mouse};

use super::{Action, Bound, Config, Hud, HudKey, Scope, Shared};

pub(super) struct Judge {
    // Also the ledger of the keys held, fed every key.
    matcher: Matcher<Bound>,
    capture: Option<(Capture, mpsc::UnboundedSender<Step>)>,
    typing: mpsc::UnboundedSender<HudKey>,
    shared: Arc<Shared>,
    configs: Receiver<Config>,
    holding: Vec<(Trigger, Action)>,
    /// The keys whose down went to the HUD: their repeats follow it.
    typed: [bool; 256],
    /// The modifiers held, as told last.
    told: (Modifiers, mpsc::UnboundedSender<Modifiers>),
}

/// Where the user is as a key comes.
struct Moment {
    hud: Hud,
    // The live game's process; 0 for none.
    live: u32,
    // Asked once per key, and only when something needs it.
    in_front: OnceCell<bool>,
}

impl Moment {
    /// The live game is in front.
    fn in_game(&self) -> bool {
        *self.in_front.get_or_init(|| self.live != 0 && keyhook::foreground_pid() == self.live)
    }

    fn acts(&self, scope: Scope) -> bool {
        match scope {
            Scope::Anywhere => true,
            Scope::Game => self.hud == Hud::Off && self.in_game(),
            Scope::Hud => self.hud != Hud::Off || self.in_game(),
        }
    }
}

impl Judge {
    pub fn new(
        shared: Arc<Shared>,
        configs: Receiver<Config>,
        typing: mpsc::UnboundedSender<HudKey>,
        modifiers: mpsc::UnboundedSender<Modifiers>,
    ) -> Self {
        Self {
            matcher: Matcher::default(),
            capture: None,
            typing,
            shared,
            configs,
            holding: Vec::new(),
            typed: [false; 256],
            told: (Modifiers::default(), modifiers),
        }
    }

    /// Whether to hide the key from every app.
    pub fn stroke(&mut self, stroke: Stroke) -> bool {
        while let Ok(config) = self.configs.try_recv() {
            self.apply(config);
        }
        let Stroke { vk, down, repeat, held, .. } = stroke;
        // A modifier held as the run goes live still counts for the keys pressed with it.
        if held {
            self.matcher.track(vk, true);
            self.tell_modifiers();
            return false;
        }
        let now = Moment { hud: self.shared.hud(), live: self.shared.live.load(Relaxed), in_front: OnceCell::new() };
        // Inside, the user binds in the game: keys typed in another app are not the capture's.
        if let Some((capture, steps)) = &mut self.capture
            && (now.hud != Hud::Inside || now.in_game())
        {
            if repeat {
                return false;
            }
            self.matcher.track(vk, down);
            let step = capture.key(vk, down);
            if let Some(step) = step {
                let _ = steps.unbounded_send(step);
            }
            // A click it passes on still reaches the window and ends the capture there.
            return down && step.is_some();
        }
        let hidden = !repeat && self.fire(vk, down, &now);
        let modifiers = self.tell_modifiers();
        if !down {
            for (_, release) in self.holding.extract_if(.., |(trigger, _)| trigger.requires(vk, modifiers)) {
                release();
            }
        }
        self.type_inside(stroke, hidden, &now)
    }

    fn tell_modifiers(&mut self) -> Modifiers {
        let (held, (was, tell)) = (self.matcher.modifiers(), &mut self.told);
        if std::mem::replace(was, held) != held {
            let _ = tell.unbounded_send(held);
        }
        held
    }

    /// Fires the bindings `vk` completes; whether one hides it.
    fn fire(&mut self, vk: u8, down: bool, now: &Moment) -> bool {
        let (Self { matcher, holding, .. }, mut hide) = (self, false);
        let fire = |bound: &Bound| {
            (bound.action)();
            // Judged as it fires: a key the user hid from the game still reaches another app in front.
            hide |= bound.hide && now.in_game();
            holding.extend(bound.release.clone().map(|release| (bound.trigger, release)));
        };
        matcher.key(vk, down, |bound| now.acts(bound.scope), fire) || hide
    }

    /// What would reach a focused HUD over the game goes to the one inside it, hidden from the game whatever input it
    /// reads; never what is typed elsewhere. `hidden`: a binding hides the key already.
    fn type_inside(&mut self, Stroke { vk, down, repeat, scan, .. }: Stroke, hidden: bool, now: &Moment) -> bool {
        let typed = &mut self.typed[usize::from(vk)];
        *typed = down && now.hud == Hud::Inside && now.in_game() && if repeat { *typed } else { !hidden && !mouse::is_mouse(vk) };
        if !*typed {
            return hidden;
        }
        let Modifiers { control, alt, shift, win } = self.matcher.modifiers();
        let held = Held { control, alt, shift, caps: keyhook::caps_lock() };
        let _ = self.typing.unbounded_send(HudKey { vk, scan, held });
        // The system's own keys go on: Alt, Win and their shortcuts keep working.
        !(keyhook::is_system_key(vk) || alt || win)
    }

    fn apply(&mut self, Config { bound, capture }: Config) {
        // A capture consumes key-up. Otherwise a surviving binding still owns its release.
        self.holding.retain(|(_, release)| {
            let keep = capture.is_none()
                && bound.iter().any(|(_, binding)| binding.action.release.as_ref().is_some_and(|up| Arc::ptr_eq(up, release)));
            if !keep {
                release();
            }
            keep
        });
        self.matcher.replace(bound);
        // The same capture keeps what it holds so far.
        let same = matches!((&self.capture, &capture), (Some((_, old)), Some(new)) if old.same_receiver(new));
        if !same {
            self.capture = capture.map(|steps| (Capture::default(), steps));
        }
    }
}

#[cfg(test)]
mod tests {
    use std::sync::mpsc::channel;

    use client::bindings::Global;
    use keyhook::Binding;
    use model::{Chord, Key};

    use super::*;
    use crate::input::Input;

    fn key(vk: u8, down: bool) -> Stroke {
        Stroke { vk, down, repeat: false, held: false, scan: 0 }
    }

    fn idle() -> (Input, Judge) {
        let input = Input::idle();
        let judge = Judge::new(input.shared.clone(), channel().1, input.typing.clone(), input.holding.clone());
        (input, judge)
    }

    #[test]
    fn app_shortcuts_act_in_front_of_the_game_or_in_either_hud() {
        for hud in [Hud::Off, Hud::Over, Hud::Inside] {
            for front in [true, false] {
                let now = Moment { hud, live: 1, in_front: OnceCell::from(front) };
                assert_eq!(now.acts(Scope::Hud), front || hud != Hud::Off);
                assert_eq!(now.acts(Scope::Game), front && hud == Hud::Off);
                assert!(now.acts(Scope::Anywhere));
            }
        }
    }

    #[test]
    fn both_shifts_keep_their_own_release_across_extra_changes() {
        let (mut input, mut judge) = idle();
        input.shared.hud.store(Hud::Over as u8, Relaxed);
        let (tx, releases) = channel();
        let up: Action = Arc::new(move || tx.send(()).unwrap());
        let faster = Global::PinFast;
        let triggers = faster.triggers(faster.default_key().unwrap());
        input.overlay = Some(triggers.map(|trigger| Bound::hud(trigger, Arc::new(|| {}), Some(up.clone()))).collect());
        judge.apply(input.config());
        assert!(judge.stroke(key(0xA0, true)));
        assert!(judge.stroke(key(0xA1, true)));
        let trigger = Trigger::Chord(Chord::from_vks(&[5]).unwrap());
        input.extras.push(Bound::hud(trigger, Arc::new(|| {}), None));
        judge.apply(input.config());
        assert!(releases.try_recv().is_err());
        judge.stroke(key(0xA0, false));
        assert_eq!(releases.try_iter().count(), 1);
        input.extras.clear();
        judge.apply(input.config());
        assert!(releases.try_recv().is_err());
        judge.stroke(key(0xA1, false));
        assert_eq!(releases.try_iter().count(), 1);
    }

    #[test]
    fn extras_share_hud_scope_without_releasing_a_native_hold() {
        let (mut input, mut judge) = idle();
        let (tx, events) = channel();
        let tell = |event| -> Action {
            let tx = tx.clone();
            Arc::new(move || tx.send(event).unwrap())
        };
        let trigger = Trigger::of(Key::from_chord(Chord::from_vks(&[0x11, 0x58, 5]).unwrap()).unwrap());
        let extra = |generation| Bound::hud(trigger, tell(generation), None);
        input.extras = vec![extra(1)];
        assert!(!input.mouse(), "overlay off");
        input.overlay = Some(vec![Bound::hud(trigger, tell(0), Some(tell(-1)))]);
        judge.apply(input.config());
        judge.stroke(key(0xA3, true));
        judge.stroke(key(b'X', true));
        assert!(!judge.stroke(key(5, true)), "no game or HUD");
        judge.stroke(key(5, false));
        assert!(events.try_recv().is_err());
        input.shared.hud.store(Hud::Over as u8, Relaxed);
        assert!(judge.stroke(key(5, true)));
        assert_eq!(events.try_iter().collect::<Vec<_>>(), [0, 1]);
        for extras in [vec![extra(2)], vec![], vec![extra(3)]] {
            input.extras = extras;
            judge.apply(input.config());
        }
        assert!(events.try_recv().is_err());
        judge.stroke(key(b'X', false));
        assert_eq!(events.try_iter().collect::<Vec<_>>(), [-1]);
        assert!(judge.stroke(key(b'X', true)));
        assert_eq!(events.try_iter().collect::<Vec<_>>(), [0, 3]);
        input.overlay = None;
        judge.apply(input.config());
        judge.stroke(key(5, false));
        assert!(!judge.stroke(key(5, true)));
        assert_eq!(events.try_iter().collect::<Vec<_>>(), [-1]);
    }

    #[test]
    fn capture_ends_a_hold_once_and_keeps_a_mixed_preview_across_config_changes() {
        let (mut input, mut judge) = idle();
        input.shared.hud.store(Hud::Over as u8, Relaxed);
        let (tx, releases) = channel();
        let trigger = Trigger::Chord(Chord::from_vks(&[5]).unwrap());
        let up: Action = Arc::new(move || tx.send(()).unwrap());
        input.overlay = Some(vec![Bound::hud(trigger, Arc::new(|| {}), Some(up))]);
        judge.apply(input.config());
        assert!(judge.stroke(key(5, true)));
        let (send, mut steps) = mpsc::unbounded();
        input.capture = Some(send);
        judge.apply(input.config());
        judge.stroke(key(5, false));
        assert!(judge.stroke(key(0xA2, true)));
        assert!(judge.stroke(key(b'X', true)));
        input.extras = vec![Bound::hud(trigger, Arc::new(|| panic!("capturing")), None)];
        judge.apply(input.config());
        assert!(judge.stroke(key(5, true)));
        judge.stroke(key(b'X', false));
        assert_eq!(releases.try_iter().count(), 1);
        let chord = Chord::from_vks(&[0xA2, 0x58, 5]).unwrap();
        assert_eq!(std::iter::from_fn(|| steps.try_recv().ok()).last(), Some(Step::Done(keyhook::Outcome::Bound(chord))));
    }

    #[test]
    fn a_mixed_hold_ends_once_when_any_required_key_goes_up() {
        let mut judge = Judge::new(Arc::default(), channel().1, mpsc::unbounded().0, mpsc::unbounded().0);
        let (sent, events) = channel();
        let tell = |down| -> Action {
            let sent = sent.clone();
            Arc::new(move || sent.send(down).unwrap())
        };
        let trigger = Trigger::of(Key::from_chord(Chord::from_vks(&[0x11, 0x58, 5]).unwrap()).unwrap());
        let bound = Bound { trigger, scope: Scope::Anywhere, hide: false, action: tell(true), release: Some(tell(false)) };
        judge.apply(Config { bound: vec![(trigger, Binding { action: bound, block: false })], capture: None });
        let mut key = |vk, down| judge.stroke(Stroke { vk, down, repeat: false, held: false, scan: 0 });
        key(0xA2, true);
        key(b'X', true);
        key(5, true);
        key(0xA3, true);
        key(0xA2, false);
        assert_eq!(events.try_iter().collect::<Vec<_>>(), [true]);
        key(b'X', false);
        assert_eq!(events.try_iter().collect::<Vec<_>>(), [false]);
        key(b'X', true);
        key(0xA3, false);
        key(5, false);
        assert_eq!(events.try_iter().collect::<Vec<_>>(), [true, false]);
    }

    #[test]
    fn a_sibling_changing_does_not_release_a_held_key_but_a_rebind_does() {
        let mut judge = Judge::new(Arc::default(), channel().1, mpsc::unbounded().0, mpsc::unbounded().0);
        let (sent, released) = channel();
        let up: Action = Arc::new(move || sent.send(()).unwrap());
        let key = |vk, release| {
            let trigger = Trigger::Chord(Chord::from_vks(&[vk]).unwrap());
            let bound = Bound { trigger, scope: Scope::Anywhere, hide: false, action: Arc::new(|| {}), release };
            (trigger, Binding { action: bound, block: false })
        };
        let a = || key(65, Some(up.clone()));
        let b = || key(66, None);
        let press = |down| Stroke { vk: 65, down, repeat: false, held: false, scan: 0 };
        judge.apply(Config { bound: vec![a()], capture: None });
        judge.stroke(press(true));
        judge.apply(Config { bound: vec![a(), b()], capture: None });
        judge.apply(Config { bound: vec![a()], capture: None });
        assert!(released.try_recv().is_err());
        judge.stroke(press(false));
        assert!(released.try_recv().is_ok());
        judge.stroke(press(true));
        judge.apply(Config { bound: vec![b()], capture: None });
        assert!(released.try_recv().is_ok());
        judge.stroke(press(false));
        assert!(released.try_recv().is_err());
    }

    #[test]
    fn modifiers_are_told_as_they_change_and_only_then() {
        let (tell, mut told) = mpsc::unbounded();
        let mut judge = Judge::new(Arc::default(), channel().1, mpsc::unbounded().0, tell);
        let mut key = |vk, down, repeat| judge.stroke(Stroke { vk, down, repeat, held: false, scan: 0 });
        key(0xA2, true, false);
        key(0xA2, true, true);
        key(65, true, false);
        key(0xA3, true, false);
        key(0xA2, false, false);
        key(0xA3, false, false);
        let control = Modifiers { control: true, ..Modifiers::default() };
        assert_eq!([told.try_recv().ok(), told.try_recv().ok()], [Some(control), Some(Modifiers::default())]);
        assert!(told.try_recv().is_err());
    }
}
