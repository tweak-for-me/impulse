//! Pins as marks: `map` draws them, here their pictures go into the game's atlas, back to front.

use std::{rc::Rc, sync::Arc};

use client::map::world::{Settings, Style};
use gpui_kit::{App, RenderImage, SharedString};
use model::{Map, Solid, Sprite, Stand, WorldAim, WorldDistance, WorldMark};

use super::{
    atlas::{Atlas, Key},
    crowd::Spot,
    cues, road,
};
use crate::{
    map::{
        LiveMap, Standing,
        markers::{Backing, Detail, DrawnPin, Images, LabelAt, LabelPart, PlacedImage, Pose, WorldMarker, WorldPin, plate_height},
    },
    ui::text::Texts,
};

/// The game's height that shows the marks at their own size; a taller one shows them larger.
const FULL_HD: f32 = 1080.;
/// The most of a name.
const ROOM: u16 = 240;
/// From the place down to what to hold.
const HOLD: f32 = 10.;
/// Between PIN THERE's ring and its number.
const BESIDE: f32 = 8.;

/// A pin as it is drawn.
pub(super) struct Shown<'a> {
    pub pin: &'a Standing,
    /// In the camera's world.
    pub at: [f32; 3],
    pub aimed: bool,
    /// `WorldMark::slack`.
    pub slack: f32,
    pub spot: Spot,
    /// Over the 3D model of its place.
    pub stands: bool,
}

/// Of a 3D model with no icon on it.
const NONE: Sprite = Sprite { corner: [0; 2], size: [0; 2], anchor: [0; 2] };
/// About what a pin takes: its marker, its count, the parts of its label and a 3D model.
const MARKS: usize = 8;

pub(super) fn pose(pin: &Standing, Spot { count, parted, .. }: Spot, aimed: bool) -> Pose {
    Pose { distance: pin.distance, tracked: pin.tracked(), aimed, count, parted }
}

/// Next to the pin aimed at.
pub(super) enum Beside {
    /// The ways it may be moved.
    Road([Option<SharedString>; 6]),
    /// What to hold for the bar of keys.
    Hold(SharedString),
}

pub(in crate::overlay::world) struct Painter {
    pub(super) pin_scale: f32,
    screen_scale: f32,
    map: Rc<Map>,
    language: u64,
    pub(super) images: Images,
    pub(super) atlas: Atlas,
    /// Of PIN THERE's ring: its edge's, its line's and the middle one.
    dots: Option<[Sprite; 3]>,
    /// Of its number: the plate's two ends, then the digits.
    number: Option<([Sprite; 2], [Sprite; 10])>,
    // Its pins were drawn once, each with its own sprite.
    begun: bool,
}

fn screen_scale((_, height): (u32, u32)) -> f32 {
    (height as f32 / FULL_HD).max(1.)
}

impl Painter {
    /// `share`: `Settings::share`.
    pub(super) fn new(size: (u32, u32), share: f32, map: &Rc<Map>, cx: &App) -> Self {
        let screen_scale = screen_scale(size);
        let scale = screen_scale * share;
        let (mut atlas, mut images) = (Atlas::new(scale), Images::default());
        // Before the pins, which may take all the room.
        let mut dot = |which| {
            let part = atlas.image(cues::dot(which, screen_scale, cx)?)?;
            Some(part.sprite(part.size.map(|side| side as i16 / 2)))
        };
        let dots = (|| Some([dot(0)?, dot(1)?, dot(2)?]))();
        let number = number(&mut images, &mut atlas, screen_scale, cx);
        let language = cx.global::<Texts>().revision();
        Self { pin_scale: scale, screen_scale, language, map: map.clone(), images, atlas, dots, number, begun: false }
    }

    pub(super) fn serves(&self, size: (u32, u32), share: f32, map: &Rc<Map>, language: u64) -> bool {
        !self.atlas.full
            && self.screen_scale == screen_scale(size)
            && self.pin_scale == self.screen_scale * share
            && Rc::ptr_eq(&self.map, map)
            && self.language == language
    }

    /// `pins` are nearest first, the marks back to front. `beside`: what goes with the one aimed at.
    pub(super) fn marks(&mut self, pins: &[Shown], live: &LiveMap, settings: Settings, beside: Option<Beside>, cx: &App) -> Vec<WorldMark> {
        // The bar names the pin that is moved, and here its keys need the room.
        let labels = !matches!(beside, Some(Beside::Road(_)));
        // Written front to back: in a full atlas the pin aimed at finds room first.
        let mut marks = Vec::with_capacity(pins.len() * MARKS);
        for shown in pins.iter().filter(|shown| shown.aimed) {
            self.pin(shown, live, (settings, labels), &mut marks, cx);
            marks.extend(beside.as_ref().and_then(|beside| self.beside(beside, shown, cx)));
        }
        for shown in pins.iter().filter(|shown| !shown.aimed) {
            self.pin(shown, live, (settings, labels), &mut marks, cx);
        }
        // What has no room from the start would have none in a new atlas either.
        self.atlas.full &= self.begun;
        self.begun |= !self.images.waiting();
        marks.reverse();
        marks
    }

    /// Where a pin would go no farther than `reach`. `counted`: `WorldDistance`'s place and scale.
    pub(super) fn aim(&self, at: [u32; 2], counted: Option<[[f32; 3]; 2]>, reach: f32) -> Option<WorldAim> {
        let distance = self.number.zip(counted).map(|((ends, digits), [from, scale])| WorldDistance { ends, digits, from, scale });
        self.dots.map(|[edge, line, middle]| WorldAim { at, edge, line, middle, distance, reach })
    }

