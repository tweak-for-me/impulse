//! Examples of what the settings make different, drawn as in a 1080p game.

use std::iter::once;

use client::map::{
    state::Face,
    world::{Settings, nearest_pins},
};
use gpui_kit::{
    App, Corners, Div, ElementId, Hsla, Pixels, Window,
    component::{h_flex, v_flex},
    div, img,
    prelude::*,
    px,
};
use i18n::Key;
use model::{Frame, Point};
use tweak_ui::{
    Radius, Text, tokens,
    widgets::{clipped, frame, rounded_grid},
};

use super::Pins;
use crate::{
    map::{
        Board,
        markers::{DrawnPin, LabelAt, Look, Marker, PlacedImage, Pose, WorldPin, label_room},
    },
    ui::{key, text::t},
};

#[derive(Clone, Copy, Debug, PartialEq)]
enum Sample {
    Far,
    Medium,
    Near,
    Group,
    Found,
    Tracked,
    Aimed,
    Behind,
}

use Sample::*;

/// Pixels between the ground's lines.
const STEP: f32 = 16.;
/// Of a strip, a little less than it has.
const WIDE: f32 = 336.;
/// The least room for a name that still tells something.
const NAME: f32 = 40.;

impl Sample {
    /// With its distance in metres. All but the smallest `radius` has pins at a medium one.
    fn label(self, radius: u16) -> (Key, u16) {
        match self {
            Far => (key::WORLD_DISTANT, radius - radius / 10),
            Medium => (key::WORLD_MEDIUM, 28),
            Near => (key::WORLD_NAMES_NEAR, 12),
            Group => (key::MAP_GROUP, 18),
            Found => (key::MAP_FOUND, 24),
            Tracked => (key::WORLD_TRACKED, 120),
            Aimed => (key::WORLD_NAMES_SIGHTS, 16),
            Behind => (key::WORLD_WALLS, 20),
        }
    }

    fn body(self, now: Settings, fill: u32) -> model::Stand {
        self.pose(1, now).body(now.design, Marker { found: self == Found, ..Marker::plain(fill) })
    }

    fn count(self, standing: &[Self]) -> usize {
        standing.iter().filter(|&&sample| sample == self).count()
    }

    /// `count`: how many of it stand.
    fn pose(self, count: usize, now: Settings) -> Pose {
        Pose { distance: self.label(now.radius).1.into(), tracked: self == Tracked, aimed: self == Aimed, count, parted: false }
    }
}

/// Which stand of a line of pins one behind another: as in the game, the tracked one and those the limits leave.
fn standing(now: &Settings) -> Vec<Sample> {
    let metres = Frame::straight([0, 1, 2], Point { x: 0., y: 0. }, (1., 1.));
    let away = |sample: Sample| sample.label(now.radius).1;
    // Every other pin of the group has no height.
    let step = if now.heightless { 2 } else { 4 };
    let group = (away(Group)..=now.radius).step_by(step).map(|x| (x, Group));
    let pins = [Far, Medium, Near, Found, Aimed].into_iter().chain(now.fades().then_some(Behind));
    let pins = pins.map(|sample| (away(sample), sample)).chain(group);
    let pins = pins.map(|(x, sample)| (Point { x: x.into(), y: 0. }, sample));
    once(Tracked).chain(nearest_pins(&metres, Point { x: 0., y: 0. }, now, pins, |_| true)).collect()
}

/// Where the map has no groups to show.
fn fallback(sample: Sample) -> u32 {
    match sample {
        Far | Aimed => 0x8adcff,
        Medium | Found | Behind => 0xffb565,
        Near | Tracked => 0x7ce6ab,
        Group => 0xe693db,
    }
}

/// Light enough for a pin's dark tip.
pub(super) fn ground(cx: &App) -> Hsla {
    let tk = tokens(cx);
    tk.stage.base.blend(tk.color.text_1.opacity(0.14))
}

/// A color, a face and a name.
type Example<'a> = (u32, Option<&'a Face>, &'a str);

/// Pins of the map, those with a face first.
pub(super) fn examples(board: &Board) -> Vec<Example<'_>> {
    let groups = board.layers.groups().map(|g| (g.color, g.face.as_ref(), g.name.as_str()));
    let mine = board.saved.pins().rev().map(|p| (board.layers.color_of(p), board.layers.face_of(p), p.name.as_str()));
    let mut examples: Vec<_> = groups.take(7).chain(mine.take(7)).collect();
    examples.sort_by_key(|(_, face, _)| face.is_none());
    examples
}

