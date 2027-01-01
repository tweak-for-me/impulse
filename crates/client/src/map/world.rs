//! Which of a map's pins stand in the game's own world.

use model::{Frame, Point, Solid};
use serde::{Deserialize, Serialize};

use super::Place;
use crate::bindings::Global;

/// What the user may pick for `Settings::radius`, in metres.
pub const RADII: [u16; 6] = [25, 50, 100, 200, 400, 800];

/// What the user may pick for `Settings::max_pins`: more hide the game, and the overlay draws 1024 marks, six or so a pin.
pub const MAX_PINS: [u8; 5] = [10, 20, 30, 50, 100];

/// What the user may pick for `Settings::size`.
pub const SIZES: [u8; 4] = [75, 100, 125, 150];

/// What the user may pick for `Settings::behind_walls`.
pub const BEHIND_WALLS: [u8; 7] = [0, 10, 20, 35, 50, 75, 100];

/// What the user may pick for `GameProfile::aim`, in hundredths of the picture's height.
pub const AIMS: [u8; 7] = [0, 5, 10, 15, 20, 25, 30];

/// What the user may pick for `GameProfile::behind`, in metres; 0: as the camera's own way round the player tells.
pub const BEHIND: [u8; 16] = [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15];

/// Which pins have a label; the tracked one and the one aimed at always do, but in a row at the crosshair the latter alone has room.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Names {
    Sights,
    Near,
    All,
}

/// What tells the actions on the pin aimed at; their keys work with any.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Help {
    Off,
    Bar,
    /// Only inside the game: over it, the bar.
    Wheel,
}

/// How a pin looks in the game.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Style {
    Round,
    /// The icon begins it, then come the name, the group and how far it is.
    Flag,
    /// The icon alone.
    Icon,
    Diamond,
}

impl Style {
    pub const ALL: [Self; 4] = [Self::Round, Self::Flag, Self::Icon, Self::Diamond];
}

/// One for all games.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    /// Camera tracking, for all games. Off until the user asks: the search for the game's camera costs processor time.
    pub on: bool,
    /// With tracking on, whether the pins stand in the game; the tracking serves the map's position either way.
    pub pins: bool,
    /// Metres, one of `RADII`; the tracked pin shows from any distance.
    pub radius: u16,
    /// The nearest, one of `MAX_PINS`; the tracked one is beyond them.
    #[serde(rename = "most")]
    pub max_pins: u8,
    /// Pins whose height the map does not tell stand too, at the player's: all the user put on the map by hand.
    pub heightless: bool,
    pub style: Style,
    /// Stands under the pins, but with `dynamic` not under far ones. Only where the overlay shows bodies.
    pub solid: Option<Solid>,
    /// In percent, one of `SIZES`: of a pin and its label.
    pub size: u8,
    /// Farther pins are smaller, the farthest dots; else all look as those near.
    pub dynamic: bool,
    /// Pins that lie one way stand as one.
    pub grouping: bool,
    /// In percent, one of `BEHIND_WALLS`: how much of a pin shows behind something in the game. Only inside the game.
    pub behind_walls: u8,
    /// The overlay shows nothing but its notes in the game while it has a menu open, as `camera::Menu` tells. Needs the tracking.
    pub hide_in_menus: bool,
    pub names: Names,
    /// Labels tell only how far the pins are, but for those that always have one.
    pub brief: bool,
    pub help: Help,
    /// The bar shows only while the modifiers its keys take are held. Below, which it tells.
    pub hold: bool,
    pub found: bool,
    pub track: bool,
    pub teleport: bool,
    pub edit: bool,
    pub on_map: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            on: false,
            pins: true,
            radius: 200,
            max_pins: 30,
            heightless: false,
            style: Style::Flag,
            solid: Some(Solid::Chevrons),
            size: 100,
            dynamic: true,
            grouping: true,
            behind_walls: 35,
            hide_in_menus: false,
            names: Names::All,
            brief: false,
            help: Help::Wheel,
            hold: false,
            found: true,
            track: true,
            teleport: true,
            edit: true,
            on_map: true,
        }
    }
}

impl Settings {
    /// Whether the pins stand in the game: tracking is on and the user wants them.
    pub fn shows_pins(&self) -> bool {
        self.on && self.pins
    }

    /// Whether pins fade behind walls.
    pub fn fades(&self) -> bool {
        self.behind_walls < 100
    }

    /// Of a pin's own size.
    pub fn share(&self) -> f32 {
        f32::from(self.size) / 100.
    }

    /// Which actions appear in the bar and wheel, independent of their shortcuts.
    pub fn shows_action(mut self, key: Global) -> bool {
        self.action_visibility_mut(key).is_some_and(|on| *on)
    }

