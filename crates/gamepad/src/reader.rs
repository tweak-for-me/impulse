//! One controller's states in a row, as what happened between them.

use std::time::{Duration, Instant};

use crate::{Button, Event};

/// `wButtons` and the left stick.
#[derive(Clone, Copy, Debug, Default)]
pub struct Raw {
    pub buttons: u16,
    pub x: i16,
    pub y: i16,
}

/// Each button's bit in `wButtons`.
const BITS: [(Button, u16); 10] = [
    (Button::Up, 0x0001),
    (Button::Down, 0x0002),
    (Button::Left, 0x0004),
    (Button::Right, 0x0008),
    (Button::Lb, 0x0100),
    (Button::Rb, 0x0200),
    (Button::A, 0x1000),
    (Button::B, 0x2000),
    (Button::X, 0x4000),
    (Button::Y, 0x8000),
];
const WAYS: u16 = 0x000F;

/// A stick leaves the middle later than it comes back, or a thumb at rest would press and let go.
const OUT: i16 = 18_000;
const BACK: i16 = 12_000;

const FIRST: Duration = Duration::from_millis(380);
const NEXT: Duration = Duration::from_millis(110);

pub struct Reader {
    down: u16,
    /// The direction the stick is held in.
    stick: u16,
    /// When a held direction counts again.
    again: Option<Instant>,
}

impl Reader {
    pub fn new(raw: Raw) -> Self {
        let stick = stick(raw, 0);
        Self { down: raw.buttons | stick, stick, again: None }
    }

    pub fn read(&mut self, raw: Raw, now: Instant, tell: &mut impl FnMut(Event)) {
        self.stick = stick(raw, self.stick);
        let down = raw.buttons | self.stick;
        let (pressed, released) = (down & !self.down, self.down & !down);
        self.down = down;
        for (button, bit) in BITS {
            if released & bit != 0 {
                tell(Event::Released(button));
            }
            if pressed & bit != 0 {
                tell(Event::Pressed(button));
            }
        }
        if pressed & WAYS != 0 {
            self.again = Some(now + FIRST);
        } else if down & WAYS == 0 {
            self.again = None;
        } else if self.again.is_some_and(|at| now >= at) {
            self.again = Some(now + NEXT);
            BITS.iter().filter(|(_, bit)| down & WAYS & bit != 0).for_each(|(button, _)| tell(Event::Repeated(*button)));
        }
    }
}

/// One direction at a time, the one it leans to most.
fn stick(raw: Raw, held: u16) -> u16 {
    let (across, along) = (raw.x.unsigned_abs(), raw.y.unsigned_abs());
    let edge = if held == 0 { OUT } else { BACK } as u16;
    match (across.max(along) < edge, along >= across, raw.x < 0, raw.y < 0) {
        (true, ..) => 0,
        (_, true, _, false) => 0x0001,
        (_, true, _, true) => 0x0002,
        (_, false, true, _) => 0x0004,
        (_, false, false, _) => 0x0008,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn told(reader: &mut Reader, raw: Raw, now: Instant) -> Vec<Event> {
        let mut events = vec![];
        reader.read(raw, now, &mut |event| events.push(event));
        events
    }

    fn buttons(buttons: u16) -> Raw {
        Raw { buttons, ..Raw::default() }
    }

    #[test]
    fn a_button_down_before_the_watch_is_no_press_and_its_release_is_told() {
        let (mut reader, now) = (Reader::new(buttons(0x1000)), Instant::now());
        assert_eq!(told(&mut reader, buttons(0x1000), now), []);
        assert_eq!(told(&mut reader, buttons(0x2000), now), [Event::Released(Button::A), Event::Pressed(Button::B)]);
    }

    #[test]
    fn a_held_direction_counts_again_after_a_wait_and_a_button_never() {
        let (mut reader, now) = (Reader::new(Raw::default()), Instant::now());
        assert_eq!(told(&mut reader, buttons(0x1002), now), [Event::Pressed(Button::Down), Event::Pressed(Button::A)]);
        assert_eq!(told(&mut reader, buttons(0x1002), now + FIRST / 2), []);
        assert_eq!(told(&mut reader, buttons(0x1002), now + FIRST), [Event::Repeated(Button::Down)]);
        assert_eq!(told(&mut reader, buttons(0x1002), now + FIRST + NEXT / 2), []);
        assert_eq!(told(&mut reader, buttons(0x1002), now + FIRST + NEXT), [Event::Repeated(Button::Down)]);
        assert_eq!(told(&mut reader, buttons(0x1000), now + FIRST * 3), [Event::Released(Button::Down)]);
        assert_eq!(told(&mut reader, buttons(0x1000), now + FIRST * 9), []);
    }

    #[test]
    fn the_stick_leans_one_way_and_holds_it_until_it_is_near_the_middle() {
        let (mut reader, now) = (Reader::new(Raw::default()), Instant::now());
        let at = |x, y| Raw { x, y, ..Raw::default() };
        assert_eq!(told(&mut reader, at(OUT - 1, 0), now), []);
        assert_eq!(told(&mut reader, at(OUT, 9_000), now), [Event::Pressed(Button::Right)]);
        assert_eq!(told(&mut reader, at(BACK, 0), now), []);
        assert_eq!(told(&mut reader, at(0, i16::MIN), now), [Event::Pressed(Button::Down), Event::Released(Button::Right)]);
        assert_eq!(told(&mut reader, at(0, 0), now), [Event::Released(Button::Down)]);
    }

    #[test]
    fn the_pad_and_the_stick_together_are_one_press() {
        let (mut reader, now) = (Reader::new(Raw::default()), Instant::now());
        let both = Raw { buttons: 0x0001, x: 0, y: i16::MAX };
        assert_eq!(told(&mut reader, both, now), [Event::Pressed(Button::Up)]);
        assert_eq!(told(&mut reader, buttons(0x0001), now), []);
    }
}
