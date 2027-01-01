//! How the camera's coordinates lie on the trainer's, told from where both have the player: an engine may keep a place with
//! other axes, signs or units than a trainer reads it with.

use std::collections::VecDeque;

use model::{Camera, Frame};
use serde::{Deserialize, Serialize};

const ORDERS: [[usize; 3]; 6] = [[0, 1, 2], [0, 2, 1], [1, 0, 2], [2, 1, 0], [1, 2, 0], [2, 0, 1]];
/// Metres and centimetres.
const UNITS: [f64; 3] = [1., 100., 0.01];
/// Enough of them to outvote a cutscene's camera, few enough to see the player move.
const KEPT: usize = 24;
const LEAST: usize = 5;
/// The camera hangs behind the player, so no fit is exact: a simpler one this many times worse still counts as good.
const SLACK: f64 = 2.;
/// A fit this near, as a share of the way to the world's zero, is no accident.
const NEAR: f64 = 0.25;

// Allow for a chase camera and for movement while the trainer answers.
const MAX_DISTANCE: f64 = 40.;

/// Some trainers report a denormal instead of an absent player. A missing height alone is valid.
pub fn plausible(place: [f64; 3], camera: Option<Camera>) -> bool {
    if place.iter().any(|v| v.is_infinite()) || place.iter().filter(|v| v.is_finite()).count() < 2 {
        return false;
    }
    if place.iter().any(|&v| v.is_finite() && v != 0.) && !place.iter().any(|v| v.abs() >= f64::from(f32::MIN_POSITIVE)) {
        return false;
    }
    camera.is_none_or(|camera| distance(place, camera.at) <= MAX_DISTANCE * f64::from(camera.metre()))
}

fn distance(place: [f64; 3], camera: [f32; 3]) -> f64 {
    length([0, 1, 2].map(|i| if place[i].is_finite() { place[i] - f64::from(camera[i]) } else { 0. }))
}

/// `camera[i] = game[axes[i]] * scale[i]`.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Fit {
    axes: [usize; 3],
    scale: [f64; 3],
    /// How far the camera was from the player when this was told.
    arm: f64,
}

impl Fit {
    /// A damaged file may hold anything.
    pub(super) fn is_sound(&self) -> bool {
        Frame::are_axes(self.axes) && self.scale.iter().all(|scale| scale.is_normal()) && self.arm.is_finite()
    }

    pub fn to_camera(&self, game: [f64; 3]) -> [f32; 3] {
        self.camera(game).map(|at| at as f32)
    }

    pub fn to_game(&self, camera: [f32; 3]) -> [f64; 3] {
        let mut game = [0.; 3];
        (0..3).for_each(|i| game[self.axes[i]] = f64::from(camera[i]) / self.scale[i]);
        game
    }

    fn camera(&self, game: [f64; 3]) -> [f64; 3] {
        [0, 1, 2].map(|i| game[self.axes[i]] * self.scale[i])
    }

    pub fn view(&self, camera: Camera) -> Camera {
        Camera {
            at: self.to_game(camera.at).map(|v| v as f32),
            forward: self.way(camera.forward).map(|v| v as f32),
            right: self.way(camera.right).map(|v| v as f32),
            up: self.axes[camera.up],
            near: camera.near / self.scale[0].abs() as f32,
        }
    }

    /// What a unit along each of the camera's axes counts, by what one along each of the game's does.
    pub fn counts(&self, game: [f64; 3]) -> [f32; 3] {
        [0, 1, 2].map(|i| (game[self.axes[i]] / self.scale[i].abs()) as f32)
    }

    /// A way in the camera's coordinates as the trainer tells places, as long.
    pub fn way(&self, camera: [f32; 3]) -> [f64; 3] {
        let mut way = [0.; 3];
        (0..3).for_each(|i| way[self.axes[i]] = f64::from(camera[i]) * self.scale[i].signum());
        way
    }

    /// The simplest first: as it is, then axes swapped, then turned round, then other units.
    fn all() -> impl Iterator<Item = Self> {
        let mut signs: Vec<[f64; 3]> = (0..8).map(|bits| [0, 1, 2].map(|i| if bits >> i & 1 == 1 { -1. } else { 1. })).collect();
        signs.sort_by_key(|signs| signs.iter().filter(|sign| **sign < 0.).count());
        UNITS.into_iter().flat_map(move |unit| {
            signs.clone().into_iter().flat_map(move |signs| ORDERS.map(|axes| Self { axes, scale: signs.map(|sign| sign * unit), arm: 0. }))
        })
    }
}

/// Where the trainer had the player and where the camera was then, the last `KEPT` times.
#[derive(Default)]
pub struct Fitting(VecDeque<([f64; 3], [f32; 3])>);

