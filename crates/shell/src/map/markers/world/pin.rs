//! A pin put together: its marker, how many it stands for, and its label over it or, as a flag, beside it.

use std::{iter::once, sync::Arc};

use client::map::world::Style;
use gpui_kit::{App, RenderImage};
use smallvec::SmallVec;

use super::{
    super::{GroupIcon, Images, Marker},
    Backing, Detail, Label, LabelAt, LabelPart, WorldMarker,
    label::{DETAIL, INSET, flag_height},
    plate_height,
};
use crate::ui::text::Texts;

pub struct WorldPin<'a> {
    pub style: Style,
    pub detail: Detail,
    pub marker: Marker,
    pub icon: GroupIcon<'a>,
    pub count: usize,
    pub label: Option<Label>,
}

pub struct PlacedImage {
    pub image: Arc<RenderImage>,
    /// Its corner from the pin's place, to the right and down, in pixels.
    pub at: [f32; 2],
    /// `LabelPart::overlap`.
    pub overlap: u16,
}

/// From the back to the front.
#[derive(Default)]
pub struct DrawnPin {
    pub marker: Option<PlacedImage>,
    pub count: Option<PlacedImage>,
    pub label: Parts,
}

/// Inline for a name, four digits and the unit.
type Parts = SmallVec<[PlacedImage; 8]>;

/// Between a marker and its label.
const APART: f32 = 2.;
/// Between a flag's marker and the rest of it.
const GAP: f32 = 3.;
/// Of a flag's upper line.
const UPPER: f32 = 16.;
/// How far a count goes beyond the icon, and how high it is above the icon's middle.
const COUNT: [f32; 2] = [13., 4.];

impl PlacedImage {
    /// Without what is under its neighbours.
    pub fn size(&self) -> [f32; 2] {
        let size = self.image.size(0);
        [size.width.0 as f32 - 2. * f32::from(self.overlap), size.height.0 as f32]
    }
}

/// How high a label over a pin goes above it.
pub fn label_room(scale: f32) -> f32 {
    (APART * scale).round() + plate_height(scale)
}

impl Images {
    pub fn world_pin(&mut self, pin: &WorldPin, scale: f32, cx: &App) -> DrawnPin {
        let &WorldPin { style, detail, marker, icon, count, ref label } = pin;
        let world = WorldMarker::Pin(style, detail);
        let Some(image) = self.world_marker(marker, icon, world, scale, cx) else { return DrawnPin::default() };
        let [half, up] = self.head(style, detail).map(|side| side * scale);
        let at = LabelAt::of(style);
        let count = self.count(count, scale, cx).map(|count| {
            let ([width, height], beyond) = (count.size(), half + COUNT[0] * scale);
            // On the shoulder no flag is at.
            let left = if at == LabelAt::Beside { -beyond } else { beyond - width };
            PlacedImage { at: [left, -height - up - COUNT[1] * scale], ..count }
        });
        let label = label.as_ref().map(|label| match at {
            LabelAt::Above => self.label_above(label, -image.at[1], scale, cx),
            LabelAt::Beside => {
                // A smaller marker has a smaller flag.
                let share = (half / (self.head(style, Detail::Full)[0] * scale)).min(1.);
                let right = self.template(world).right() * scale;
                self.label_beside(label, marker.fill, [right, -up], scale * share, cx)
            }
        });
        DrawnPin { marker: Some(image), count, label: label.unwrap_or_default() }
    }

    /// Over a 3D model that has the icon on it.
    pub fn over_model(&mut self, count: usize, label: Option<&Label>, scale: f32, cx: &App) -> DrawnPin {
        let count = self.count(count, scale, cx).map(|count| {
            let [width, height] = count.size();
            PlacedImage { at: [-(width / 2.).round(), -(APART * scale).round() - height], ..count }
        });
        let tall = count.as_ref().map_or(0., |count| -count.at[1]);
        let label = label.map(|label| self.label_above(label, tall, scale, cx));
        DrawnPin { marker: None, count, label: label.unwrap_or_default() }
    }

