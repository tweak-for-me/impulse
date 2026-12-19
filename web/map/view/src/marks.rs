use std::sync::Arc;

use gpui::{App, Bounds, Corners, DevicePixels, Pixels, RenderImage, SharedString, SvgSize, Window, point, px, rgb, size};
use model::{Pin, Point};

use crate::{
    PaintLook, Stats, area,
    camera::{Camera, Pixel},
    font,
    label::{LabelStyle, group, text},
    markers::{Emblem, HEAD_ABOVE, Look, Marker, MarkerPalette, SIZE, TIP, ink, marker_svg},
    pins,
};

const PINS: usize = 10_000;
const FIRST: u8 = 3;
const LAST: u8 = 8;
const LABELS: [(f64, f64, &str); 5] =
    [(0.5, 0.476, "Northbank"), (0.491, 0.548, "Залив"), (0.527, 0.567, "青葉"), (0.527, 0.429, "Højbro"), (0.412, 0.41, "Mont Est")];

struct Kind {
    color: u32,
    glyph: &'static str,
    category: &'static str,
    name: &'static str,
    hint: &'static str,
}

const KINDS: [Kind; 4] = [
    Kind {
        color: 0xffab55,
        glyph: "M0 .2H1V.45H.6V.38H.4V.45H0ZM0 .55H.4V.65H.6V.55H1V.9H0Z",
        category: "Treasure",
        name: "Supply cache",
        hint: "Look under the broken stairs. The chest is tucked behind a stack of crates.",
    },
    Kind {
        color: 0x71bffc,
        glyph: "M0 .9L.4 .1 .62 .54 .78 .3 1 .9Z",
        category: "Landmark",
        name: "Cliff lookout",
        hint: "Follow the narrow path uphill from the old bridge. The last ledge is easy to miss.",
    },
    Kind {
        color: 0x54e3b1,
        glyph: "M.5 0L1 .5 .5 1 0 .5Z",
        category: "Collectible",
        name: "Ancient shard",
        hint: "Inside the archway, just above the waterline. Approach from the east at low tide.",
    },
    Kind {
        color: 0xf28d94,
        glyph: "M0 .45L.5 0 1 .45H.9V1H.6V.65H.4V1H.1V.45Z",
        category: "Shelter",
        name: "Ranger station",
        hint: "The front door is locked. Climb through the window facing the trail to reach the rest point.",
    },
];

fn fixture() -> Vec<Pin> {
    let mut seed = 13u32;
    (0..PINS)
        .map(|i| {
            // A full-period permutation of the last level: every group can split.
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            let coord = |bits: u32| (f64::from(bits & 255) + 0.25 + f64::from((bits >> 16) & 255) / 512.) / 256.;
            let k = (seed >> 16) as usize % KINDS.len();
            let kind = &KINDS[k];
            Pin {
                id: i.to_string(),
                at: Point { x: coord(seed), y: coord(seed >> 8) },
                name: format!("{} #{}", kind.name, i + 1),
                description: kind.hint.into(),
                group: (k, 0),
                image: None,
                video: None,
                position: None,
                level: None,
            }
        })
        .collect()
}

#[derive(Clone, Copy)]
struct Cell {
    marker: pins::Marker,
    found: usize,
}

fn span(level: u8) -> f64 {
    pins::CELL * f64::from(1u32 << level)
}

fn slot(level: u8, at: Point) -> usize {
    let (x, y) = pins::cell(at, span(level));
    ((y as usize) << level) + x as usize
}

struct Index {
    pins: Vec<Pin>,
    levels: Vec<Vec<Option<Cell>>>,
}

impl Index {
    fn new() -> Self {
        let pins = fixture();
        let levels = (FIRST..=LAST)
            .map(|level| {
                let mut cells = vec![None; 1 << (2 * level)];
                for marker in pins::markers(&pins, |_| true, |_| false, span(level), false) {
                    cells[slot(level, pins[marker.pin].at)] = Some(Cell { marker, found: 0 });
                }
                cells
            })
            .collect();
        Self { pins, levels }
    }

    fn found(&self, pin: usize) -> bool {
        self.levels.last().unwrap()[slot(LAST, self.pins[pin].at)].unwrap().marker.found
    }

    fn toggle(&mut self, pin: usize) {
        let found = self.found(pin);
        for (level, cells) in (FIRST..).zip(&mut self.levels) {
            let cell = cells[slot(level, self.pins[pin].at)].as_mut().unwrap();
            if found {
                cell.found -= 1;
            } else {
                cell.found += 1;
            }
            cell.marker.found = cell.found == cell.marker.count;
        }
    }

