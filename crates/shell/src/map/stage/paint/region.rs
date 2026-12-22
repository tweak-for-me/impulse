//! The map's regions: their outlines, and the hovered one's fill.

use client::map::state::View;
use gpui_kit::{Bounds, Hsla, Path, PathBuilder, Pixels, Point, Window, px, rgb};
use model::Map;

use super::{place, shows};
use crate::map::stage::{Stage, camera::Camera};

// Opacity of a region's fill while hovered, and of its outline at rest.
const FILL: f32 = 0.16;
const LINE: f32 = 0.7;

impl Stage {
    /// The regions shown at `zoom` and not hidden: outlined, the hovered one filled too.
    pub(super) fn paint_regions(&mut self, map: &Map, view: &View, camera: &Camera, zoom: f32, window: &mut Window) {
        let (origin, area) = (self.bounds.origin, self.size());
        for (index, region) in visible_regions(&map.regions, view, zoom) {
            let Some(extents) = self.shown.regions.get(index) else { continue };
            // A miter (lyon's limit is 4) reaches up to twice the stroke's width past a corner.
            let (hovered, pad) = (self.shown.hovered_region == Some(index), f64::from(region.thickness) * 2.);
            let seen = self.bounds.dilate(px(pad as f32));
            // An outline is tessellated anew each frame: only what reaches the view.
            for (ring, extent) in region.outlines.iter().zip(extents) {
                let Some((low, high)) = *extent else { continue };
                let ((left, top), (right, bottom)) = camera.view_box(low, high, area);
                if right < -pad || bottom < -pad || left > area.0 + pad || top > area.1 + pad {
                    continue;
                }
                self.corners.clear();
                self.corners.extend(ring.iter().map(|at| place(origin, camera.to_view(*at, area))));
                if hovered && let Some(fill) = path(&self.corners, PathBuilder::fill()) {
                    window.paint_path(fill, Hsla { a: FILL, ..rgb(region.color).into() });
                }
                if let Some(outline) = outline(&self.corners, seen, px(region.thickness)) {
                    window.paint_path(outline, Hsla { a: if hovered { 1. } else { LINE }, ..rgb(region.color).into() });
                }
            }
        }
    }
}

pub(in crate::map::stage) fn visible_regions<'a>(
    regions: &'a [model::Region],
    view: &'a View,
    zoom: f32,
) -> impl Iterator<Item = (usize, &'a model::Region)> {
    let regions = if view.look.regions { regions } else { &[] };
    regions.iter().enumerate().filter(move |(_, region)| shows(region.zoom, zoom) && !view.filters.hidden_regions.contains(&region.id))
}

/// The closed line through `corners`, but for the stretches that miss `seen`.
fn outline(corners: &[Point<Pixels>], seen: Bounds<Pixels>, width: Pixels) -> Option<Path> {
    let Some(sides) = sides(corners, seen) else { return path(corners, PathBuilder::stroke(width)) };
    let mut line = None;
    for (at, begins) in sides {
        let line = line.get_or_insert_with(|| PathBuilder::stroke(width));
        if begins {
            line.move_to(corners[at]);
        }
        line.line_to(corners[(at + 1) % corners.len()]);
    }
    line?.build().ok()
}

/// The sides of the ring of `corners` that reach `seen`: the corner each begins at, and whether a stretch does. `None`:
/// all of them do.
fn sides(corners: &[Point<Pixels>], seen: Bounds<Pixels>) -> Option<impl Iterator<Item = (usize, bool)>> {
    let shown = move |at: usize| {
        let (from, to) = (corners[at % corners.len()], corners[(at + 1) % corners.len()]);
        seen.intersects(&Bounds::from_corners(from.min(&to), from.max(&to)))
    };
    // From one that misses it: a stretch then never begins or ends where it can be seen.
    let missed = (0..corners.len()).find(|&at| !shown(at))?;
    let rest = missed + 1..missed + corners.len();
    Some(rest.filter(move |&at| shown(at)).map(move |at| (at % corners.len(), !shown(at - 1))))
}

fn path(corners: &[Point<Pixels>], mut builder: PathBuilder) -> Option<Path> {
    let (first, rest) = corners.split_first()?;
    builder.move_to(*first);
    rest.iter().for_each(|corner| builder.line_to(*corner));
    builder.close();
    builder.build().ok()
}

#[cfg(test)]
mod tests {
    use gpui_kit::{point, size};

    use super::*;

    #[test]
    fn region_hits_and_paint_share_zoom_limits_and_hidden_ids() {
        let mut view = View::default();
        let region = model::Region { id: "a".into(), name: "A".into(), color: 0, thickness: 1., outlines: vec![], zoom: (2., 4.) };
        let visible = |view: &View, zoom| visible_regions(std::slice::from_ref(&region), view, zoom).next().is_some();
        view.look.regions = false;
        assert!(!visible(&view, 3.));
        view.look.regions = true;
        assert!(!visible(&view, 1.99));
        assert!(visible(&view, 2.));
        assert!(visible(&view, 4.));
        assert!(!visible(&view, 4.01));
        view.filters.hidden_regions.insert(region.id.clone());
        assert!(!visible(&view, 3.));
    }

    #[test]
    fn an_outline_is_drawn_only_where_it_reaches_the_view() {
        let ring = [(0., 0.), (100., 0.), (100., 100.), (0., 100.)].map(|(x, y)| point(px(x), px(y)));
        let drawn = |left, top, width, height| {
            let seen = Bounds::new(point(px(left), px(top)), size(px(width), px(height)));
            sides(&ring, seen).map(|sides| sides.collect::<Vec<_>>())
        };
        assert_eq!(drawn(-5., -5., 110., 110.), None, "whole, it is closed");
        assert_eq!(drawn(40., 40., 20., 20.), Some(vec![]), "a view inside the region");
        assert_eq!(drawn(90., -5., 20., 20.), Some(vec![(0, true), (1, false)]), "a corner on the view is joined");
        assert_eq!(drawn(-5., -5., 20., 20.), Some(vec![(3, true), (0, false)]), "so is the one the ring begins at");
        assert_eq!(drawn(-5., 40., 110., 20.), Some(vec![(1, true), (3, true)]), "apart, two lines");
    }
}