impl Fitting {
    pub fn add(&mut self, game: [f64; 3], camera: [f32; 3]) {
        if self.0.len() == KEPT {
            self.0.pop_front();
        }
        self.0.push_back((game, camera));
    }

    /// A trusted transform survives unrelated trainer positions and cutscenes. Relearn it only on an explicit search.
    pub fn learn(&mut self, game: [f64; 3], camera: Camera) -> Option<Fit> {
        if !plausible(game, None) {
            return None;
        }
        self.add(game, camera.at);
        let fit = self.fit(camera.up)?;
        (fit.arm <= MAX_DISTANCE * f64::from(camera.metre()) && plausible(game, Some(fit.view(camera)))).then_some(fit)
    }

    /// Wait for movement if two mappings still explain the same ground position.
    pub fn fit(&self, up: usize) -> Option<Fit> {
        if self.0.len() < LEAST {
            return None;
        }
        let far = self.middle(|(_, camera)| length(camera.map(f64::from)));
        let all: Vec<_> = Fit::all().map(|fit| Fit { arm: self.off(&fit), ..fit }).collect();
        let best = all.iter().map(|fit| fit.arm).min_by(f64::total_cmp).filter(|best| *best <= far * NEAR)?;
        let mut close = all.into_iter().filter(|fit| fit.arm <= best * SLACK);
        let fit = close.next()?;
        // The trainer may never tell height, so its sign alone cannot block the map.
        let ambiguous = close.any(|other| other.axes != fit.axes || (0..3).any(|i| i != up && other.scale[i] != fit.scale[i]));
        (!ambiguous).then_some(fit)
    }

    /// How far from the camera `fit` puts the player, along the axes the trainer tells: some leave out the height.
    pub fn off(&self, fit: &Fit) -> f64 {
        self.middle(|(game, camera)| distance(fit.camera(*game), *camera))
    }

    /// The median, which a few odd moments do not move: a teleport, a cutscene.
    fn middle(&self, of: impl Fn(&([f64; 3], [f32; 3])) -> f64) -> f64 {
        let mut all = [0.; KEPT];
        let all = &mut all[..self.0.len()];
        all.iter_mut().zip(&self.0).for_each(|(at, seen)| *at = of(seen));
        all.sort_unstable_by(f64::total_cmp);
        all.get(all.len() / 2).copied().unwrap_or_default()
    }
}

