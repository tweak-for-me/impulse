//! Pins as the view draws them: the shown ones, grouped where they would overlap, and what a cursor finds.

use model::Point;
use rustc_hash::FxHashMap as HashMap;

use crate::camera::{Camera, Pixel};

/// A marker's box in view pixels.
pub const SIZE: (f64, f64) = (26., 38.);
/// The pin's point: the marker's tip, from the box's top left.
pub const TIP: (f64, f64) = (13., 36.5);
/// The round head, from the tip.
pub const HEAD_ABOVE: f64 = 19.5;
pub const HEAD_RADIUS: f64 = 11.;
/// How much larger a selected marker is drawn.
pub const SELECTED_SCALE: f64 = 1.35;
pub const GROUP_RADIUS: f64 = 13.;

// Pins closer than this many pixels share a marker.
const CELL: f64 = 44.;
// Beyond the shape, so a small pin is easy to hit.
const SLOP: f64 = 2.;

#[derive(Clone, Copy)]
pub struct Marker {
    pub at: Point,
    /// Its pin; the first one when it stands for several.
    pub pin: usize,
    pub count: usize,
    /// Every pin it stands for is found, as `markers` saw them: paint reads it; `hit`'s lifted pin, for input, has false.
    pub found: bool,
}

/// The zoom step pins are grouped for: half-levels, so they do not regroup on every wheel tick.
pub fn step_of(span: f64) -> i32 {
    (span.log2() * 2.).round() as i32
}

/// The span a `step` groups for.
pub fn step_span(step: i32) -> f64 {
    2f64.powf(f64::from(step) / 2.)
}

/// One marker per `CELL` of a view `span` pixels across; one per pin when `apart`.
/// Southern markers come last, so they are drawn over their northern neighbours.
pub fn markers(
    points: impl IntoIterator<Item = Point>,
    shown: impl Fn(usize) -> bool,
    found: impl Fn(usize) -> bool,
    span: f64,
    apart: bool,
) -> Vec<Marker> {
    let mut cells = HashMap::<(i64, i64), usize>::default();
    let mut markers = Vec::<Marker>::new();
    for (index, at) in points.into_iter().enumerate().filter(|(index, _)| shown(*index)) {
        let cell = ((at.x * span / CELL) as i64, (at.y * span / CELL) as i64);
        match cells.get(&cell) {
            Some(&held) if !apart => {
                let marker = &mut markers[held];
                marker.count += 1;
                marker.found = marker.found && found(index);
                let share = 1. / marker.count as f64;
                marker.at.x += (at.x - marker.at.x) * share;
                marker.at.y += (at.y - marker.at.y) * share;
            }
            _ => {
                cells.insert(cell, markers.len());
                markers.push(Marker { at, pin: index, count: 1, found: found(index) });
            }
        }
    }
    markers.sort_by(|a, b| a.at.y.total_cmp(&b.at.y));
    markers
}

/// The topmost marker under `pixel`: a lifted pin, then a group's disc or a pin's head.
/// `lifted` are drawn over the rest, topmost first, with their pin, point and size now.
pub fn hit(markers: &[Marker], lifted: &[(usize, Point, f64)], camera: &Camera, size: Pixel, pixel: Pixel) -> Option<Marker> {
    let on_head = |at, scale| on_head(camera.to_view(at, size), scale, pixel);
    if let Some(&(pin, at, _)) = lifted.iter().find(|&&(_, at, scale)| on_head(at, scale)) {
        return Some(Marker { at, pin, count: 1, found: false });
    }
    markers.iter().rev().copied().find(|marker| {
        if marker.count > 1 {
            let (x, y) = camera.to_view(marker.at, size);
            (x - pixel.0).hypot(y - pixel.1) <= GROUP_RADIUS + SLOP
        } else {
            on_head(marker.at, 1.)
        }
    })
}

/// Whether `pixel` is on the head of a marker `scale` times its size with its tip on `tip`.
pub fn on_head(tip: Pixel, scale: f64, pixel: Pixel) -> bool {
    (tip.0 - pixel.0).hypot(tip.1 - HEAD_ABOVE * scale - pixel.1) <= HEAD_RADIUS * scale + SLOP
}

/// Whether a marker with its tip at `tip` lies wholly off a view `area` pixels across.
/// A selected marker reaches above its tip, and a cluster straddles it.
pub fn off_stage((x, y): Pixel, area: Pixel) -> bool {
    x < -SIZE.0 || y < -GROUP_RADIUS || x > area.0 + SIZE.0 || y > area.1 + SIZE.1 * SELECTED_SCALE
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(x: f64, y: f64) -> Point {
        Point { x, y }
    }

    #[test]
    fn near_pins_share_a_marker_until_the_view_is_close() {
        let pins = [at(0.5, 0.5), at(0.501, 0.5), at(0.9, 0.1), at(0.502, 0.5)];
        let far = markers(pins, |_| true, |_| false, 1024., false);
        let counts: Vec<_> = far.iter().map(|marker| (marker.pin, marker.count)).collect();
        assert_eq!(counts, [(2, 1), (0, 3)]);
        assert!((far[1].at.x - 0.501).abs() < 1e-12);
        assert_eq!(markers(pins, |_| true, |_| false, 1024. * 256., false).len(), 4);
        assert_eq!(markers(pins, |_| true, |_| false, 1024., true).len(), 4);
        assert_eq!(markers(pins, |index| pins[index].x > 0.8, |_| false, 1024., false).len(), 1);
    }

    #[test]
    fn a_group_is_found_only_when_all_its_pins_are() {
        let pins = [at(0.5, 0.5), at(0.501, 0.5), at(0.9, 0.1)];
        let found = |all: bool| move |index: usize| all || index == 0;
        let group = |all| markers(pins, |_| true, found(all), 1024., false).into_iter().find(|marker| marker.count == 2).unwrap();
        assert!(!group(false).found, "one of its two pins is not found");
        assert!(group(true).found);
    }

    #[test]
    fn the_cursor_finds_the_marker_under_it() {
        let pins = [at(0.5, 0.5), at(0.6, 0.5)];
        let (camera, size) = (Camera::new(at(0.5, 0.5), 1000., 0.), (400., 400.));
        let markers = markers(pins, |_| true, |_| false, camera.span, false);
        // The second pin's tip is at (300, 200), its head 19.5 px above.
        assert_eq!(hit(&markers, &[], &camera, size, (303., 182.)).map(|marker| marker.pin), Some(1));
        assert!(hit(&markers, &[], &camera, size, (300., 215.)).is_none());
        assert!(hit(&markers, &[], &camera, size, (250., 200.)).is_none());
        // The selected pin is drawn over its neighbour, so it takes the click.
        assert_eq!(hit(&markers, &[(7, pins[1], 1.35)], &camera, size, (303., 182.)).map(|marker| marker.pin), Some(7));
    }

    #[test]
    fn the_zoom_step_is_a_half_level() {
        assert_eq!(step_of(1024.), 20);
        assert_eq!(step_of(1024. * 1.1), 20);
        assert_eq!(step_of(1024. * 1.5), 21);
        assert!((step_span(21) - 1024. * 2f64.sqrt()).abs() < 1e-9);
    }

    #[test]
    fn a_marker_far_from_the_view_is_off_stage() {
        let area = (400., 300.);
        assert!(!off_stage((200., 150.), area));
        assert!(off_stage((-30., 150.), area));
        assert!(off_stage((200., 300. + 52.), area));
        assert!(!off_stage((200., 300. + 50.), area));
    }
}
