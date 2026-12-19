use std::sync::Arc;

use gpui::{App, Bounds, Corners, DevicePixels, Pixels, RenderImage, SharedString, SvgSize, Window, point, px, quad, rgb, size};
use model::Point;

use crate::{
    PaintLook, Stats, area,
    camera::{Camera, Pixel},
    font,
    label::{LabelStyle, text},
};

const PINS: usize = 10_000;
const FIRST: u8 = 3;
const LAST: u8 = 8;
const TINT: [u32; 4] = [0xffab55, 0x71bffc, 0x54e3b1, 0xf28d94];
const LABELS: [(f64, f64, &str); 5] =
    [(0.5, 0.476, "Northbank"), (0.491, 0.548, "Залив"), (0.527, 0.567, "青葉"), (0.527, 0.429, "Højbro"), (0.412, 0.41, "Mont Est")];

#[derive(Clone, Copy)]
struct Cell {
    at: Point,
    count: usize,
    kind: usize,
}

struct Index {
    levels: Vec<Vec<Cell>>,
}

impl Index {
    fn new() -> Self {
        let mut seed = 13u32;
        let mut random = || {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            f64::from(seed) / (f64::from(u32::MAX) + 1.)
        };
        let mut levels: Vec<_> =
            (FIRST..=LAST).map(|level| vec![Cell { at: Point { x: 0., y: 0. }, count: 0, kind: 0 }; 1 << (2 * level)]).collect();
        for i in 0..PINS {
            let p = Point { x: random(), y: random() };
            for (level, cells) in (FIRST..).zip(&mut levels) {
                let n = 1usize << level;
                let index = |v: f64| (v * n as f64) as usize;
                let cell = &mut cells[index(p.y) * n + index(p.x)];
                cell.count += 1;
                cell.kind = i % TINT.len();
                cell.at.x += (p.x - cell.at.x) / cell.count as f64;
                cell.at.y += (p.y - cell.at.y) / cell.count as f64;
            }
        }
        Self { levels }
    }

    fn visible(&self, camera: Camera, area: Pixel, mut draw: impl FnMut(Cell, Pixel)) -> usize {
        let level = camera.level(51., &(FIRST..=LAST));
        let cells = &self.levels[(level - FIRST) as usize];
        let (columns, rows) = camera.tiles(level, (area.0 + 80., area.1 + 80.));
        let mut visited = 0;
        for row in rows {
            for col in columns.clone() {
                visited += 1;
                let cell = cells[((row << level) + col) as usize];
                if cell.count == 0 {
                    continue;
                }
                let (x, y) = camera.to_view(cell.at, area);
                if x >= -16. && x < area.0 + 16. && y >= -16. && y < area.1 + 38. {
                    draw(cell, (x, y));
                }
            }
        }
        visited
    }
}

pub(crate) struct Marks {
    index: Index,
    pins: [Arc<RenderImage>; 4],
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
    pub fn new(cx: &App) -> Self {
        let index = Index::new();
        let max = index.levels.iter().flatten().map(|cell| cell.count).max().unwrap();
        let icons = ["M6 8h12v9H6zM6 11h12M11 10v3h2v-3", "M4 16l6-10 4 7 2-3 4 6z", "M12 5l6 7-6 7-6-7z", "M7 18v-8l5-4 5 4v8zM12 14v4"];
        let pins = std::array::from_fn(|i| {
            let svg = format!(
                r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="-1 -1 26 34"><path fill="#{:06x}" stroke="#efffff" d="M12 31S1 20 1 12a11 11 0 0122 0C23 20 12 31 12 31Z"/><path fill="none" stroke="#0b2632" stroke-width="1.8" stroke-linejoin="round" d="{}"/></svg>"##,
                TINT[i], icons[i]
            );
            sprite(&svg, 26, 34, cx)
        });
        let player = sprite(
            r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 44 44"><circle cx="22" cy="22" r="21" fill="#092a3a" stroke="#fff"/><path fill="#4df1c1" d="M22 6L36 35 22 28 8 35Z"/></svg>"##,
            44,
            44,
            cx,
        );
        Self {
            index,
            pins,
            player,
            counts: (0..=max).map(|n| n.to_string().into()).collect(),
            look: PaintLook { font: font("Exo 2"), shadow: rgb(0x071d23).into() },
        }
    }

    pub fn images(&self) -> impl Iterator<Item = &Arc<RenderImage>> {
        self.pins.iter().chain([&self.player])
    }

    pub fn paint(&self, camera: Camera, bounds: Bounds<Pixels>, stats: &mut Stats, window: &mut Window, cx: &mut App) {
        let size_px = area(bounds);
        let at = |(x, y): Pixel| bounds.origin + point(px(x as f32), px(y as f32));
        let region = LabelStyle { height: px(17.), color: rgb(0xffffff).into(), shadow: true };
        for (x, y, title) in LABELS {
            text(title.into(), at(camera.to_view(Point { x, y }, size_px)), region, &self.look, window, cx);
        }
        let number = LabelStyle { height: px(12.), color: rgb(0xffffff).into(), shadow: false };
        let mut markers = 0;
        stats.candidates = self.index.visible(camera, size_px, |cell, tip| {
            markers += 1;
            let center = at(tip);
            if cell.count == 1 {
                let rect = Bounds::new(center - point(px(13.), px(32.)), size(px(26.), px(34.)));
                let _ = window.paint_image(rect, rect, Corners::default(), self.pins[cell.kind].clone(), 0, false);
            } else {
                let rect = Bounds::new(center - point(px(13.), px(13.)), size(px(26.), px(26.)));
                window.paint_quad(quad(rect, px(13.), rgb(0x102934), px(1.5), rgb(TINT[cell.kind]), Default::default()));
                text(self.counts[cell.count].clone(), center, number, &self.look, window, cx);
            }
        });
        stats.markers = markers;
        let player = at(camera.to_view(Point { x: 0.5, y: 0.5 }, size_px));
        let rect = Bounds::new(player - point(px(22.), px(22.)), size(px(44.), px(44.)));
        let _ = window.paint_image(rect, rect, Corners::default(), self.player.clone(), 0, false);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_dense_pan_only_visits_viewport_cells() {
        let index = Index::new();
        for level in &index.levels {
            assert_eq!(level.iter().map(|cell| cell.count).sum::<usize>(), PINS);
        }
        for angle in [0., 0.7] {
            let cam = Camera::new(Point { x: 0.5, y: 0.5 }, 4096., angle);
            let mut visible = 0;
            let visits = index.visible(cam, (390., 844.), |_, _| visible += 1);
            assert!(visible > 40 && visits < 400);
        }
    }
}
