//! Pins as they stand in the game's own world, for the game and for the examples in the settings alike.

mod design;
mod label;
mod pin;

use client::map::world::{Names, Settings};
use gpui_kit::{Hsla, SharedString, rgb};

use super::{rgb_u32, symbol::MarkerPalette};
pub(super) use design::Template;
pub use design::{LabelAt, WorldMarker};
pub use label::{Backing, Label, LabelPart, plate_height};
pub use pin::{DrawnPin, PlacedImage, WorldPin, label_room};

/// Of all games, whatever the theme: over a game's picture.
pub(super) const PALETTE: MarkerPalette = MarkerPalette { dark: 0x080b12, light: 0xffffff, accent: 0x74ffe0 };

/// Of the same hue, light on any ground: a map may have black for a color.
pub fn lightened(color: u32) -> u32 {
    let color: Hsla = rgb(color).into();
    rgb_u32(Hsla { l: color.l.max(0.85 - 0.25 * color.s), ..color })
}

/// Of the radius: farther a pin is a dot.
const FAR: f64 = 0.6;
/// Metres. Nearer a pin is as large as it gets by itself.
const NEAR: f64 = 20.;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Detail {
    Dot,
    Small,
    Full,
    Tracked,
    Aimed,
}

/// By what a pin's look follows from the settings.
#[derive(Clone, Copy)]
pub struct Pose {
    /// Metres.
    pub distance: f64,
    pub tracked: bool,
    pub aimed: bool,
    /// How many it stands for.
    pub count: usize,
    /// Next to others of its place.
    pub parted: bool,
}

impl Pose {
    /// `name`: its name and its group.
    pub fn label(&self, now: &Settings, room: u16, name: impl FnOnce() -> (SharedString, Option<SharedString>)) -> Option<Label> {
        let brief = now.brief && !self.aimed && !self.tracked;
        self.has_label(now).then(|| Label { name: (!brief).then(name), room, distance: self.distance })
    }

    fn has_label(&self, now: &Settings) -> bool {
        match now.names {
            _ if self.aimed => true,
            // In a row the labels would lie on each other.
            _ if self.parted && LabelAt::of(now.style) == LabelAt::Above => false,
            _ if self.parted || self.tracked => true,
            Names::Sights => false,
            Names::Near => self.distance <= NEAR && self.count == 1,
            Names::All => true,
        }
    }

    /// Whether the 3D model of `Settings::solid` stands under it.
    pub fn stands(&self, now: &Settings) -> bool {
        now.solid.is_some() && (self.tracked || !self.far(now))
    }

    fn far(&self, now: &Settings) -> bool {
        now.dynamic && self.distance > NEAR.max(FAR * f64::from(now.radius))
    }

    pub fn body(&self, design: Option<model::styles::Design>, marker: super::Marker) -> model::Stand {
        let fill = design.and_then(|d| d.body_tint).unwrap_or(marker.fill);
        let [_, mut colour @ ..] = lightened(fill).to_be_bytes();
        if self.aimed || self.parted {
            colour = colour.map(|part| part + (f32::from(255 - part) * 0.45) as u8);
        }
        model::Stand::Body { colour, quiet: marker.found, target: self.tracked, aimed: self.aimed }
    }

    pub fn marker(&self, now: &Settings, marker: super::Marker) -> super::Marker {
        let fill = now.design.and_then(|design| design.tint).unwrap_or(marker.fill);
        super::Marker { fill, ..marker }
    }

    pub fn shape(&self, now: &Settings) -> client::map::world::Style {
        match now.design {
            Some(pack) if self.aimed => pack.aimed,
            Some(pack) if self.tracked => pack.tracked,
            _ => now.style,
        }
    }

    pub fn detail(&self, now: &Settings) -> Detail {
        let least = match LabelAt::of(now.style) {
            _ if self.count > 1 || self.parted => Detail::Full,
            // A dot begins no flag.
            LabelAt::Beside if self.has_label(now) => Detail::Small,
            _ => Detail::Dot,
        };
        match self.distance {
            _ if self.aimed => Detail::Aimed,
            _ if self.tracked => Detail::Tracked,
            near if near <= NEAR || !now.dynamic => Detail::Full,
            _ if self.far(now) => least,
            _ => least.max(Detail::Small),
        }
    }
}

#[cfg(test)]
mod tests {
    use client::map::world::Style;
    use model::Solid;

    use super::*;

    const ALONE: Pose = Pose { distance: 90., tracked: false, aimed: false, count: 1, parted: false };