    pub fn action_visibility_mut(&mut self, key: Global) -> Option<&mut bool> {
        match key {
            Global::PinFound => Some(&mut self.found),
            Global::PinTrack => Some(&mut self.track),
            Global::PinTravel => Some(&mut self.teleport),
            Global::PinEdit => Some(&mut self.edit),
            Global::PinShow => Some(&mut self.on_map),
            _ => None,
        }
    }
}

/// Of `pins` the `Settings::max_pins` nearest within `Settings::radius` of `here`, nearest first and equals as they came;
/// `shows` is asked only of those that could still be among them.
pub fn nearest_pins<T>(
    frame: &Frame,
    here: Point,
    settings: &Settings,
    pins: impl IntoIterator<Item = (Point, T)>,
    shows: impl Fn(&T) -> bool,
) -> Vec<T> {
    let (radius, max) = (f64::from(settings.radius), settings.max_pins.min(100).into());
    let mut near: Vec<(f64, T)> = Vec::with_capacity(max + 1);
    for (at, pin) in pins {
        let far = frame.apart_squared(here, at);
        let inside = far <= radius * radius;
        let beaten = near.len() == max && near.last().is_none_or(|(worst, _)| far >= *worst);
        if !inside || beaten || !shows(&pin) {
            continue;
        }
        near.insert(near.partition_point(|(was, _)| *was <= far), (far, pin));
        near.truncate(max);
    }
    near.into_iter().map(|(_, pin)| pin).collect()
}

/// Metres. The pins around change little while the player goes no farther.
const STEP: f64 = 1.;

/// The settings and the tracked pin.
type Choice = (Settings, Option<Place>);

/// What of a `Choice` tells which pins stand: `heightless`, `radius`, `max_pins` and the tracked pin.
type Key = (bool, u16, u8, Option<Place>);

/// The pins that stand around the player, kept while the same would be chosen: a choice looks at every pin of the map.
#[derive(Default)]
pub struct ChosenPins(Option<(Point, Key, Vec<Place>)>);

impl ChosenPins {
    /// The map's pins changed.
    pub fn forget(&mut self) {
        self.0 = None;
    }

