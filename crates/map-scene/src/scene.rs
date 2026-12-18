//! The scene one view draws: pins grouped once per zoom step, a frame's visible markers and tiles, and picking.
//!
//! A host loads the pins when its content changes, then asks for a frame per camera. A frame fills two flat arrays the
//! host reads in place; nothing is allocated per pin once their buffers have grown.

use model::Point;

use crate::camera::{Camera, Pixel};
use crate::pins::{self, Marker};

/// Most pins a scene holds; more are refused, never dropped silently.
pub const MAX_PINS: usize = 1 << 18;
/// Most tiles a frame lists; a level that needs more lists none (the host picked the level for the wrong span).
pub const MAX_TILES: usize = 4096;
/// Deepest tile level; a tile index is a `u32`.
pub const MAX_LEVEL: u8 = model::Tiles::MAX_ZOOM;
// Beyond any screen: keeps the arithmetic finite.
const MAX_SIDE: f64 = 16384.;
const SPANS: (f64, f64) = (1e-3, 1e12);

/// Numbers per marker in `markers()`: index, x, y, count, found.
pub const MARKER_STRIDE: usize = 5;
/// Numbers per tile in `tiles()`: column, row, left, top, right, bottom.
pub const TILE_STRIDE: usize = 6;

/// The markers for one zoom step: membership depends on the step and `apart`, never on where the camera is.
struct Grouped {
    step: i32,
    apart: bool,
    markers: Vec<Marker>,
    cells: rustc_hash::FxHashMap<(i64, i64), Vec<usize>>,
    candidates: Vec<usize>,
}

impl Grouped {
    fn cell(&self, coord: f64) -> i64 {
        (coord * pins::step_span(self.step) / 256.).floor() as i64
    }

    fn new(step: i32, apart: bool, markers: Vec<Marker>) -> Self {
        let mut group = Self { step, apart, markers, cells: Default::default(), candidates: Vec::new() };
        for (index, marker) in group.markers.iter().enumerate() {
            let key = (group.cell(marker.at.x), group.cell(marker.at.y));
            group.cells.entry(key).or_default().push(index);
        }
        group
    }

    fn cull(&mut self, camera: Camera, size: Pixel) {
        let margin = 2. * pins::SIZE.1 * pins::SELECTED_SCALE;
        let (dx, dy) = camera.reach((size.0 + margin, size.1 + margin));
        let Point { x, y } = camera.center;
        self.candidates.clear();
        for row in self.cell(y - dy)..=self.cell(y + dy) {
            for col in self.cell(x - dx)..=self.cell(x + dx) {
                if let Some(cell) = self.cells.get(&(col, row)) {
                    self.candidates.extend_from_slice(cell);
                }
            }
        }
        // Picking and painting share the original south-last order across cells.
        self.candidates.sort_unstable();
    }
}

pub struct Scene {
    points: Vec<Point>,
    found: Vec<bool>,
    grouped: Option<Grouped>,
    camera: Camera,
    size: Pixel,
    // The last frame's markers, in drawing order: what `hit` tests is what was drawn.
    visible: Vec<Marker>,
    markers: Vec<f64>,
    tiles: Vec<f64>,
    pair: [f64; 2],
    input: Vec<f64>,
}

impl Default for Scene {
    fn default() -> Self {
        Self {
            points: Vec::new(),
            found: Vec::new(),
            grouped: None,
            camera: Camera::new(Point { x: 0.5, y: 0.5 }, 1024., 0.),
            size: (0., 0.),
            visible: Vec::new(),
            markers: Vec::new(),
            tiles: Vec::new(),
            pair: [0.; 2],
            input: Vec::new(),
        }
    }
}

fn finite(value: f64, otherwise: f64) -> f64 {
    if value.is_finite() { value } else { otherwise }
}

impl Scene {
    /// Replaces the pins with `x, y, found` triples (a pin's index is its place in them; a trailing part of a triple is
    /// ignored). A pin with a coordinate that is not a number is kept but never shown. Errs past `MAX_PINS`.
    pub fn set_pins(&mut self, triples: &[f64]) -> Result<(), usize> {
        let count = triples.len() / 3;
        if count > MAX_PINS {
            return Err(count);
        }
        self.points.clear();
        self.found.clear();
        for triple in triples.as_chunks::<3>().0 {
            self.points.push(Point { x: triple[0], y: triple[1] });
            self.found.push(triple[2] != 0.);
        }
        self.grouped = None;
        self.visible.clear();
        Ok(())
    }

    /// A buffer of `pins` triples for the host to fill, then `load_input`; at most `MAX_PINS` of them.
    pub fn input(&mut self, pins: usize) -> &mut Vec<f64> {
        self.input.clear();
        self.input.resize(pins.min(MAX_PINS) * 3, 0.);
        &mut self.input
    }