    fn beside(&mut self, beside: &Beside, &Shown { at, spot, .. }: &Shown, cx: &App) -> Option<WorldMark> {
        let scale = self.pin_scale;
        let (part, tip) = match beside {
            Beside::Road(keys) => (self.atlas.part(Key::Road(keys.clone()), || road::road(keys, scale, cx))?, road::tip()),
            Beside::Hold(keys) => {
                let part = self.atlas.part(Key::Hold(keys.clone()), || cues::hold(keys, scale, cx))?;
                // Under the pin, or under all the flags.
                (part, [f32::from(part.size[0]) / scale / 2. - spot.shift[0], -HOLD])
            }
        };
        let sprite = part.sprite(tip.map(|at| (at * scale).round() as i16));
        Some(WorldMark { at, sprite, slack: 0., stand: Stand::Flat })
    }

    /// A pin of the map as the bar of keys shows it: in a style of its height.
    pub(super) fn face(&mut self, pin: &Standing, live: &LiveMap, cx: &App) -> Option<Arc<RenderImage>> {
        let icon = live.icon(pin.face.as_ref(), cx);
        Some(self.images.world_marker(pin.marker, icon, WorldMarker::Pin(Style::Round, Detail::Full), self.pin_scale, cx)?.image)
    }

    /// Adds its marks, front to back.
    fn pin(
        &mut self,
        &Shown { pin, at, aimed, slack, spot, stands }: &Shown,
        live: &LiveMap,
        (settings, labels): (Settings, bool),
        marks: &mut Vec<WorldMark>,
        cx: &App,
    ) {
        let pose = pose(pin, spot, aimed);
        let (style, scale) = (pose.shape(&settings), self.pin_scale);
        let icon = live.icon(pin.face.as_ref(), cx);
        let has_icon = stands && !self.images.custom_body() && settings.solid.is_some_and(Solid::has_icon);
        let first = marks.len();
        // The 3D model of a place, once.
        if stands && spot.place == spot.pin {
            let part = has_icon.then(|| self.images.model_icon(icon, scale, cx)).flatten().and_then(|image| self.atlas.image(image));
            let sprite = part.map_or(NONE, |part| part.sprite([0; 2]));
            marks.push(WorldMark { at, sprite, slack, stand: pose.body(settings.design, pin.marker) });
        }
        // Parted, each has its own marker.
        let on_model = has_icon && !spot.parted;
        let group = || (!on_model && LabelAt::of(style) == LabelAt::Beside).then(|| live.group(&pin.place, cx)).flatten();
        let label = labels.then(|| pose.label(&settings, ROOM, || (pin.name.clone(), group()))).flatten();
        let DrawnPin { marker, count, label } = if on_model {
            self.images.over_model(spot.count, label.as_ref(), scale, cx)
        } else {
            let detail = pose.detail(&settings);
            self.images.world_pin(
                &WorldPin { style, detail, marker: pose.marker(&settings, pin.marker), icon, count: spot.count, label },
                scale,
                cx,
            )
        };
        // Nothing of it lies on the model.
        let lift = marker.as_ref().filter(|_| stands).map_or(0., |marker| marker.at[1] + marker.size()[1]);
        let (shift, stand) = (spot.shift.map(|by| by * scale), if stands { Stand::Over } else { Stand::Flat });
        let mut mark = |PlacedImage { image, at: [left, top], overlap }| {
            let anchor = [left + shift[0], top + shift[1] - lift].map(|from| -from.round() as i16);
            Some(WorldMark { at, sprite: self.atlas.image(image)?.without(overlap).sprite(anchor), slack, stand })
        };
        marks.extend(marker.into_iter().chain(count).filter_map(&mut mark));
        // In a full atlas no label rather than a half.
        let (before, parts) = (marks.len(), label.len());
        marks.extend(label.into_iter().map_while(mark));
        if marks.len() < before + parts {
            marks.truncate(before);
        }
        marks[first..].reverse();
    }
}

fn number(images: &mut Images, atlas: &mut Atlas, scale: f32, cx: &App) -> Option<([Sprite; 2], [Sprite; 10])> {
    let anchor = [-(BESIDE * scale) as i16, plate_height(scale) as i16 / 2];
    let mut sprite = |part| {
        let PlacedImage { image, overlap, .. } = images.label_part(part, scale, cx)?;
        Some(atlas.image(image)?.without(overlap).sprite(anchor))
    };
    let ends = [sprite(LabelPart::Start)?, sprite(LabelPart::End)?];
    let digits: Vec<_> = ('0'..='9').map(|digit| sprite(LabelPart::Digit(Backing::Plate, digit))).collect::<Option<_>>()?;
    Some((ends, digits.try_into().ok()?))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::map::fixture::blank;

    #[test]
    fn a_resize_another_size_a_language_or_a_full_atlas_asks_for_new_marks_of_the_same_map() {
        let (map, size) = (Rc::new(blank()), (1920, 1080));
        let atlas = Atlas::new(1.);
        let mut painter = Painter {
            pin_scale: 1.,
            screen_scale: 1.,
            map: map.clone(),
            language: 1,
            images: Images::default(),
            atlas,
            dots: None,
            number: None,
            begun: false,
        };
        assert!(painter.serves(size, 1., &map, 1) && painter.serves((1280, 720), 1., &map, 1));
        assert!(
            !painter.serves((2560, 1440), 1., &map, 1)
                && !painter.serves(size, 1.25, &map, 1)
                && !painter.serves((2560, 1440), 0.75, &map, 1)
                && !painter.serves(size, 1., &map, 2)
        );
        assert!(!painter.serves(size, 1., &Rc::new(blank()), 1), "a new copy may lie otherwise");
        painter.atlas.full = true;
        assert!(!painter.serves(size, 1., &map, 1));
    }
}