    fn visible(&self, camera: Camera, area: Pixel, selected: Option<usize>, out: &mut Vec<pins::Marker>) -> usize {
        out.clear();
        // Camera rounds to the nearest level. Round down to keep touch cells at least CELL wide.
        let level = camera.level(pins::CELL * std::f64::consts::SQRT_2, &(FIRST..=LAST));
        let cells = &self.levels[(level - FIRST) as usize];
        let (columns, rows) = camera.tiles(level, (area.0 + 80., area.1 + 80.));
        let mut visited = 0;
        for row in rows {
            for col in columns.clone() {
                visited += 1;
                let Some(cell) = cells[((row << level) + col) as usize] else { continue };
                let marker = cell.marker;
                if marker.count == 1 && Some(marker.pin) == selected {
                    continue;
                }
                let (x, y) = camera.to_view(marker.at, area);
                if x >= -16. && x < area.0 + 16. && y >= -16. && y < area.1 + SIZE.1 {
                    out.push(marker);
                }
            }
        }
        out.sort_unstable_by(|a, b| a.at.y.total_cmp(&b.at.y).then(a.pin.cmp(&b.pin)));
        visited
    }
}

pub struct Card {
    pub id: SharedString,
    pub name: SharedString,
    pub category: &'static str,
    pub description: SharedString,
    pub color: u32,
    pub glyph: Arc<RenderImage>,
    pub found: bool,
    pub tracked: bool,
}

struct Art {
    badge: Arc<RenderImage>,
    pins: [Arc<RenderImage>; 4],
}

struct Projection {
    camera: Camera,
    size: Pixel,
    selected: Option<usize>,
}

pub(crate) struct Marks {
    index: Index,
    painted: Option<Projection>,
    visible: Vec<pins::Marker>,
    // Slots are stable for the lifetime of this immutable fixture.
    pub selected: Option<usize>,
    pub tracked: Option<usize>,
    art: [Art; KINDS.len()],
    player: Arc<RenderImage>,
    counts: Vec<SharedString>,
    look: PaintLook,
}

fn sprite(svg: &str, w: i32, h: i32, cx: &App) -> Arc<RenderImage> {
    let renderer = cx.svg_renderer();
    let parsed = renderer.parse_svg(svg.as_bytes()).expect("fixture SVG");
    renderer.render_parsed(&parsed, SvgSize::ExactSize(size(DevicePixels(w * 3), DevicePixels(h * 3)))).expect("fixture sprite")
}

impl Marks {
    pub fn new(palette: MarkerPalette, cx: &App) -> Self {
        let index = Index::new();
        let max = index.levels.iter().flatten().flatten().map(|cell| cell.marker.count).max().unwrap();
        let art = KINDS.map(|kind| {
            let svg = format!(
                r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 1 1"><path fill="#{:06x}" d="{}"/></svg>"##,
                ink(kind.color, palette),
                kind.glyph
            );
            let pins = std::array::from_fn(|i| {
                let look = if i >= 2 { Look::Selected } else { Look::Plain };
                let marker = Marker { look, fill: kind.color, found: i % 2 == 1, level: None };
                let svg = marker_svg(marker, Emblem::Glyph(kind.glyph), palette);
                sprite(&svg, SIZE.0 as i32, SIZE.1 as i32, cx)
            });
            Art { badge: sprite(&svg, 20, 20, cx), pins }
        });
        let player = sprite(
            r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 44 44"><circle cx="22" cy="22" r="21" fill="#092a3a" stroke="#fff"/><path fill="#4df1c1" d="M22 6L36 35 22 28 8 35Z"/></svg>"##,
            44,
            44,
            cx,
        );
        Self {
            index,
            painted: None,
            visible: Vec::new(),
            selected: None,
            tracked: None,
            art,
            player,
            counts: (0..=max).map(|n| n.to_string().into()).collect(),
            look: PaintLook { font: font("Exo 2"), shadow: rgb(palette.dark).into(), palette, count_size: px(12.) },
        }
    }

    pub fn id(&self, pin: usize) -> &str {
        &self.index.pins[pin].id
    }

    pub fn card(&self) -> Option<Card> {
        let slot = self.selected?;
        let pin = &self.index.pins[slot];
        let kind = &KINDS[pin.group.0];
        Some(Card {
            id: pin.id.clone().into(),
            name: pin.name.clone().into(),
            category: kind.category,
            description: pin.description.clone().into(),
            color: kind.color,
            glyph: self.art[pin.group.0].badge.clone(),
            found: self.index.found(slot),
            tracked: self.tracked == Some(slot),
        })
    }

