//! A hotkey as RegisterHotKey matched it, and what fires on the same press as another.

use super::Chord;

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
        Self { control: bits & CONTROL != 0, alt: bits & ALT != 0, shift: bits & SHIFT != 0, win: bits & WIN != 0 }
    }
}

/// A hotkey as RegisterHotKey matched it: modifiers of either side, exactly, and one key.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct Key {
    modifiers: u8,
    vk: u8,
}

impl Key {
    pub const fn new(modifiers: Modifiers, vk: u8) -> Self {
        Self { modifiers: modifiers.bits(), vk }
    }

    /// `None` without a modifier and exactly one key, or with a mouse button or wheel notch: a lone key
    /// would be taken from every app.
    pub fn from_vks(vks: impl IntoIterator<Item = u8>) -> Option<Self> {
        let (mut modifiers, mut key) = (0, None);
        for vk in vks {
            match modifier(vk) {
                Some(bit) => modifiers |= bit,
                None if super::mouse::is_mouse(vk) || key.replace(vk).is_some() => return None,
                None => {}
            }
        }
        Some(Self { modifiers, vk: key? }).filter(|key| key.modifiers != 0)
    }

    /// The modifiers by their left keys, then the key.
    pub fn vks(self) -> impl Iterator<Item = u8> {
        let modifiers = MODIFIERS.into_iter().filter(move |&(bit, ..)| self.modifiers & bit != 0).map(|(_, [left, _], _)| left);
        modifiers.chain([self.vk])
    }

    /// Whether the down of `vk` fires it, given which keys are `held`: the held modifiers are exactly its own.
    pub fn pressed(self, vk: u8, held: impl Fn(u8) -> bool) -> bool {
        vk == self.vk && Modifiers::held(held).bits() == self.modifiers
    }

    /// Pressing `chord` fires it (its key, exactly its modifiers held), or pressing it fires `chord` (a chord's extra
    /// held keys do not stop it, so every key of `chord` is one of its own).
    fn co_fires(self, chord: Chord) -> bool {
        let by_chord = self.pressed(self.vk, |vk| chord.contains(vk));
        let by_key = chord.vks().all(|vk| vk == self.vk || modifier(vk).is_some_and(|bit| self.modifiers & bit != 0));
        chord.contains(self.vk) && (by_chord || by_key)
    }
}

/// What fires a binding: a chord, or a hotkey, matched as RegisterHotKey did.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Trigger {
    Chord(Chord),
    Key(Key),
}

impl Trigger {
    /// Whether the press meant for either fires the other too, the two alone in `keyhook::Matcher`: the longest of the
    /// chords held wins, so a chord fires with another only when they hold the same keys; a key fires whatever the chords do.
    pub fn co_fires(self, other: Trigger) -> bool {
        match (self, other) {
            (Trigger::Chord(a), Trigger::Chord(b)) => a.same_keys(b),
            (Trigger::Key(a), Trigger::Key(b)) => a == b,
            (Trigger::Key(key), Trigger::Chord(chord)) | (Trigger::Chord(chord), Trigger::Key(key)) => key.co_fires(chord),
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

    #[test]
    fn modifiers_and_one_key() {
        assert_eq!(Key::from_vks([0xA2, 0xA1, b'O']), Some(CTRL_SHIFT_O));
        assert_eq!(Key::from_vks([0x11, 0x10, b'O']), Some(CTRL_SHIFT_O));
        assert_eq!(CTRL_SHIFT_O.vks().collect::<Vec<_>>(), [0xA2, 0xA0, b'O']);
        assert_eq!(Key::from_vks([0x5B, 0x24]), Some(Key { modifiers: WIN, vk: 0x24 }));
        assert_eq!(Key::from_vks([0x24]), None);
        assert_eq!(Key::from_vks([0xA2, 0x0A]), None);
        assert_eq!(Key::from_vks([0xA2, 0xA0]), None);
        assert_eq!(Key::from_vks([0xA2, b'O', b'P']), None);
        assert_eq!(Key::from_vks([0xA2, 4]), None);
    }

    #[test]
    fn pressed_wants_its_key_and_exactly_its_modifiers() {
        let with = |held: &'static [u8]| move |vk| held.contains(&vk);
        assert!(CTRL_SHIFT_O.pressed(b'O', with(&[0xA2, 0xA1])));
        assert!(CTRL_SHIFT_O.pressed(b'O', with(&[0x11, 0x10])));
        assert!(!CTRL_SHIFT_O.pressed(b'O', with(&[0xA2])));
        assert!(!CTRL_SHIFT_O.pressed(b'O', with(&[0xA2, 0xA0, 0xA4])));
        assert!(!CTRL_SHIFT_O.pressed(b'P', with(&[0xA2, 0xA0])));
    }

    #[test]
    fn held_modifiers_take_either_side() {
        let held = Modifiers::held(|vk| [0xA3, 0xA4, 0x10].contains(&vk));
        assert_eq!(held, Modifiers { control: true, alt: true, shift: true, win: false });
    }

    #[test]
    fn a_key_and_a_chord_co_fire_when_either_press_fires_both() {
        let key = Trigger::Key(CTRL_SHIFT_O);
        let fires = |vks: &[u16]| key.co_fires(Trigger::Chord(chord(vks)));
        assert!(fires(&[0xA3, 0xA1, 0x4F]), "the same keys, either side");
        assert!(fires(&[0x11, 0x10, 0x50, 0x4F]), "the chord's extra key does not stop the key");
        assert!(fires(&[0x4F]), "a lone O fires as Ctrl+Shift+O is pressed");
        assert!(fires(&[0xA2, 0x4F]), "so does Ctrl+O");
        assert!(!fires(&[0xA3, 0xA1, 0xA4, 0x4F]), "Alt more stops the key, and the key's press holds no Alt");
        assert!(!fires(&[0x11, 0x10, 0x50]));
        assert!(!fires(&[0x50, 0x4F]), "P is in neither's press");
    }

    #[test]
    fn chords_co_fire_with_the_same_keys_only_and_keys_when_equal() {
        let (f1, ctrl_f1) = (Trigger::Chord(chord(&[0x70])), Trigger::Chord(chord(&[0xA2, 0x70])));
        assert!(f1.co_fires(Trigger::Chord(chord(&[0x70]))));
        assert!(!f1.co_fires(ctrl_f1), "the longer wins its press, the shorter fires alone");
        assert!(ctrl_f1.co_fires(Trigger::Chord(chord(&[0x70, 0xA2]))), "press order does not count");
        assert!(Trigger::Key(CTRL_SHIFT_O).co_fires(Trigger::Key(Key::from_vks([0xA3, 0xA0, b'O']).unwrap())));
        assert!(!Trigger::Key(CTRL_SHIFT_O).co_fires(Trigger::Key(Key::from_vks([0xA3, b'O']).unwrap())));
    }
}
