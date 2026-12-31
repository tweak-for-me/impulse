//! App shortcuts accept either side of a modifier. Trainer chords distinguish them.

use super::{Chord, Held};

const CONTROL: u8 = 1;
const SHIFT: u8 = 2;
const ALT: u8 = 4;
const WIN: u8 = 8;

// The modifiers' virtual keys: flag, left and right keys, and optional generic code.
const MODIFIERS: [(u8, [u8; 2], Option<u8>); 4] =
    [(CONTROL, [0xA2, 0xA3], Some(0x11)), (SHIFT, [0xA0, 0xA1], Some(0x10)), (ALT, [0xA4, 0xA5], Some(0x12)), (WIN, [0x5B, 0x5C], None)];

/// Side-less Ctrl, Shift or Alt: the low-level hook reports the sided keys instead.
pub fn is_generic(vk: u8) -> bool {
    MODIFIERS.iter().any(|&(_, _, generic)| generic == Some(vk))
}

/// A side-less Ctrl, Shift or Alt as its left key; any other key as it is.
pub(super) fn sided(vk: u8) -> u8 {
    MODIFIERS.iter().find(|&&(_, _, generic)| generic == Some(vk)).map_or(vk, |&(_, [left, _], _)| left)
}

/// The modifier `vk` is, of either side or side-less.
fn modifier(vk: u8) -> Option<u8> {
    MODIFIERS.iter().find(|&&(_, sides, generic)| sides.contains(&vk) || generic == Some(vk)).map(|&(bit, ..)| bit)
}

/// Which modifiers, of either side.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct Modifiers {
    pub control: bool,
    pub alt: bool,
    pub shift: bool,
    pub win: bool,
}

impl Modifiers {
    const fn of(bits: u8) -> Self {
        Self { control: bits & CONTROL != 0, alt: bits & ALT != 0, shift: bits & SHIFT != 0, win: bits & WIN != 0 }
    }

    const fn bits(self) -> u8 {
        const fn bit(on: bool, bit: u8) -> u8 {
            if on { bit } else { 0 }
        }
        bit(self.control, CONTROL) | bit(self.alt, ALT) | bit(self.shift, SHIFT) | bit(self.win, WIN)
    }

    /// The modifiers among the keys `held`, a side-less one included.
    pub fn held(held: impl Fn(u8) -> bool) -> Self {
        let bits = MODIFIERS
            .iter()
            .filter(|&&(_, sides, generic)| sides.iter().any(|&side| held(side)) || generic.is_some_and(&held))
            .fold(0, |all, &(bit, ..)| all | bit);
        Self::of(bits)
    }
}

/// An app shortcut. Modifiers match on either side, including Win.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct Key {
    modifiers: u8,
    keys: Chord,
}

impl Key {
    /// Factory bindings can also use a modifier by itself.
    pub const fn new(modifiers: Modifiers, vk: u8) -> Self {
        let mut keys = Held(0);
        keys.press(vk);
        Self { modifiers: modifiers.bits(), keys: Chord(keys.0) }
    }

    pub fn from_chord(chord: Chord) -> Option<Self> {
        let (mut modifiers, mut keys) = (0, Held::default());
        for vk in chord.vks() {
            match modifier(vk) {
                Some(bit) => modifiers |= bit,
                None => keys.press(vk),
            }
        }
        Some(Self { modifiers, keys: keys.chord()? })
    }

    /// The modifiers by their left keys, then the other keys in press order.
    pub fn vks(self) -> impl Iterator<Item = u8> {
        let modifiers = MODIFIERS.into_iter().filter(move |&(bit, ..)| self.modifiers & bit != 0).map(|(_, [left, _], _)| left);
        modifiers.chain(self.keys.vks())
    }

    pub fn parts(self) -> (Modifiers, Self) {
        (Modifiers::of(self.modifiers), Self { modifiers: 0, ..self })
    }

    pub fn chord(self) -> Chord {
        let mut held = Held::default();
        for vk in self.vks() {
            held.press(vk);
        }
        Chord(held.0)
    }

    fn same_keys(self, other: Self) -> bool {
        self.modifiers == other.modifiers && self.keys.same_keys(other.keys)
    }
}

/// A trainer chord or an app shortcut with exact modifiers.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Trigger {
    Chord(Chord),
    Key(Key),
}

impl Trigger {
    /// Without modifiers a shortcut still works while the player holds Shift to run.
    pub fn of(key: Key) -> Self {
        match key.modifiers {
            0 => Trigger::Chord(key.keys),
            _ => Trigger::Key(key),
        }
    }

    fn keys(self) -> Chord {
        match self {
            Trigger::Chord(chord) => chord,
            Trigger::Key(key) => key.keys,
        }
    }

    pub fn uses_mouse(self) -> bool {
        self.keys().uses_mouse()
    }

