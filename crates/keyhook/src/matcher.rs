//! Matches chords and keys without multi-press or tap-only modes. App scope is handled by the caller.

use model::{Modifiers, Trigger};

pub struct Binding<T> {
    pub action: T,
    /// Hides the key that completes the trigger from every other app.
    pub block: bool,
}

/// Pure: fed key changes without repeats, it never reads the system.
pub struct Matcher<T> {
    bindings: Vec<(Trigger, Binding<T>)>,
    down: [u64; 4],
}

impl<T> Default for Matcher<T> {
    fn default() -> Self {
        Self { bindings: Vec::new(), down: [0; 4] }
    }
}

impl<T> Matcher<T> {
    /// Swaps the bindings; the held keys stay, so a rebind in the middle of a chord does not lose it. A chord may be
    /// bound more than once: all of them fire.
    pub fn replace(&mut self, bindings: impl IntoIterator<Item = (Trigger, Binding<T>)>) {
        self.bindings = bindings.into_iter().collect();
    }

    pub fn modifiers(&self) -> Modifiers {
        Modifiers::held(|vk| self.is_held(vk))
    }

    fn is_held(&self, vk: u8) -> bool {
        self.down[usize::from(vk / 64)] & (1 << (vk % 64)) != 0
    }

    /// Without matching triggers.
    pub fn track(&mut self, vk: u8, down: bool) {
        let (word, bit) = (usize::from(vk / 64), 1 << (vk % 64));
        if down {
            self.down[word] |= bit;
        } else {
            self.down[word] &= !bit;
        }
    }

    /// Fires all longest active matches. Returns whether to hide the down.
    pub fn key(&mut self, vk: u8, down: bool, active: impl Fn(&T) -> bool, mut fire: impl FnMut(&T)) -> bool {
        self.track(vk, down);
        if !down {
            return false;
        }
        let mut hits = Vec::new();
        let mut longest = 0;
        for (trigger, binding) in &self.bindings {
            if let Some(len) = trigger.pressed(vk, |key| self.is_held(key))
                && len >= longest
                && active(&binding.action)
            {
                if len > longest {
                    hits.clear();
                    longest = len;
                }
                hits.push(binding);
            }
        }
        let mut block = false;
        for binding in hits {
            fire(&binding.action);
            block |= binding.block;
        }
        block
    }
}

#[cfg(test)]
mod tests {
    use model::{Chord, Key};

    use super::*;

    const CTRL_SHIFT_O: Trigger = Trigger::Key(Key::new(Modifiers { control: true, shift: true, alt: false, win: false }, b'O'));
    const LCTRL: u8 = 0xA2;
    const RCTRL: u8 = 0xA3;
    const LSHIFT: u8 = 0xA0;
    const F1: u8 = 0x70;
    const O: u8 = b'O';

    fn matcher(bindings: &[(Trigger, char, bool)]) -> Matcher<char> {
        let mut matcher = Matcher::default();
        matcher.replace(bindings.iter().map(|&(trigger, action, block)| (trigger, Binding { action, block })));
        matcher
    }

    fn chord(vks: &[u16]) -> Trigger {
        Trigger::Chord(Chord::from_vks(vks).unwrap())
    }

    fn feed(matcher: &mut Matcher<char>, keys: &[(u8, bool)]) -> (Vec<char>, Vec<bool>) {
        let mut fired = Vec::new();
        let blocks = keys.iter().map(|&(vk, down)| matcher.key(vk, down, |_| true, |&action| fired.push(action))).collect();
        (fired, blocks)
    }

    #[test]
    fn the_longest_held_chord_wins_and_extra_keys_do_not_stop_it() {
        let mut matcher = matcher(&[(chord(&[0x70]), 'a', false), (chord(&[0x11, 0x70]), 'b', false)]);
        assert_eq!(feed(&mut matcher, &[(LCTRL, true), (F1, true)]).0, ['b']);
        let (fired, _) = feed(&mut matcher, &[(F1, false), (LCTRL, false), (LSHIFT, true), (F1, true)]);
        assert_eq!(fired, ['a']);
    }

    #[test]
    fn a_right_modifier_is_not_the_left_one() {
        let mut matcher = matcher(&[(chord(&[0x11, 0x70]), 'b', false)]);
        assert_eq!(feed(&mut matcher, &[(RCTRL, true), (F1, true)]).0, []);
    }

    #[test]
    fn blocking_hides_only_the_down_that_completes_the_chord() {
        let mut matcher = matcher(&[(chord(&[0x11, 0x70]), 'b', true)]);
        let (fired, blocks) = feed(&mut matcher, &[(LCTRL, true), (F1, true), (LCTRL, false), (F1, false)]);
        assert_eq!(fired, ['b']);
        assert_eq!(blocks, [false, true, false, false]);
    }

    #[test]
    fn a_chord_bound_twice_fires_both() {
        let mut matcher = matcher(&[(chord(&[0x70]), 'a', false), (chord(&[0x70]), 'b', false)]);
        assert_eq!(feed(&mut matcher, &[(F1, true)]).0, ['a', 'b']);
    }