    /// Of more than one.
    fn count(&mut self, count: usize, scale: f32, cx: &App) -> Option<PlacedImage> {
        (count > 1).then(|| self.label_part(LabelPart::Count(count), scale, cx)).flatten()
    }

    /// In the middle, over a marker `tall` pixels high.
    fn label_above(&mut self, label: &Label, tall: f32, scale: f32, cx: &App) -> Parts {
        let start = label.name.as_ref().map_or(LabelPart::Start, |(name, _)| LabelPart::Name(name.clone(), label.room));
        let parts = once(start).chain(written(label.distance, Backing::Plate, cx)).chain(once(LabelPart::End));
        let (mut row, wide) = self.row(parts, scale, cx);
        moved(&mut row, [-(wide / 2.).round(), -tall - label_room(scale)]);
        row
    }

    /// `left`, `middle`: of the marker's right edge.
    fn label_beside(&mut self, label: &Label, fill: u32, [left, middle]: [f32; 2], scale: f32, cx: &App) -> Parts {
        let Label { ref name, room, distance } = *label;
        let (name, group) = name.clone().unzip();
        let tall = flag_height(name.is_some());
        let top = if name.is_some() { UPPER } else { (tall - DETAIL) / 2. };
        let (mut digits, taken) = self.row(written(distance, Backing::Flag, cx), scale, cx);
        let group = group.flatten().map(|group| LabelPart::Group(group, room.saturating_sub((taken / scale).ceil() as u16)));
        let (mut line, after) = self.row(group, scale, cx);
        moved(&mut digits, [after, 0.]);
        line.extend(digits);
        let flag = LabelPart::Flag { name: name.map(|name| (name, room)), fill, long: (after + taken) as u16 };
        let Some(flag) = self.label_part(flag, scale, cx) else { return Parts::new() };
        moved(&mut line, [left + (GAP + INSET) * scale, middle + (top - tall / 2.) * scale]);
        line.insert(0, PlacedImage { at: [left + GAP * scale, middle - tall / 2. * scale], ..flag });
        line
    }

    /// A missing image drops the whole row.
    fn row(&mut self, parts: impl IntoIterator<Item = LabelPart>, scale: f32, cx: &App) -> (Parts, f32) {
        let (mut row, mut left) = (Parts::new(), 0.);
        for part in parts {
            let Some(part) = self.label_part(part, scale, cx) else { return (Parts::new(), 0.) };
            let part = PlacedImage { at: [left, 0.], ..part };
            left += part.size()[0];
            row.push(part);
        }
        (row, left)
    }
}

fn moved(row: &mut [PlacedImage], [right, down]: [f32; 2]) {
    row.iter_mut().for_each(|part| part.at = [part.at[0] + right, part.at[1] + down]);
}

/// Each digit apart, then the unit.
fn written(metres: f64, on: Backing, cx: &App) -> impl Iterator<Item = LabelPart> {
    digits(metres).map(move |digit| LabelPart::Digit(on, digit)).chain(once(LabelPart::Metre(on, cx.global::<Texts>().revision())))
}

/// Of whole metres, as many as a `u64` holds.
fn digits(metres: f64) -> impl Iterator<Item = char> {
    let whole = metres.round() as u64;
    let places = (0..=whole.checked_ilog10().unwrap_or(0)).rev();
    places.map(move |place| char::from(b'0' + (whole / 10_u64.pow(place) % 10) as u8))
}

#[test]
fn a_distance_is_written_as_rounded() {
    for metres in [0., 0.4, 0.5, 9.5, 12.49, 99.5, 120., 1e6 + 0.5, 1e15] {
        assert_eq!(digits(metres).collect::<String>(), metres.round().to_string(), "{metres}");
    }
}
