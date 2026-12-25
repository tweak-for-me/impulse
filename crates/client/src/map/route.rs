//! What a tracked pin is to the player: how far, on which side and how much higher, in the game's own units.

use std::f64::consts::FRAC_PI_4;

use model::{Frame, Point};

/// A direction on the map plane, whose up is north.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Side {
    North,
    NorthEast,
    East,
    SouthEast,
    South,
    SouthWest,
    West,
    NorthWest,
}

impl Side {
    const ALL: [Side; 8] =
        [Side::North, Side::NorthEast, Side::East, Side::SouthEast, Side::South, Side::SouthWest, Side::West, Side::NorthWest];

    /// The side of `to` seen from `from`.
    fn of(from: Point, to: Point) -> Self {
        // Clockwise from up: the plane's y runs down.
        let angle = (to.x - from.x).atan2(from.y - to.y);
        Self::ALL[(angle / FRAC_PI_4).round().rem_euclid(8.) as usize % 8]
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Course {
    /// Along the ground, in game units.
    pub distance: f64,
    pub side: Side,
    /// How much higher the pin is than the player, when both heights are known.
    pub rise: Option<f64>,
}

/// The way from `player` to a pin at `at` on the plane, at `position` in the game when it has one; `height`: the
/// player's is a current fix's.
pub fn course(frame: &Frame, player: [f64; 3], height: bool, at: Point, position: Option<[f64; 3]>) -> Course {
    let here = frame.to_map(player);
    let (x, y) = ((at.x - here.x) / frame.scale.0, (at.y - here.y) / frame.scale.1);
    let rise = position.filter(|_| height).map(|position| frame.height(position) - frame.height(player));
    Course { distance: x.hypot(y), side: Side::of(here, at), rise }
}

/// The one after `current` in the order of distance, around to the nearest; the nearest when `current` is not among
/// them. `None` when there is no other.
pub(crate) fn next<T: PartialEq>(mut near: Vec<(f64, T)>, current: Option<&T>) -> Option<T> {
    near.sort_by(|a, b| a.0.total_cmp(&b.0));
    let after = match current.and_then(|current| near.iter().position(|(_, pin)| pin == current)) {
        Some(at) if near.len() > 1 => (at + 1) % near.len(),
        Some(_) => return None,
        None => 0,
    };
    near.into_iter().nth(after).map(|(_, pin)| pin)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn frame() -> Frame {
        // x runs along the plane's x, z along its y, y is up; a game unit is 0.001 of the plane, y flipped.
        Frame { axes: [0, 2, 1], origin: Point { x: 0.5, y: 0.5 }, scale: (0.001, -0.001) }
    }

    #[test]
    fn the_course_is_told_in_game_units() {
        let (frame, player) = (frame(), [100., 5., 200.]);
        let at = frame.to_map([130., 0., 160.]);
        let course = course(&frame, player, true, at, Some([130., 17., 160.]));
        assert!((course.distance - 50.).abs() < 1e-9, "{course:?}");
        assert_eq!(course.rise, Some(12.));
    }

    #[test]
    fn a_height_not_known_is_not_told() {
        let (frame, player) = (frame(), [0., 5., 0.]);
        let at = frame.to_map([10., 0., 0.]);
        assert_eq!(course(&frame, player, false, at, Some([10., 9., 0.])).rise, None);
        assert_eq!(course(&frame, player, true, at, None).rise, None);
    }

    #[test]
    fn the_side_is_the_compass_of_the_plane() {
        let from = Point { x: 0.5, y: 0.5 };
        let at = |x: f64, y: f64| Point { x: 0.5 + x, y: 0.5 + y };
        assert_eq!(Side::of(from, at(0., -0.1)), Side::North);
        assert_eq!(Side::of(from, at(0.1, -0.1)), Side::NorthEast);
        assert_eq!(Side::of(from, at(0.1, 0.)), Side::East);
        assert_eq!(Side::of(from, at(0., 0.1)), Side::South);
        assert_eq!(Side::of(from, at(-0.1, 0.1)), Side::SouthWest);
        assert_eq!(Side::of(from, at(-0.1, 0.)), Side::West);
        assert_eq!(Side::of(from, at(-0.1, -0.1)), Side::NorthWest);
    }

    #[test]
    fn next_goes_round_the_pins_by_distance() {
        let near = || vec![(30., 'c'), (10., 'a'), (20., 'b')];
        assert_eq!(next(near(), None), Some('a'));
        assert_eq!(next(near(), Some(&'a')), Some('b'));
        assert_eq!(next(near(), Some(&'b')), Some('c'));
        assert_eq!(next(near(), Some(&'c')), Some('a'));
        // A target found is not among them: the nearest takes over.
        assert_eq!(next(near(), Some(&'z')), Some('a'));
        assert_eq!(next(vec![(1., 'a')], Some(&'a')), None);
        assert_eq!(next(Vec::<(f64, char)>::new(), None), None);
    }
}