/// As wide as its marker and its label, at the window's own pixels; and how far it goes below its place.
pub(super) fn laid(drawn: DrawnPin, window: &Window) -> (Div, Pixels) {
    let of = |pixels: f32| px(pixels / window.scale_factor());
    let corner = |part: &PlacedImage| part.at.map(f32::round);
    let edges = drawn.marker.iter().chain(&drawn.label).map(|part| {
        let ([left, top], [width, height]) = (corner(part), part.size());
        [left, top, left + width, top + height]
    });
    let [left, top, right, bottom] = edges.fold([0_f32; 4], |a, b| [a[0].min(b[0]), a[1].min(b[1]), a[2].max(b[2]), a[3].max(b[3])]);
    let pictures = drawn.marker.into_iter().chain(drawn.count).chain(drawn.label).map(|part| {
        let ([x, y], [width, height], overlap) = (corner(&part), part.size(), f32::from(part.overlap));
        let picture = img(part.image).absolute().top_0().left(of(-overlap)).w(of(width + 2. * overlap)).h(of(height));
        div().absolute().left(of(x - left)).top(of(y - top)).w(of(width)).h(of(height)).overflow_hidden().child(picture)
    });
    (div().relative().flex_none().w(of(right - left)).h(of(bottom - top)).children(pictures), of(bottom))
}

/// What to show, in strips.
fn strips(now: Settings) -> Vec<Vec<Sample>> {
    let near = [Far, Medium, Near].into_iter().filter(|_| now.dynamic);
    let first: Vec<_> = near.chain(now.grouping.then_some(Group)).collect();
    let second: Vec<_> = [Found, Tracked, Aimed].into_iter().chain(now.fades().then_some(Behind)).collect();
    let rows = if now.dynamic { vec![first, second] } else { vec![[first, second].concat()] };
    let pairs = |row: &[Sample]| row.chunks(2).map(<[_]>::to_vec).collect();
    match LabelAt::of(now.style) {
        LabelAt::Beside => pairs(&rows.concat()),
        LabelAt::Above => rows.into_iter().flat_map(|row| if room(row.len(), now) < NAME { pairs(&row) } else { vec![row] }).collect(),
    }
}

/// For a name in a strip of so many, less what a label has beside it, and a flag beside its words.
fn room(samples: usize, now: Settings) -> f32 {
    WIDE / samples as f32 / now.share() - 62.
}

/// Pins on a ground of their own, under them a band of what they are.
fn strip(cells: Vec<(Div, Div)>, top: Pixels, bottom: Pixels, cx: &App) -> Div {
    let tk = tokens(cx);
    let corners = Corners { top_left: top, top_right: top, ..Corners::default() };
    let ground = h_flex().items_end().relative().pt(tk.u(2.)).pb(tk.u(1.5)).rounded_t(top).bg(ground(cx));
    let ground = ground.child(rounded_grid(STEP, tk.color.stroke_1, corners));
    let band = h_flex().py(tk.u(1.)).rounded_b(bottom).bg(tk.stage.base);
    let (ground, band) = cells.into_iter().fold((ground, band), |(ground, band), (pin, caption)| (ground.child(pin), band.child(caption)));
    v_flex().child(ground).child(band)
}

impl Pins {
    pub(super) fn preview(&mut self, now: Settings, window: &mut Window, cx: &App) -> Div {
        let (strips, standing) = (strips(now), standing(&now));
        let round = (tokens(cx).radius(Radius::Base) - px(1.)).max(px(0.));
        let end = |at: usize, last| if at == last { round } else { px(0.) };
        let last = strips.len() - 1;
        let board = self.board.read(cx);
        let mut examples = examples(board).into_iter().cycle();
        if now.solid.is_some() && self.images.custom_body() {
            let mut palette = examples.clone();
            let poses = strips.iter().flatten().map(|&sample| {
                let fill = palette.next().map_or_else(|| fallback(sample), |e| e.0);
                sample.body(now, fill)
            });
            self.images.sample_bodies(self.settings.read(cx), poses, window, cx);
        }
        let strips = strips
            .into_iter()
            .enumerate()
            .map(|(at, samples)| strip(self.cells(&samples, &standing, &mut examples, now, window, cx), end(at, 0), end(at, last), cx));
        let strips: Vec<_> = strips.collect();
        frame(cx).flex().flex_col().children(strips)
    }