    pub fn around(&mut self, frame: &Frame, here: Point, by: Choice, choose: impl FnOnce() -> Vec<Place>) -> &[Place] {
        let (settings, tracked) = by;
        let by = (settings.heightless, settings.radius, settings.max_pins, tracked);
        let kept = self.0.take().filter(|(at, was, _)| *was == by && frame.apart(*at, here) < STEP);
        &self.0.insert(kept.unwrap_or_else(|| (here, by, choose()))).2
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn older_maps_keep_density_and_gain_the_bar() {
        let old: Settings = serde_json::from_str(r#"{"on":true,"radius":400,"most":10,"heightless":true}"#).unwrap();
        assert_eq!(old, Settings { on: true, radius: 400, max_pins: 10, heightless: true, ..Settings::default() });
        assert!(old.pins, "pins kept standing for those who had them on");
        let changed = Settings { help: Help::Wheel, names: Names::All, solid: Some(Solid::Beacon), ..old };
        assert_eq!(serde_json::from_str::<Settings>(&serde_json::to_string(&changed).unwrap()).unwrap(), changed);
    }

    #[test]
    fn pins_stand_only_with_tracking_on_and_default_to_shown() {
        assert!(Settings::default().pins && !Settings::default().shows_pins());
        let off: Settings = serde_json::from_str(r#"{"on":false}"#).unwrap();
        assert!(off.pins && !off.shows_pins());
        let hidden: Settings = serde_json::from_str(r#"{"on":true,"pins":false}"#).unwrap();
        assert!(hidden.on && !hidden.shows_pins());
        assert!(Settings { on: true, ..Settings::default() }.shows_pins());
        assert_eq!(serde_json::from_str::<Settings>(&serde_json::to_string(&hidden).unwrap()).unwrap(), hidden);
    }

    #[test]
    fn the_nearest_that_show_stand_in_order() {
        let frame = Frame::straight([0, 1, 2], Point { x: 0.5, y: 0.5 }, (1e-4, -1e-4));
        let here = frame.to_map([0.; 3]);
        let pins = |count: u32| (0..count).rev().map(|n| (frame.to_map([f64::from(n), 0., 0.]), n));
        let settings = |radius, max_pins| Settings { radius, max_pins, ..Settings::default() };
        assert_eq!(nearest_pins(&frame, here, &settings(5, 9), pins(9), |n| n % 2 == 0), [0, 2, 4]);
        assert_eq!(nearest_pins(&frame, here, &settings(100, 30), pins(99), |_| true), (0..30).collect::<Vec<_>>());
    }

    #[test]
    fn thousands_of_pins_keep_the_nearest_with_equals_as_they_came() {
        let frame = Frame::straight([0, 1, 2], Point { x: 0.5, y: 0.5 }, (1e-4, -1e-4));
        let here = frame.to_map([0.; 3]);
        // Four pins to each of 5000 distances, the nearer ones last and the farthest beyond the radius.
        let away = |n: u32| (n * 7919 % 20_000) / 4;
        let pins = (0..20_000u32).rev().map(|n| (frame.to_map([f64::from(away(n)) / 40., 0., 0.]), n));
        let near = nearest_pins(&frame, here, &Settings { max_pins: 100, ..Settings::default() }, pins, |n| n % 3 != 0);
        let mut want: Vec<_> = (0..20_000u32).rev().filter(|n| n % 3 != 0).collect();
        want.sort_by_key(|n| away(*n));
        assert_eq!(near, want[..100]);
    }

    #[test]
    fn pins_that_cannot_win_are_not_asked_and_odd_places_never_stand() {
        let frame = Frame::straight([0, 1, 2], Point { x: 0.5, y: 0.5 }, (1e-4, -1e-4));
        let here = frame.to_map([0.; 3]);
        let odd = [Point { x: f64::NAN, y: 0.5 }, Point { x: f64::INFINITY, y: 0.5 }].map(|at| (at, u32::MAX));
        let pins = (0..1000u32).map(|n| (frame.to_map([f64::from(n) / 100., 0., 0.]), n)).chain(odd);
        let asked = std::cell::Cell::new(0);
        let shows = |_: &u32| {
            asked.set(asked.get() + 1);
            true
        };
        let near = nearest_pins(&frame, here, &Settings { max_pins: 10, ..Settings::default() }, pins, shows);
        assert_eq!(near, (0..10).collect::<Vec<_>>());
        assert_eq!(asked.get(), 10);
        let none = nearest_pins(&frame, here, &Settings { max_pins: 0, ..Settings::default() }, [(here, 0)], |_| unreachable!());
        assert!(none.is_empty());
    }

    #[test]
    fn presentation_alone_keeps_the_chosen_pins() {
        let frame = Frame::straight([0, 1, 2], Point { x: 0.5, y: 0.5 }, (1e-4, -1e-4));
        let (mut chosen, mut looks) = (ChosenPins::default(), 0);
        let here = frame.to_map([0.; 3]);
        let shown =
            Settings { style: Style::Flag, size: 150, names: Names::All, help: Help::Wheel, behind_walls: 100, ..Settings::default() };
        for (settings, tracked, told) in [
            (Settings::default(), None, 1),
            (shown, None, 1),
            (Settings { radius: 400, ..shown }, None, 2),
            (Settings { radius: 400, max_pins: 10, ..shown }, None, 3),
            (Settings { radius: 400, max_pins: 10, ..shown }, Some(Place::Map(1)), 4),
        ] {
            chosen.around(&frame, here, (settings, tracked), || {
                looks += 1;
                Vec::new()
            });
            assert_eq!(looks, told);
        }
    }

    #[test]
    fn the_pins_are_looked_through_anew_only_for_a_step_another_choice_or_other_pins() {
        let frame = Frame::straight([0, 1, 2], Point { x: 0.5, y: 0.5 }, (1e-4, -1e-4));
        let (mut chosen, mut looks) = (ChosenPins::default(), 0);
        for (x, heightless, forget, told) in
            [(0., false, false, 1), (0.6, false, false, 1), (1.2, false, false, 2), (1.2, true, false, 3), (1.2, true, true, 4)]
        {
            if forget {
                chosen.forget();
            }
            let by = (Settings { heightless, ..Settings::default() }, None);
            chosen.around(&frame, frame.to_map([x, 0., 0.]), by, || {
                looks += 1;
                vec![Place::Map(0)]
            });
            assert_eq!(looks, told, "{x} {heightless}");
        }
    }

    #[test]
    fn unequal_axes_neither_cut_nor_reorder_the_pins() {
        for turn in [0., 0.7] {
            let frame = Frame { turn, ..Frame::straight([2, 0, 1], Point { x: 0.5, y: 0.25 }, (0.001, -0.002)) };
            let pins = [([0., 0., 80.], 'x'), ([60., 0., 0.], 'y'), ([110., 0., 0.], 'f')].map(|(at, pin)| (frame.to_map(at), pin));
            assert_eq!(
                nearest_pins(&frame, frame.to_map([0.; 3]), &Settings { radius: 100, ..Settings::default() }, pins, |_| true),
                ['y', 'x']
            );
        }
    }
}