fn length(way: [f64; 3]) -> f64 {
    way.iter().map(|along| along * along).sum::<f64>().sqrt()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn way(told: Option<Fit>) -> Option<Fit> {
        told.map(|fit| Fit { arm: 0., ..fit })
    }

    /// A walk seen by a camera 4 behind the player and 2 above.
    fn walk(fit: Fit, unit: f64) -> Fitting {
        let mut fitting = Fitting::default();
        for step in 0..12 {
            let (at, turn) = (f64::from(step) * 7., f64::from(step));
            let game = [900. + at, 35. + at / 10., -410. + at * 2.];
            let camera = fit.camera(game);
            let hang = [4. * turn.sin(), 2., 4. * turn.cos()].map(|along| along * unit);
            fitting.add(game, [0, 1, 2].map(|i| (camera[i] + hang[i]) as f32));
        }
        fitting
    }

    fn driving() -> Camera {
        Camera { at: [-865., 455., 5.], forward: [0., 1., 0.], right: [1., 0., 0.], up: 2, near: 0.1 }
    }

    #[test]
    fn a_car_does_not_put_the_player_hundreds_of_metres_away() {
        let camera = driving();
        assert!(plausible([-865., 465., 2.], Some(camera)));
        assert!(plausible([-865., 465., f64::NAN], Some(camera)));
        assert!(plausible([0.; 3], None));
        assert!(!plausible([4.16e-43, 0., 0.], None));
        assert!(!plausible([-825., -58., 3.5], Some(camera)));
        assert!(!plausible([f64::NAN, 1., f64::NAN], None));
        let mut fitting = Fitting::default();
        for _ in 0..KEPT {
            assert!(fitting.learn([-790., 455., 4.], camera).is_none());
        }
        assert!((0..KEPT).any(|_| fitting.learn([-864., 454., 4.], camera).is_some()));
    }

    #[test]
    fn the_distance_check_and_heading_follow_the_trainers_units_and_axes() {
        let fit = Fit { axes: [1, 2, 0], scale: [0.01, -0.01, 0.01], arm: 3. };
        let camera = fit.view(driving());
        assert_eq!((camera.up, camera.metre()), (0, 100.));
        assert_eq!(camera.forward, [0., 0., -1.]);
        assert!(plausible([400., -86500., -46500.], Some(camera)));
        assert!(!plausible([400., -86500., -10000.], Some(camera)));
    }

    #[test]
    fn any_axes_signs_and_units_are_told_from_a_walk() {
        for fit in Fit::all() {
            let told = walk(fit, fit.scale[0].abs()).fit(1).unwrap();
            assert_eq!(way(Some(told)), Some(fit));
        }
    }

    #[test]
    fn a_way_goes_back_as_places_came() {
        for fit in Fit::all() {
            let way = [0.6, 0., -0.8];
            let told = fit.way(fit.camera(way).map(|along| (along / fit.scale[0].abs()) as f32));
            assert!((0..3).all(|i| (told[i] - way[i]).abs() < 1e-6), "{fit:?}: {told:?}");
        }
    }

    #[test]
    fn a_way_is_as_long_counted_along_the_cameras_axes() {
        for fit in Fit::all() {
            let (way, ground) = ([3., 70., -4.], [1., 0., 1.]);
            let (camera, counts) = (fit.camera(way), fit.counts(ground));
            let long = length([0, 1, 2].map(|i| camera[i] * f64::from(counts[i])));
            assert!((long - 5.).abs() < 1e-4, "{fit:?}: {long}");
        }
    }

    #[test]
    fn a_place_goes_there_and_back() {
        for fit in Fit::all() {
            let place = [812.5, -40.25, 3096.];
            let back = fit.to_game(fit.to_camera(place));
            assert!((0..3).all(|i| (back[i] - place[i]).abs() < 1e-3), "{fit:?}: {back:?}");
        }
    }

    #[test]
    fn a_cutscene_does_not_end_the_fit() {
        let fit = Fit { axes: [0, 2, 1], scale: [1., -1., 1.], arm: 0. };
        let mut fitting = walk(fit, 1.);
        for _ in 0..8 {
            fitting.add([950., 40., -300.], [-5000., 80., 12.]);
        }
        assert_eq!(way(fitting.fit(1)), Some(fit));
    }

    #[test]
    fn a_stationary_player_on_the_diagonal_cannot_lock_in_swapped_axes() {
        let mut fitting = Fitting::default();
        let mut camera = Camera { at: [100., 100., 0.], ..driving() };
        for _ in 0..KEPT {
            assert_eq!(fitting.learn([100., 100., 0.], camera), None);
        }
        camera.at = [100., 200., 0.];
        let player = [200., 100., 0.];
        let fit = (0..KEPT).find_map(|_| fitting.learn(player, camera)).unwrap();
        assert_eq!(fit.to_game(camera.at), player);
    }

    #[test]
    fn a_ground_sign_near_zero_waits_for_the_player_to_move() {
        let mut fitting = Fitting::default();
        for step in 0..KEPT {
            let y = if step < LEAST { 1. } else { 40. };
            fitting.add([500. + step as f64, y, 80.], [504. + step as f32, -y as f32, 80.]);
            if step < LEAST {
                assert_eq!(fitting.fit(2), None);
            }
        }
        assert_eq!(way(fitting.fit(2)), Some(Fit { axes: [0, 1, 2], scale: [1., -1., 1.], arm: 0. }));
    }

    #[test]
    fn the_middle_of_a_full_window_ignores_the_odd_ones() {
        let mut fitting = Fitting::default();
        for step in 0..KEPT * 2 {
            let off = if step % 3 == 0 { 9000. } else { step as f32 };
            fitting.add([0.; 3], [off, 0., 0.]);
        }
        assert_eq!(fitting.0.len(), KEPT);
        assert_eq!(fitting.middle(|(_, camera)| f64::from(camera[0])), 43.);
    }

    #[test]
    fn a_trainer_with_no_height_fits_by_the_ground() {
        let fit = Fit { axes: [0, 2, 1], scale: [1., 1., -1.], arm: 0. };
        let mut fitting = walk(fit, 1.);
        fitting.0.iter_mut().for_each(|(game, _)| game[2] = f64::NAN);
        assert_eq!(way(fitting.fit(1)), Some(fit));
    }

    #[test]
    fn another_world_or_too_little_seen_fits_nothing() {
        let mut fitting = Fitting::default();
        for step in 0..LEAST {
            assert_eq!(fitting.fit(1), None);
            fitting.add([100. + step as f64, 20., 300.], [7000., -2500., 90. + step as f32]);
        }
        assert_eq!(fitting.fit(1), None);
    }

    #[test]
    fn on_level_ground_near_zero_the_simplest_wins() {
        let mut fitting = Fitting::default();
        for step in 0..LEAST {
            fitting.add([500. + step as f64, 0., 80.], [500. + step as f32, 1.7, 80.]);
        }
        assert_eq!(way(fitting.fit(1)), Fit::all().next());
    }
}