    #[test]
    fn a_key_fires_with_either_sides_modifiers_and_no_extra_one() {
        let mut matcher = matcher(&[(CTRL_SHIFT_O, 'k', true)]);
        let (fired, blocks) = feed(&mut matcher, &[(RCTRL, true), (LSHIFT, true), (O, true), (O, false)]);
        assert_eq!(fired, ['k']);
        assert_eq!(blocks, [false, false, true, false]);
        let extra = feed(&mut matcher, &[(0xA4, true), (O, true), (O, false), (0xA4, false)]).0;
        assert_eq!(extra, []);
    }

    #[test]
    fn a_key_does_not_fire_when_its_modifiers_come_after_it() {
        let mut matcher = matcher(&[(CTRL_SHIFT_O, 'k', false)]);
        assert_eq!(feed(&mut matcher, &[(O, true), (LCTRL, true), (LSHIFT, true)]).0, []);
    }

    #[test]
    fn an_inactive_longer_chord_does_not_shadow_a_shorter_active_one() {
        let mut matcher = matcher(&[(chord(&[0x70]), 'a', false), (chord(&[0x11, 0x70]), 'b', false)]);
        let mut fired = Vec::new();
        matcher.key(LCTRL, true, |_| true, |&action| fired.push(action));
        matcher.key(F1, true, |&action| action == 'a', |&action| fired.push(action));
        assert_eq!(fired, ['a']);
    }

    /// Only the final press counts: a shorter prefix might have fired earlier.
    fn fired(a: Trigger, b: Trigger, vks: &[u8]) -> Vec<char> {
        let mut matcher = matcher(&[(a, 'a', false), (b, 'b', false)]);
        let mut fired = Vec::new();
        for &vk in vks {
            fired.clear();
            matcher.key(vk, true, |_| true, |&action| fired.push(action));
        }
        fired
    }

    /// The ways to press it: a key's modifiers of either side.
    fn presses(trigger: Trigger) -> Vec<Vec<u8>> {
        let key = match trigger {
            Trigger::Chord(chord) => return vec![chord.vks().collect()],
            Trigger::Key(key) => key,
        };
        let vks: Vec<u8> = key.vks().collect();
        let (modifiers, main) = vks.split_at(vks.len() - key.parts().1.vks().count());
        (0..1 << modifiers.len())
            .map(|sides: usize| {
                let right = |at: usize, vk: u8| if sides & (1 << at) != 0 { vk + 1 } else { vk };
                modifiers.iter().enumerate().map(|(at, &vk)| right(at, vk)).chain(main.iter().copied()).collect()
            })
            .collect()
    }

    fn app(vks: &[u16]) -> Trigger {
        Trigger::of(Key::from_chord(Chord::from_vks(vks).unwrap()).unwrap())
    }

    #[test]
    fn a_mixed_shortcut_needs_every_key_and_beats_the_shorter_matches() {
        let mixed = app(&[0x11, 0x58, 5]);
        for short in [app(&[0x11, 5]), chord(&[5]), chord(&[0x58, 5])] {
            assert_eq!(fired(mixed, short, &[RCTRL, b'X', 5]), ['a']);
            assert_eq!(fired(mixed, short, &[LCTRL, 5, b'X']), ['a']);
        }
        assert_eq!(fired(mixed, app(&[0x11, 5]), &[LCTRL, 5]), ['b']);
        assert_eq!(fired(mixed, app(&[0x11, 5]), &[b'X', 5, RCTRL]), ['a']);
        assert_eq!(fired(mixed, app(&[0x11, 5]), &[b'X', 5, RCTRL, LCTRL]), []);
        assert_eq!(fired(app(&[0x10, 1]), chord(&[1]), &[LSHIFT, 1]), ['a']);
    }

    #[test]
    fn co_firing_is_what_the_matcher_does_with_the_two_alone() {
        let triggers = [
            chord(&[0x70]),
            chord(&[0xA2, 0x70]),
            chord(&[0xA3, 0x70]),
            chord(&[0xA0, 0x70]),
            chord(&[0xA2, 0xA0, 0x70]),
            chord(&[0x41, 0x70]),
            app(&[0xA2, 0x70]),
            app(&[0xA0, 0x70]),
            app(&[0xA2, 0xA0, 0x70]),
            app(&[0xA2, 0x58, 5]),
            app(&[0xA3, 5, 0x58]),
            chord(&[0xA3, 0x58, 5]),
            app(&[0xA2, 5]),
            chord(&[5]),
        ];
        for a in triggers {
            for b in triggers {
                let both = |trigger| presses(trigger).iter().any(|vks| fired(a, b, vks).len() == 2);
                assert_eq!(a.co_fires(b), both(a) || both(b), "{a:?} with {b:?}");
            }
        }
    }

    #[test]
    fn a_replace_keeps_the_held_keys() {
        let mut matcher = matcher(&[]);
        feed(&mut matcher, &[(LCTRL, true)]);
        matcher.replace([(chord(&[0x11, 0x70]), Binding { action: 'z', block: false })]);
        assert!(matcher.modifiers().control);
        assert_eq!(feed(&mut matcher, &[(F1, true)]).0, ['z']);
    }
}