    /// Each with its caption.
    fn cells<'a>(
        &mut self,
        samples: &[Sample],
        standing: &[Sample],
        examples: &mut impl Iterator<Item = Example<'a>>,
        now: Settings,
        window: &Window,
        cx: &App,
    ) -> Vec<(Div, Div)> {
        let board = self.board.read(cx);
        let over = LabelAt::of(now.style) == LabelAt::Above;
        let room = room(samples.len(), now) as u16;
        let scale = window.scale_factor() * now.share();
        let drawn: Vec<_> = samples
            .iter()
            .map(|&sample| {
                let (fill, face, name) = examples.next().unwrap_or((fallback(sample), None, ""));
                let pose = sample.pose(sample.count(standing), now);
                let word = |fallback| if name.is_empty() { t(cx, fallback) } else { name.to_owned().into() };
                let label = pose.label(&now, room, || match over {
                    true => (word(key::WORLD_CAMP), None),
                    false => (t(cx, key::OVERLAY_NEARBY_SAMPLE_NAME), Some(word(key::OVERLAY_NEARBY_SAMPLE_GROUP))),
                });
                let look = if pose.tracked { Look::Selected } else { Look::Plain };
                let marker = pose.marker(&now, Marker { fill, look, found: sample == Found, level: None });
                let (detail, icon) = (pose.detail(&now), board.icon(face, cx));
                let pin = WorldPin { style: pose.shape(&now), detail, marker, icon, count: pose.count, label };
                let body = self.images.sample(sample.body(now, fill));
                (self.images.world_pin(&pin, scale, cx), body)
            })
            .collect();
        // With room for a label, so that a choice of labels moves nothing.
        let above = if over { label_room(scale) } else { 0. };
        let markers = drawn.iter().filter_map(|(drawn, _)| drawn.marker.as_ref());
        let highest = markers.map(|marker| above - marker.at[1]).fold(0., f32::max) / window.scale_factor();
        let pins: Vec<_> = drawn.into_iter().map(|(drawn, body)| (laid(drawn, window), body)).collect();
        let lowest = pins.iter().map(|((_, below), _)| *below).fold(px(0.), Pixels::max);
        let share = now.design.map_or(1., |d| f32::from(d.body_percent) / 100.);
        let side = tokens(cx).px(56. * now.share() * share);
        let cells = samples.iter().zip(pins).map(|(&sample, ((pin, below), body))| {
            let cell = v_flex().items_center().justify_end().flex_1().min_w_0().h(px(highest) + lowest).child(pin.mb(lowest - below));
            let cell = cell.when(now.solid.is_some() && self.images.custom_body(), |cell| {
                let slot = div().size(side).when(sample.pose(1, now).stands(&now), |slot| slot.children(body.map(|b| img(b).size(side))));
                cell.h(px(highest) + lowest + side).child(slot)
            });
            let title = sample.label(now.radius).0;
            let caption = clipped((ElementId::from(title.0), "sample"), Text::Hint, t(cx, title));
            let caption = caption.min_w_0().max_w_full().text_color(tokens(cx).color.text_2);
            let caption = v_flex().flex_1().min_w_0().items_center().child(caption);
            let shows = match sample {
                _ if sample.count(standing) == 0 => 0.18,
                Behind => f32::from(now.behind_walls) / 100.,
                _ => 1.,
            };
            (cell.opacity(shows), caption)
        });
        cells.collect()
    }
}

#[cfg(test)]
fn plain() -> Settings {
    use client::map::world::{Names, Style};

    Settings { radius: 100, style: Style::Round, names: Names::Near, behind_walls: 100, ..Settings::default() }
}

#[test]
fn crowding_spares_the_tracked_pin_and_respects_the_budget() {
    let now = plain();
    let counts = |now| {
        let standing = standing(&now);
        [Far, Medium, Near, Group, Found, Tracked, Aimed].map(|sample| sample.count(&standing))
    };
    assert_eq!(counts(now), [1, 1, 1, 21, 1, 1, 1]);
    assert_eq!(counts(Settings { max_pins: 10, ..now }), [0, 1, 1, 6, 1, 1, 1]);
    assert_eq!(counts(Settings { heightless: true, ..now }), [0, 1, 1, 26, 1, 1, 1]);
    assert_eq!(counts(Settings { radius: 25, ..now }), [1, 0, 1, 2, 1, 1, 1]);
}

#[test]
fn each_distance_looks_its_own_at_every_radius() {
    use crate::map::markers::Detail;

    for radius in client::map::world::RADII {
        let now = Settings { radius, ..plain() };
        let detail = |sample: Sample| Some(sample.pose(1, now)).filter(|pose| pose.distance <= radius.into()).map(|pose| pose.detail(&now));
        let medium = (radius > 25).then_some(Detail::Small);
        assert_eq!([Near, Medium, Far].map(detail), [Some(Detail::Full), medium, Some(Detail::Dot)], "{radius}");
    }
}

#[test]
fn only_what_the_settings_make_different_is_shown() {
    let now = plain();
    let single = Settings { grouping: false, ..now };
    let (all, sights) = (vec![vec![Far, Medium], vec![Near, Group]], vec![Found, Tracked, Aimed]);
    assert_eq!(strips(now), [all.clone(), vec![sights.clone()]].concat());
    assert_eq!(strips(single), [vec![Far, Medium, Near], sights.clone()]);
    assert_eq!(strips(Settings { dynamic: false, ..now }), [vec![Group, Found], vec![Tracked, Aimed]]);
    assert_eq!(strips(Settings { dynamic: false, ..single }), [vec![Found, Tracked, Aimed]]);
    assert_eq!(strips(Settings { size: 75, ..now }), [all.concat(), sights]);
    let pairs = |now| strips(now).iter().map(Vec::len).collect::<Vec<_>>() == [2, 2, 2, 1];
    assert_eq!(strips(Settings { behind_walls: 0, ..now })[2..], [vec![Found, Tracked], vec![Aimed, Behind]]);
    assert!(pairs(Settings { style: client::map::world::Style::Flag, ..now }) && pairs(Settings { size: 150, ..now }));
}