    fn plain() -> Settings {
        Settings { radius: 100, style: Style::Round, solid: None, names: Names::Near, ..Settings::default() }
    }

    #[test]
    fn far_pins_are_dots_unless_all_look_near_they_stand_for_more_or_are_sought() {
        let settings = |radius| Settings { radius, ..plain() };
        let alone = |distance, radius| Pose { distance, ..ALONE }.detail(&settings(radius));
        assert_eq!([20., 21., 60., 61.].map(|far| alone(far, 100)), [Detail::Full, Detail::Small, Detail::Small, Detail::Dot]);
        assert_eq!([30., 31.].map(|far| alone(far, 50)), [Detail::Small, Detail::Dot]);
        assert_eq!([20., 21.].map(|far| alone(far, 25)), [Detail::Full, Detail::Dot]);
        let sought = [
            Pose { count: 2, ..ALONE },
            Pose { parted: true, ..ALONE },
            Pose { tracked: true, ..ALONE },
            Pose { tracked: true, aimed: true, ..ALONE },
        ];
        let details = [Detail::Full, Detail::Full, Detail::Tracked, Detail::Aimed];
        assert_eq!(sought.map(|pose| pose.detail(&settings(100))), details);
        let same = Settings { dynamic: false, ..settings(100) };
        assert_eq!([21., 90.].map(|distance| Pose { distance, ..ALONE }.detail(&same)), [Detail::Full; 2]);
    }

    #[test]
    fn a_body_stands_near_and_under_the_tracked_pin() {
        let settings = Settings { solid: Some(Solid::Medal), ..plain() };
        let near = Pose { distance: 60., ..ALONE };
        let poses = [near, Pose { parted: true, ..near }, ALONE, Pose { count: 2, ..ALONE }, Pose { tracked: true, ..ALONE }];
        assert_eq!(poses.map(|pose| pose.stands(&settings)), [true, true, false, false, true]);
        assert!(ALONE.stands(&Settings { dynamic: false, ..settings }) && !near.stands(&plain()));
    }

    #[test]
    fn a_lightened_color_keeps_its_hue_and_is_never_dark() {
        assert_eq!([0x000000, 0x6f6f6f, 0xc26700, 0x0041fa, 0x74ffe0].map(lightened), [0xd9d9d9, 0xd9d9d9, 0xff9f33, 0x3368ff, 0x74ffe0]);
    }

    #[test]
    fn a_flag_with_a_name_is_small_far_away_and_never_a_dot() {
        let flags = Settings { style: Style::Flag, names: Names::All, ..plain() };
        assert_eq!([12., 40., 90.].map(|distance| Pose { distance, ..ALONE }.detail(&flags)), [Detail::Full, Detail::Small, Detail::Small]);
        assert_eq!(ALONE.detail(&Settings { names: Names::Near, ..flags }), Detail::Dot);
    }

    #[test]
    fn near_names_only_add_near_single_pins() {
        let near = Pose { distance: 12., ..ALONE };
        let named = |pose: Pose| [Names::Sights, Names::Near, Names::All].map(|names| pose.has_label(&Settings { names, ..plain() }));
        assert_eq!(named(near), [false, true, true]);
        assert_eq!([named(Pose { count: 2, ..near }), named(ALONE)], [[false, false, true]; 2]);
        assert_eq!([named(Pose { tracked: true, ..ALONE }), named(Pose { aimed: true, ..ALONE })], [[true; 3]; 2]);
    }

    #[test]
    fn of_a_row_only_the_pin_aimed_at_has_a_label_of_a_column_all() {
        let parted = Pose { parted: true, ..ALONE };
        let poses = [parted, Pose { tracked: true, ..parted }, Pose { aimed: true, ..parted }];
        let labels = |style, names| poses.map(|pose| pose.has_label(&Settings { style, names, ..plain() }));
        for names in [Names::Sights, Names::Near, Names::All] {
            assert_eq!([labels(Style::Round, names), labels(Style::Flag, names)], [[false, false, true], [true; 3]]);
        }
    }

    #[test]
    fn a_brief_label_tells_a_name_only_of_the_pin_tracked_or_aimed_at() {
        let brief = Settings { names: Names::All, brief: true, ..plain() };
        let named = |pose: Pose, now: &Settings| pose.label(now, 240, || ("Camp".into(), None)).unwrap().name.is_some();
        assert!(!named(ALONE, &brief) && named(ALONE, &Settings { brief: false, ..brief }));
        assert!(named(Pose { tracked: true, ..ALONE }, &brief) && named(Pose { aimed: true, ..ALONE }, &brief));
    }
}