    /// `set_pins` of the first `pins` triples of `input`.
    pub fn load_input(&mut self, pins: usize) {
        let input = std::mem::take(&mut self.input);
        let held = (input.len() / 3).min(pins);
        // `input` is at most `MAX_PINS` long, so this holds.
        let _ = self.set_pins(&input[..held * 3]);
    }

    /// Sets the camera and lists what is on the view. `level` is the tile level to lay, `apart` shows every pin alone.
    /// Returns the markers' and the tiles' numbers; both are read through `markers()` and `tiles()` until the next call.
    #[expect(clippy::too_many_arguments, reason = "the camera, the view and the two ways the host asks")]
    pub fn frame(&mut self, x: f64, y: f64, span: f64, angle: f64, width: f64, height: f64, level: f64, apart: bool) {
        let side = |value: f64| finite(value, 0.).clamp(0., MAX_SIDE);
        self.size = (side(width), side(height));
        let span = finite(span, 1024.).clamp(SPANS.0, SPANS.1);
        self.camera = Camera::new(Point { x: finite(x, 0.5), y: finite(y, 0.5) }, span, finite(angle, 0.));
        self.markers.clear();
        self.tiles.clear();
        self.visible.clear();
        self.place_markers(apart);
        self.place_tiles(level.clamp(0., f64::from(MAX_LEVEL)) as u8);
    }

    fn place_markers(&mut self, apart: bool) {
        let step = pins::step_of(self.camera.span);
        if self.grouped.as_ref().is_none_or(|held| held.step != step || held.apart != apart) {
            let (points, found) = (&self.points, &self.found);
            let shown = |index: usize| points[index].x.is_finite() && points[index].y.is_finite();
            let markers = pins::markers(points.iter().copied(), shown, |index| found[index], pins::step_span(step), apart);
            self.grouped = Some(Grouped::new(step, apart, markers));
        }
        let Some(grouped) = &mut self.grouped else { return };
        grouped.cull(self.camera, self.size);
        for &index in &grouped.candidates {
            let marker = &grouped.markers[index];
            let (x, y) = self.camera.to_view(marker.at, self.size);
            if pins::off_stage((x, y), self.size) {
                continue;
            }
            self.visible.push(*marker);
            self.markers.extend([marker.pin as f64, x, y, marker.count as f64, f64::from(u8::from(marker.found))]);
        }
    }

    fn place_tiles(&mut self, level: u8) {
        let (columns, rows) = self.camera.tiles(level, self.size);
        let wanted = columns.clone().count() as u64 * rows.clone().count() as u64;
        if wanted > MAX_TILES as u64 {
            return;
        }
        for row in rows {
            for column in columns.clone() {
                if self.camera.sees(level, column, row, self.size) {
                    let [left, top, right, bottom] = self.camera.tile(level, column, row, self.size);
                    self.tiles.extend([f64::from(column), f64::from(row), left, top, right, bottom]);
                }
            }
        }
    }

    /// The last frame's markers: `MARKER_STRIDE` numbers each, in drawing order.
    pub fn markers(&self) -> &[f64] {
        &self.markers
    }

    /// The last frame's tiles: `TILE_STRIDE` numbers each.
    pub fn tiles(&self) -> &[f64] {
        &self.tiles
    }

    /// The pin of the topmost marker under the view pixel, as the last frame drew it: the first pin of a group.
    pub fn hit(&self, x: f64, y: f64) -> Option<usize> {
        pins::hit(&self.visible, &[], &self.camera, self.size, (x, y)).map(|marker| marker.pin)
    }

    /// A plane point on the last frame's view, in pixels.
    pub fn project(&mut self, x: f64, y: f64) -> [f64; 2] {
        let (x, y) = self.camera.to_view(Point { x, y }, self.size);
        self.pair = [x, y];
        self.pair
    }

    /// The plane point under a pixel of the last frame's view.
    pub fn unproject(&mut self, x: f64, y: f64) -> [f64; 2] {
        let at = self.camera.to_plane((x, y), self.size);
        self.pair = [at.x, at.y];
        self.pair
    }

    pub fn pair(&self) -> &[f64; 2] {
        &self.pair
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_turned_frame_visits_nearby_cells_in_paint_order_only() {
        let mut scene = Scene::default();
        let points: Vec<_> = (0..10_000).flat_map(|i| [f64::from(i % 100) / 100., f64::from(i / 100) / 100., 0.]).collect();
        scene.set_pins(&points).unwrap();
        for angle in [0., 0.57, 1.57, 2.3] {
            scene.frame(0.501, 0.495, 20_000., angle, 390., 844., 5., true);
            let group = scene.grouped.as_ref().unwrap();
            assert!(group.candidates.len() < 100);
            let visible = group.markers.iter().filter(|m| !pins::off_stage(scene.camera.to_view(m.at, scene.size), scene.size));
            assert!(visible.map(|m| m.pin).eq(scene.visible.iter().map(|m| m.pin)));
        }
    }
}
