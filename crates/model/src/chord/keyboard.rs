//! The keyboard keys the app names, as Windows virtual-key codes. Digits and letters are their own ASCII codes (`b'O'`).

pub const ENTER: u8 = 0x0D;
pub const ESCAPE: u8 = 0x1B;
pub const PAGE_UP: u8 = 0x21;
pub const PAGE_DOWN: u8 = 0x22;
pub const LEFT: u8 = 0x25;
pub const UP: u8 = 0x26;
pub const RIGHT: u8 = 0x27;
pub const DOWN: u8 = 0x28;
pub const DELETE: u8 = 0x2E;
pub const NUM_0: u8 = 0x60;
pub const NUM_9: u8 = 0x69;
pub const NUM_MULTIPLY: u8 = 0x6A;
pub const NUM_ADD: u8 = 0x6B;
pub const NUM_SUBTRACT: u8 = 0x6D;
pub const NUM_DECIMAL: u8 = 0x6E;
pub const NUM_DIVIDE: u8 = 0x6F;
pub const LEFT_SHIFT: u8 = 0xA0;
pub const RIGHT_SHIFT: u8 = 0xA1;
pub const LEFT_CONTROL: u8 = 0xA2;
pub const LEFT_ALT: u8 = 0xA4;
/// `=`, and `+` with Shift.
pub const EQUALS: u8 = 0xBB;
pub const MINUS: u8 = 0xBD;
pub const PERIOD: u8 = 0xBE;
pub const SLASH: u8 = 0xBF;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Chord;

    #[test]
    fn each_key_is_the_one_its_cap_names() {
        let caps = [
            (ENTER, "ENTER"),
            (ESCAPE, "ESC"),
            (PAGE_UP, "PGUP"),
            (PAGE_DOWN, "PGDN"),
            (LEFT, "LEFT"),
            (UP, "UP"),
            (RIGHT, "RIGHT"),
            (DOWN, "DOWN"),
            (DELETE, "DEL"),
            (NUM_0, "NUM 0"),
            (NUM_9, "NUM 9"),
            (NUM_MULTIPLY, "NUM *"),
            (NUM_ADD, "NUM +"),
            (NUM_SUBTRACT, "NUM -"),
            (NUM_DECIMAL, "NUM ."),
            (NUM_DIVIDE, "NUM /"),
            (LEFT_SHIFT, "SHIFT"),
            (RIGHT_SHIFT, "RSHIFT"),
            (LEFT_CONTROL, "CTRL"),
            (LEFT_ALT, "ALT"),
            (EQUALS, "="),
            (MINUS, "-"),
            (PERIOD, "."),
            (SLASH, "/"),
        ];
        for (vk, cap) in caps {
            assert_eq!(Chord::from_vks(&[u16::from(vk)]).map(|chord| chord.to_string()).as_deref(), Some(cap), "{vk:#04x}");
        }
    }
}
