//! Only a finished move reaches the board. The preview stays in map coordinates.

use std::{
    rc::Rc,
    time::{Duration, Instant},
};

use client::{bindings::Global, map::Place};
use model::{Camera, Frame, Map};

use super::Coordinates;

const CONFIRM: Duration = Duration::from_secs(3);

pub(in crate::overlay::world) struct Draft {
    map: Rc<Map>,
    pub place: Place,
    pub at: [f64; 3],
    from: [f64; 3],
    until: Option<Instant>,
}

#[derive(Debug, PartialEq)]
pub(super) enum Change {
    Preview,
    Cancel,
    Save,
    Delete,
}

impl Draft {
    pub fn new(map: Rc<Map>, place: Place, at: [f64; 3]) -> Self {
        Self { map, place, at, from: at, until: None }
    }

    pub fn belongs_to(&self, map: &Rc<Map>) -> bool {
        Rc::ptr_eq(&self.map, map)
    }

    /// Along the ground and up, in metres.
    pub fn moved(&self, frame: &Frame) -> [f64; 2] {
        let up = frame.axes[2];
        let way = [0, 1, 2].map(|i| (self.at[i] - self.from[i]) / frame.metre);
        let along = (0..3).filter(|&i| i != up).map(|i| way[i].powi(2)).sum::<f64>().sqrt();
        [along, way[up]]
    }

    pub fn disarm(&mut self) {
        self.until = None;
    }

    pub fn move_to(&mut self, at: [f64; 3]) {
        self.disarm();
        self.at = at;
    }

    pub fn confirming(&self, now: Instant) -> bool {
        self.until.is_some_and(|until| now < until)
    }

    fn press(&mut self, action: Global, now: Instant, step: [f64; 3]) -> Change {
        match action {
            Global::PinSave => return Change::Save,
            Global::PinCancel => return Change::Cancel,
            Global::PinDelete if self.confirming(now) => return Change::Delete,
            Global::PinDelete => self.until = Some(now + CONFIRM),
            _ => self.move_to([0, 1, 2].map(|i| self.at[i] + step[i])),
        }
        Change::Preview
    }

    pub(super) fn adjust(&mut self, action: Global, fast: bool, camera: Camera, coordinates: Coordinates<'_>) -> Change {
        self.press(action, Instant::now(), nudge(action, fast, camera, coordinates))
    }
}

fn nudge(action: Global, fast: bool, camera: Camera, coordinates: Coordinates<'_>) -> [f64; 3] {
    let (axis, sign) = match action {
        Global::PinLeft => (camera.right, -1.),
        Global::PinRight => (camera.right, 1.),
        Global::PinNear => (camera.forward, -1.),
        Global::PinFar => (camera.forward, 1.),
        Global::PinDown => ([0.; 3], -1.),
        Global::PinUp => ([0.; 3], 1.),
        _ => return [0.; 3],
    };
    let step = sign * coordinates.frame.metre * if fast { 1. } else { 0.1 };
    let mut way = coordinates.direction(axis);
    let up = coordinates.frame.axes[2];
    if matches!(action, Global::PinUp | Global::PinDown) {
        way[up] = step;
        return way;
    }
    way[up] = 0.;
    let length = way.iter().map(|v| v * v).sum::<f64>().sqrt();
    if length < 0.001 {
        return [0.; 3];
    }
    way.map(|v| v * step / length)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::map::fixture::blank;
    use model::{Places, Point};

    #[test]
    fn movement_is_flat_screen_relative_and_in_metres() {
        let camera = Camera { at: [0.; 3], right: [-1., 0., 0.], forward: [0., 0.8, -0.6], up: 1, near: 0.1 };
        let frame = Frame::straight([2, 0, 1], Point { x: 0., y: 0. }, (0.001, 0.001));
        let units = Coordinates::resolve(&frame, Places::Camera, None).unwrap();
        assert_eq!(nudge(Global::PinLeft, false, camera, units), [0.1, 0., 0.]);
        assert_eq!(nudge(Global::PinFar, true, camera, units), [0., 0., -1.]);
        assert_eq!(nudge(Global::PinDown, true, camera, units), [0., -1., 0.]);
        let frame = Frame { metre: 100., ..frame };
        let units = Coordinates::resolve(&frame, Places::Camera, None).unwrap();
        assert_eq!(nudge(Global::PinUp, false, camera, units), [0., 10., 0.]);
        assert_eq!(nudge(Global::PinRight, true, camera, units), [-100., 0., 0.]);
    }

    #[test]
    fn right_stays_right_on_a_mirrored_trainer_map() {
        let mut fitting = client::camera::Fitting::default();
        for i in 0..12 {
            let [x, y, z] = [100. + f64::from(i), 30., 250.];
            fitting.add([x, y, z], [-z as f32, x as f32, y as f32]);
        }
        let camera = Camera { at: [0.; 3], right: [1., 0., 0.], forward: [0., 1., 0.], up: 2, near: 0.1 };
        let frame = Frame::straight([0, 2, 1], Point { x: 0., y: 0. }, (0.001, 0.001));
        let units = Coordinates::resolve(&frame, Places::Trainer, fitting.fit(camera.up)).unwrap();
        let step = nudge(Global::PinRight, true, camera, units);
        assert_eq!(step, [0., 0., -1.]);
        assert_eq!(units.to_camera(step), camera.right);
        assert_eq!(units.to_map(camera.right), step);
    }

    #[test]
    fn a_draft_belongs_to_one_copy_even_if_the_new_one_has_the_same_frame() {
        let map = Rc::new(blank());
        let draft = Draft::new(map.clone(), Place::Mine("a".into()), [0.; 3]);
        assert!(draft.belongs_to(&map));
        assert!(!draft.belongs_to(&Rc::new(blank())));
    }

    #[test]
    fn a_ring_move_cancels_delete_and_remains_a_preview() {
        let mut draft = Draft::new(Rc::new(blank()), Place::Mine("pin".into()), [0.; 3]);
        let now = Instant::now();
        draft.press(Global::PinDelete, now, [0.; 3]);
        draft.move_to([1., 2., 3.]);
        assert_eq!(draft.at, [1., 2., 3.]);
        let frame = Frame { metre: 0.5, ..Frame::straight([0, 1, 2], Point { x: 0., y: 0. }, (0.001, 0.001)) };
        let [along, up] = draft.moved(&frame);
        assert_eq!(((along * 100.).round(), up), (447., 6.));
        assert!(!draft.confirming(now));
        assert_eq!(draft.press(Global::PinDelete, now, [0.; 3]), Change::Preview);
    }

    #[test]
    fn deletion_needs_two_fresh_presses_without_a_move() {
        let mut draft = Draft::new(Rc::new(blank()), Place::Mine("a".into()), [0.; 3]);
        let now = Instant::now();
        let mut press = |action, time| draft.press(action, time, [0.; 3]);
        assert_eq!(press(Global::PinDelete, now), Change::Preview);
        assert_eq!(press(Global::PinUp, now), Change::Preview);
        assert_eq!(press(Global::PinDelete, now), Change::Preview);
        assert_eq!(press(Global::PinDelete, now + CONFIRM), Change::Preview);
        assert_eq!(press(Global::PinDelete, now + CONFIRM), Change::Delete);
        assert_eq!(press(Global::PinCancel, now), Change::Cancel);
        assert_eq!(press(Global::PinSave, now), Change::Save);
    }
}