    pub fn toggle_found(&mut self, pin: usize) {
        self.index.toggle(pin);
    }

    pub fn hit(&self, at: Pixel) -> Option<pins::Marker> {
        let frame = self.painted.as_ref()?;
        let lifted = frame.selected.map(|id| (id, self.index.pins[id].at, Look::Selected.scale()));
        pins::hit(&self.visible, lifted.as_slice(), &frame.camera, frame.size, at)
    }

    pub fn sample(&self, cluster: bool) -> Option<Pixel> {
        let &Projection { camera, size, .. } = self.painted.as_ref()?;
        self.visible.iter().rev().find_map(|m| {
            let (x, y) = camera.to_view(m.at, size);
            let y = if cluster { y } else { y - HEAD_ABOVE };
            let clear = (x - size.0 / 2.).hypot(y - size.1 / 2.) > 45.;
            (cluster == (m.count > 1) && x > 30. && x < size.0 - 30. && y > 95. && y < size.1 * 0.57 && clear).then_some((x, y))
        })
    }

    pub fn paint(&mut self, camera: Camera, bounds: Bounds<Pixels>, stats: &mut Stats, window: &mut Window, cx: &mut App) {
        let size_px = area(bounds);
        let at = |(x, y): Pixel| bounds.origin + point(px(x as f32), px(y as f32));
        let region = LabelStyle { height: px(17.), color: rgb(0xffffff).into(), shadow: true };
        for (x, y, title) in LABELS {
            text(title.into(), at(camera.to_view(Point { x, y }, size_px)), region, &self.look, window, cx);
        }
        self.painted = Some(Projection { camera, size: size_px, selected: self.selected });
        stats.candidates = self.index.visible(camera, size_px, self.selected, &mut self.visible);
        stats.markers = self.visible.len();
        let paint_pin = |id: usize, tip: Pixel, selected: bool, found: bool, window: &mut Window| {
            let scale = if selected { Look::Selected.scale() } else { 1. };
            let corner = at((tip.0 - TIP.0 * scale, tip.1 - TIP.1 * scale));
            let rect = Bounds::new(corner, size(px((SIZE.0 * scale) as f32), px((SIZE.1 * scale) as f32)));
            let art = &self.art[self.index.pins[id].group.0];
            let image = art.pins[usize::from(selected) * 2 + usize::from(found)].clone();
            let _ = window.paint_image(rect, rect, Corners::default(), image, 0, false);
        };
        for m in &self.visible {
            let tip = camera.to_view(m.at, size_px);
            if m.count == 1 {
                paint_pin(m.pin, tip, false, m.found, window);
            } else {
                let color = KINDS[self.index.pins[m.pin].group.0].color;
                group(at(tip), self.counts[m.count].clone(), color, m.found, &self.look, window, cx);
            }
        }
        let player = at(camera.to_view(Point { x: 0.5, y: 0.5 }, size_px));
        let rect = Bounds::new(player - point(px(22.), px(22.)), size(px(44.), px(44.)));
        let _ = window.paint_image(rect, rect, Corners::default(), self.player.clone(), 0, false);
        if let Some(id) = self.selected {
            paint_pin(id, camera.to_view(self.index.pins[id].at, size_px), true, self.index.found(id), window);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_dense_pan_only_visits_viewport_cells() {
        let mut index = Index::new();
        for level in &index.levels {
            assert_eq!(level.iter().flatten().map(|cell| cell.marker.count).sum::<usize>(), PINS);
        }
        assert_eq!(index.levels.last().unwrap().iter().flatten().count(), PINS);
        let mut visible = Vec::new();
        for angle in [0., 0.7] {
            let cam = Camera::new(Point { x: 0.5, y: 0.5 }, 4096., angle);
            let visits = index.visible(cam, (390., 844.), None, &mut visible);
            assert!(visible.len() > 40 && visits < 400, "{} drawn from {visits}", visible.len());
            assert!(visible.is_sorted_by_key(|m| m.at.y.to_bits()));
        }
        for pin in 0..PINS {
            index.toggle(pin);
        }
        assert!(index.levels.iter().flatten().flatten().all(|c| c.marker.found));
        index.toggle(7);
        for cells in &index.levels {
            assert_eq!(cells.iter().flatten().filter(|c| !c.marker.found).count(), 1);
        }
    }
}