    /// Whether `vk` is needed given the other modifiers still held.
    pub fn requires(self, vk: u8, others: Modifiers) -> bool {
        if let Trigger::Key(key) = self
            && let Some(bit) = modifier(vk)
        {
            return key.modifiers & bit != 0 && others.bits() & bit == 0;
        }
        self.keys().contains(vk)
    }

    /// The length of the combination completed by this press. Longer matches take precedence.
    pub fn pressed(self, vk: u8, held: impl Fn(u8) -> bool) -> Option<usize> {
        let keys = self.keys();
        let Trigger::Key(key) = self else {
            return (keys.contains(vk) && keys.vks().all(held)).then(|| keys.vks().count());
        };
        if !keys.contains(vk) {
            // Classic keyboard shortcuts wait for the letter, even if it was down before Ctrl.
            if modifier(vk).is_none() || (!keys.uses_mouse() && keys.keys().count() == 1) {
                return None;
            }
            if !self.requires(vk, Modifiers::held(|other| other != vk && held(other))) {
                return None;
            }
        }
        (keys.vks().all(&held) && Modifiers::held(held).bits() == key.modifiers).then(|| key.vks().count())
    }

    /// Whether pressing just one binding also fires the other on the same down event.
    pub fn co_fires(self, other: Trigger) -> bool {
        match (self, other) {
            (Trigger::Chord(a), Trigger::Chord(b)) => a.same_keys(b),
            (Trigger::Key(a), Trigger::Key(b)) => a.same_keys(b),
            (Trigger::Key(key), Trigger::Chord(chord)) | (Trigger::Chord(chord), Trigger::Key(key)) => {
                key.vks().count() == chord.vks().count() && Key::from_chord(chord).is_some_and(|other| key.same_keys(other))
            }
        }
    }
}

#[cfg(test)]
pub(crate) const CTRL_SHIFT_O: Key = Key::new(Modifiers { control: true, shift: true, alt: false, win: false }, b'O');

#[cfg(test)]
mod tests {
    use super::*;

    fn chord(vks: &[u16]) -> Chord {
        Chord::from_vks(vks).unwrap()
    }

    fn key(vks: &[u16]) -> Key {
        Key::from_chord(chord(vks)).unwrap()
    }

    #[test]
    fn app_shortcuts_keep_the_whole_chord_and_normalize_modifier_sides() {
        assert_eq!(key(&[0xA2, 0xA1, 0x4F]), CTRL_SHIFT_O);
        assert_eq!(key(&[0x11, 0x10, 0x4F]), CTRL_SHIFT_O);
        assert_eq!(CTRL_SHIFT_O.vks().collect::<Vec<_>>(), [0xA2, 0xA0, b'O']);
        assert_eq!(Key::from_chord(chord(&[0xA2, 0xA0])), None);
        let mixed = key(&[0xA3, 0x58, 5]);
        assert_eq!(mixed.chord().to_string(), "CTRL+X+MB4");
        assert_eq!(mixed.parts().1.chord().to_string(), "X+MB4");
        assert_eq!(key(&[0x5C, 6]).chord(), chord(&[0x5B, 6]));
        assert!(Trigger::of(mixed).uses_mouse());
        assert!(Trigger::of(key(&[0x10, 1])).uses_mouse());
    }

    #[test]
    fn held_modifiers_take_either_side() {
        let held = Modifiers::held(|vk| [0xA3, 0xA4, 0x10].contains(&vk));
        assert_eq!(held, Modifiers { control: true, alt: true, shift: true, win: false });
    }

    #[test]
    fn only_equal_length_matches_clash() {
        let fires = |vks: &[u16]| Trigger::Key(CTRL_SHIFT_O).co_fires(Trigger::Chord(chord(vks)));
        assert!(fires(&[0xA3, 0xA1, 0x4F]));
        assert!(!fires(&[0x11, 0x10, 0x50, 0x4F]));
        assert!(!fires(&[0x4F]));
        assert!(!fires(&[0xA2, 0x4F]));
        assert!(!fires(&[0x11, 0x10, 0x50]));
    }

    #[test]
    fn chords_co_fire_with_the_same_keys_only_and_keys_when_equal() {
        let (f1, ctrl_f1) = (Trigger::Chord(chord(&[0x70])), Trigger::Chord(chord(&[0xA2, 0x70])));
        assert!(f1.co_fires(Trigger::Chord(chord(&[0x70]))));
        assert!(!f1.co_fires(ctrl_f1), "the longer wins its press, the shorter fires alone");
        assert!(ctrl_f1.co_fires(Trigger::Chord(chord(&[0x70, 0xA2]))), "press order does not count");
        assert!(Trigger::Key(CTRL_SHIFT_O).co_fires(Trigger::of(key(&[0xA3, 0xA0, 0x4F]))));
        assert!(!Trigger::Key(CTRL_SHIFT_O).co_fires(Trigger::of(key(&[0xA3, 0x4F]))));
    }
}
