//! WITH PACKS on the stage: what the packs on change, marked over the map: a dashed ring where a pin they hide stands,
//! an arrow from a pin to the copy standing in for it (a ring on a copy too close for one), a plus on a pin they add.

use client::map::state::pack_of;
use gpui_kit::{App, BorderStyle, Bounds, Hsla, PathBuilder, TransformationMatrix, Window, point, px, quad, size, transparent_black};
use map_scene::camera::{Camera, Pixel};
use model::Map;

use super::{
    PaintLook, Stage,
    marks::{Held, drawn_at},
};
use crate::{
    map::{
        board::{Changed, Marks},
        markers::{HEAD_ABOVE, HEAD_RADIUS},
    },
    ui::assets::Icon,
};

const LINE: f32 = 1.5;
// How far past the head a ring stands.
const RING: f64 = 3.;
// The plus's disc, and the arrow's head: its sides' length and their angle off the line.
const BADGE: f32 = 13.;
const BARB: (f64, f64) = (7., 0.45);
// How far off the view a mark may be and still reach into it.
const REACH: f64 = 48.;

type WindowPoint = gpui_kit::Point<gpui_kit::Pixels>;

impl Stage {
    #[expect(clippy::too_many_arguments, reason = "what a frame holds, the camera and its look over the window")]
    pub(super) fn paint_changes(
        &self,
        map: &Map,
        changed: &Changed,
        marks: &Marks,
        (open, moving): (Option<&str>, Option<&Held>),
        camera: &Camera,
        look: &PaintLook,
        window: &mut Window,
        cx: &App,
    ) {
        let (area, origin) = (self.size(), self.bounds.origin);
        let place = |(x, y): Pixel| origin + point(px(x as f32), px(y as f32));
        let off = |(x, y): Pixel| x < -REACH || y < -REACH || x > area.0 + REACH || y > area.1 + REACH;
        let ink = Hsla { a: 0.9, ..look.accent };
        let ring = |tip: Pixel, window: &mut Window| {
            let radius = (HEAD_RADIUS + RING) as f32;
            let corner = place(head(tip)) - point(px(radius), px(radius));
            let circle = Bounds::new(corner, size(px(radius * 2.), px(radius * 2.)));
            window.paint_quad(quad(circle, px(radius), transparent_black(), px(LINE), ink, BorderStyle::Dashed));
        };
        for &at in &changed.hidden {
            let tip = camera.to_view(map.pins[at].at, area);
            if !off(tip) {
                ring(tip, window);
            }
        }
        // The packs' pins as drawn: a copy where it stands now, a hidden one not at all.
        for mark in marks.order(open).filter(|mark| pack_of(&mark.id).is_some()) {
            let tip = camera.to_view(drawn_at(mark, moving), area);
            match changed.copies.get(&mark.id) {
                Some(&at) => {
                    let from = camera.to_view(map.pins[at].at, area);
                    if !(off(from) && off(tip)) && !paint_arrow(head(from), head(tip), &place, ink, window) {
                        ring(tip, window);
                    }
                }
                None if !off(tip) => {
                    let (x, y) = head(tip);
                    let center = place((x + HEAD_RADIUS, y - HEAD_RADIUS));
                    let disc = Bounds::new(center - point(px(BADGE / 2.), px(BADGE / 2.)), size(px(BADGE), px(BADGE)));
                    window.paint_quad(quad(disc, px(BADGE / 2.), look.accent, px(0.), transparent_black(), BorderStyle::default()));
                    let glyph = Bounds::new(center - point(px(BADGE / 3.), px(BADGE / 3.)), size(px(BADGE / 1.5), px(BADGE / 1.5)));
                    _ = window.paint_svg(glyph, Icon::Plus.path().into(), None, TransformationMatrix::unit(), look.shadow, cx);
                }
                None => {}
            }
        }
    }
}

/// A marker's round head over its tip.
fn head((x, y): Pixel) -> Pixel {
    (x, y - HEAD_ABOVE)
}

/// A line from the head at `from` to the head at `to`, each end short of its head, barbed at `to`; none when the
/// heads are too close for it.
fn paint_arrow(from: Pixel, to: Pixel, place: &impl Fn(Pixel) -> WindowPoint, ink: Hsla, window: &mut Window) -> bool {
    let (dx, dy) = (to.0 - from.0, to.1 - from.1);
    let length = dx.hypot(dy);
    let short = HEAD_RADIUS + RING;
    if length <= short * 2. {
        return false;
    }
    let (ux, uy) = (dx / length, dy / length);
    let (start, end) = ((from.0 + ux * short, from.1 + uy * short), (to.0 - ux * short, to.1 - uy * short));
    let (side, angle) = BARB;
    let barb = |turn: f64| {
        let (cos, sin) = (turn.cos(), turn.sin());
        (end.0 - side * (ux * cos - uy * sin), end.1 - side * (uy * cos + ux * sin))
    };
    let mut arrow = PathBuilder::stroke(px(LINE));
    arrow.move_to(place(start));
    arrow.line_to(place(end));
    arrow.move_to(place(barb(angle)));
    arrow.line_to(place(end));
    arrow.line_to(place(barb(-angle)));
    if let Ok(arrow) = arrow.build() {
        window.paint_path(arrow, ink);
    }
    true
}
