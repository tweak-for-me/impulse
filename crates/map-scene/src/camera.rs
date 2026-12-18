//! Where the map is looked at from: plane points to view pixels and back.

use std::ops::RangeInclusive;

use model::Point;

/// A pixel of the view, from its top left.
pub type Pixel = (f64, f64);

// Seconds a glide takes to cover about two thirds of what is left.
const GLIDE: f64 = 0.07;
// A glide the view's bounds hold back from its end stops after this long.
const GLIDE_MOST: f64 = 1.;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Camera {
    pub center: Point,
    /// Pixels across the whole plane.
    pub span: f64,
    // The map's turn clockwise on the view about its middle, as its sine and cosine: worked out once, not per point.
    turn: (f64, f64),
}

impl Camera {
    pub fn new(center: Point, span: f64, angle: f64) -> Self {
        Self { center, span, turn: angle.sin_cos() }
    }

    /// The map's turn clockwise on the view, in radians.
    pub fn angle(self) -> f64 {
        self.turn.0.atan2(self.turn.1)
    }

    pub fn set_angle(&mut self, angle: f64) {
        self.turn = angle.sin_cos();
    }

    /// The same view, not turned: where tiles are laid before the turn.
    pub fn upright(self) -> Self {
        Self { turn: (0., 1.), ..self }
    }

    pub fn to_view(self, at: Point, size: Pixel) -> Pixel {
        let (x, y) = self.turned(((at.x - self.center.x) * self.span, (at.y - self.center.y) * self.span), 1.);
        (x + size.0 / 2., y + size.1 / 2.)
    }

    pub fn to_plane(self, pixel: Pixel, size: Pixel) -> Point {
        let (x, y) = self.turned((pixel.0 - size.0 / 2., pixel.1 - size.1 / 2.), -1.);
        Point { x: self.center.x + x / self.span, y: self.center.y + y / self.span }
    }

    pub fn pan(&mut self, by: Pixel) {
        let (x, y) = self.turned(by, -1.);
        self.center = Point { x: (self.center.x - x / self.span).clamp(0., 1.), y: (self.center.y - y / self.span).clamp(0., 1.) };
    }

    // `way` 1 turns as the map does, -1 back.
    fn turned(self, (x, y): Pixel, way: f64) -> Pixel {
        let (sin, cos) = (self.turn.0 * way, self.turn.1);
        (x * cos - y * sin, x * sin + y * cos)
    }

    /// Half the width and height of the plane's box around the turned view.
    pub(crate) fn reach(self, size: Pixel) -> Pixel {
        let (sin, cos) = (self.turn.0.abs(), self.turn.1.abs());
        ((size.0 * cos + size.1 * sin) / 2. / self.span, (size.0 * sin + size.1 * cos) / 2. / self.span)
    }

    // A turned view's tiles reach a pixel further: their edges are rounded to whole pixels before the turn.
    fn slack(self) -> f64 {
        if self.turn.0 == 0. { 0. } else { 1. }
    }

    /// Keeps the view inside the box from `low` to `high`; a box smaller than the view sits in its middle.
    pub fn keep_in(&mut self, [low, high]: [Point; 2], size: Pixel) {
        // Not `clamp`: it panics on a box turned inside out.
        let keep = |at: f64, low: f64, high: f64, half: f64| {
            if high - low <= half * 2. { (low + high) / 2. } else { at.max(low + half).min(high - half) }
        };
        let (x, y) = self.reach(size);
        self.center = Point { x: keep(self.center.x, low.x, high.x, x), y: keep(self.center.y, low.y, high.y, y) };
    }

    /// The view's box around the plane's box from `low` to `high`: its top left and bottom right.
    pub fn view_box(self, low: Point, high: Point, size: Pixel) -> (Pixel, Pixel) {
        let corners = [low, Point { x: high.x, y: low.y }, Point { x: low.x, y: high.y }, high].map(|at| self.to_view(at, size));
        corners.iter().fold((corners[0], corners[0]), |(low, high), &(x, y)| ((low.0.min(x), low.1.min(y)), (high.0.max(x), high.1.max(y))))
    }

    /// Pans `at` under `pixel`, as far as the plane's edge lets it.
    fn hold(&mut self, at: Point, pixel: Pixel, size: Pixel) {
        let moved = self.to_view(at, size);
        self.pan((pixel.0 - moved.0, pixel.1 - moved.1));
    }

    /// Show the bounds at the smallest level, but never shrink its tiles past an eighth.
    pub fn spans(tile: f64, levels: RangeInclusive<u8>, bounds: Option<[Point; 2]>, (width, height): Pixel) -> RangeInclusive<f64> {
        let level = |zoom: u8| tile * 2f64.powi(zoom.into());
        let whole = bounds.map_or(f64::MAX, |[low, high]| (width / (high.x - low.x)).min(height / (high.y - low.y)) * 0.9);
        let lowest = level(*levels.start());
        (lowest / 2.).min(whole.max(lowest / 8.))..=level(*levels.end()) * 2.
    }

    /// The closest view that shows the box between `low` and `high` whole.
    pub fn fit(low: Point, high: Point, size: Pixel, spans: &RangeInclusive<f64>) -> Self {
        let (width, height) = ((high.x - low.x).max(1e-9), (high.y - low.y).max(1e-9));
        let span = (size.0 / width).min(size.1 / height).max(*spans.start()).min(*spans.end());
        Self::new(Point { x: (low.x + high.x) / 2., y: (low.y + high.y) / 2. }, span, 0.)
    }

    /// The tile level whose tiles are drawn closest to their own size; `tile` is a tile's side in view pixels.
    pub fn level(&self, tile: f64, levels: &RangeInclusive<u8>) -> u8 {
        let level = (self.span / tile).log2().round();
        (level as u8).clamp(*levels.start(), *levels.end())
    }

    /// The tiles of the plane's box around the view; a turned view leaves some out of it (`sees`).
    pub fn tiles(&self, level: u8, size: Pixel) -> (RangeInclusive<u32>, RangeInclusive<u32>) {
        let count = (1u32 << level) as f64;
        let ((x, y), slack) = (self.reach(size), self.slack() / self.span);
        let (x, y) = (x + slack, y + slack);
        let (low, high) = (Point { x: self.center.x - x, y: self.center.y - y }, Point { x: self.center.x + x, y: self.center.y + y });
        let index = |at: f64| (at.clamp(0., 1.) * count).min(count - 1.) as u32;
        // The far edge is not in the view: a tile that only touches it shows nothing.
        let last = |at: f64| ((at.clamp(0., 1.) * count).ceil() as u32).clamp(1, count as u32) - 1;
        (index(low.x)..=last(high.x), index(low.y)..=last(high.y))
    }

    /// Whether a tile may show in the turned view: its circle meets the view.
    pub fn sees(&self, level: u8, column: u32, row: u32, size: Pixel) -> bool {
        if self.turn.0 == 0. {
            return true;
        }
        let side = 1. / (1u32 << level) as f64;
        let (x, y) = self.to_view(Point { x: (column as f64 + 0.5) * side, y: (row as f64 + 0.5) * side }, size);
        let radius = side * self.span * std::f64::consts::FRAC_1_SQRT_2 + self.slack();
        x > -radius && y > -radius && x < size.0 + radius && y < size.1 + radius
    }

    /// A tile's left, top, right and bottom in the view before its turn, on whole pixels so neighbours meet.
    pub fn tile(&self, level: u8, column: u32, row: u32, size: Pixel) -> [f64; 4] {
        let count = (1u32 << level) as f64;
        let upright = self.upright();
        let corner = |column: u32, row: u32| upright.to_view(Point { x: column as f64 / count, y: row as f64 / count }, size);
        let ((left, top), (right, bottom)) = (corner(column, row), corner(column + 1, row + 1));
        [left.round(), top.round(), right.round(), bottom.round()]
    }
}

/// The smallest box holding `points`: its top left and bottom right.
pub fn extent(points: impl IntoIterator<Item = Point>) -> Option<(Point, Point)> {
    let mut points = points.into_iter();
    let first = points.next()?;
    Some(points.fold((first, first), |(low, high), at| {
        (Point { x: low.x.min(at.x), y: low.y.min(at.y) }, Point { x: high.x.max(at.x), y: high.y.max(at.y) })
    }))
}

/// A zoom on its way: the span it ends at, about the pixel that stays put; or, with `to`, the plane point that comes
/// to that pixel. The pixel is from the middle of what `beside` (the view's right a card covers) leaves, all of the
/// view once it leaves nothing: the view may change size meanwhile.
#[derive(Clone, Copy)]
pub struct Glide {
    pub span: f64,
    pub to: Option<Point>,
    from_middle: Pixel,
    beside: f64,
    // Seconds on its way.
    age: f64,
}

impl Glide {
    pub fn zoom(span: f64, pixel: Pixel, size: Pixel) -> Self {
        Self { span, to: None, from_middle: (pixel.0 - size.0 / 2., pixel.1 - size.1 / 2.), beside: 0., age: 0. }
    }

    /// `to` brought to `from_middle` of what `beside` leaves, at `span`.
    pub fn bring(to: Point, beside: f64, from_middle: Pixel, span: f64) -> Self {
        Self { span, to: Some(to), from_middle, beside, age: 0. }
    }

    fn pixel(self, size: Pixel) -> Pixel {
        let free = if size.0 > self.beside { -self.beside / 2. } else { 0. };
        (size.0 / 2. + free + self.from_middle.0, size.1 / 2. + self.from_middle.1)
    }

    /// Moves `camera` toward the end for `seconds`; true once it is there.
    pub fn step(&mut self, camera: &mut Camera, seconds: f64, size: Pixel, spans: &RangeInclusive<f64>) -> bool {
        self.age += seconds;
        let gap = self.gap(*camera, size);
        let done = self.left(*camera, spans).abs() < 1e-3 && gap.0.abs().max(gap.1.abs()) < 0.5 || self.age > GLIDE_MOST;
        self.advance(camera, if done { 1. } else { 1. - (-seconds / GLIDE).exp() }, size, spans);
        done
    }

    /// Where `camera` is once the glide is over.
    pub fn end(self, mut camera: Camera, size: Pixel, spans: &RangeInclusive<f64>) -> Camera {
        self.advance(&mut camera, 1., size, spans);
        camera
    }

    /// Eases the span and the held point's place on the view by `part`: a brought point crosses the view once, not
    /// out of it and back as a zoom about its end would swing it.
    fn advance(self, camera: &mut Camera, part: f64, size: Pixel, spans: &RangeInclusive<f64>) {
        let pixel = self.pixel(size);
        let held = self.to.unwrap_or_else(|| camera.to_plane(pixel, size));
        let at = camera.to_view(held, size);
        camera.span = (camera.span * (self.left(*camera, spans) * part).exp()).clamp(*spans.start(), *spans.end());
        camera.hold(held, (at.0 + (pixel.0 - at.0) * part, at.1 + (pixel.1 - at.1) * part), size);
    }

    /// The zoom left, as a log; the spans change with the window's scale.
    fn left(self, camera: Camera, spans: &RangeInclusive<f64>) -> f64 {
        (self.span.clamp(*spans.start(), *spans.end()) / camera.span).ln()
    }

    /// How far `to` is from the pixel it comes to, in view pixels.
    fn gap(self, camera: Camera, size: Pixel) -> Pixel {
        self.to.map_or((0., 0.), |to| {
            let (at, pixel) = (camera.to_view(to, size), self.pixel(size));
            (pixel.0 - at.0, pixel.1 - at.1)
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SIZE: Pixel = (800., 600.);
    const SPANS: RangeInclusive<f64> = 256.0..=65536.0;

    fn camera() -> Camera {
        Camera::new(Point { x: 0.5, y: 0.5 }, 1024., 0.)
    }

    #[test]
    fn view_and_plane_are_inverse() {
        let camera = camera();
        assert_eq!(camera.to_view(Point { x: 0.5, y: 0.5 }, SIZE), (400., 300.));
        let at = camera.to_plane((100., 50.), SIZE);
        assert_eq!(camera.to_view(at, SIZE), (100., 50.));
    }

    #[test]
    fn a_zoom_stops_at_the_limits() {
        assert!((Glide::zoom(1e9, (0., 0.), SIZE).end(camera(), SIZE, &SPANS).span - 65536.).abs() < 1e-6);
    }

    #[test]
    fn a_glide_eases_to_its_span_about_its_pixel() {
        let mut camera = camera();
        let held = camera.to_plane((100., 50.), SIZE);
        let mut glide = Glide::zoom(4096., (100., 50.), SIZE);
        let end = glide.end(camera, SIZE, &SPANS);
        assert!(!glide.step(&mut camera, 0.07, SIZE, &SPANS));
        assert!(camera.span > 1024. && camera.span < 4096.);
        assert!((0..70).any(|_| glide.step(&mut camera, 0.016, SIZE, &SPANS)));
        let (x, y) = camera.to_view(held, SIZE);
        assert!((camera.span - 4096.).abs() < 1e-6 && (x - 100.).abs() < 1e-6 && (y - 50.).abs() < 1e-6);
        assert!((end.span - camera.span).abs() < 1e-6 && (end.center.x - camera.center.x).abs() < 1e-9, "it ends where its steps do");
    }

    #[test]
    fn a_brought_point_glides_to_its_pixel() {
        let mut camera = camera();
        let to = Point { x: 0.6, y: 0.4 };
        // What a 400 px card leaves is the left half.
        let mut glide = Glide::bring(to, 400., (0., 0.), 2048.);
        let end = glide.end(camera, SIZE, &SPANS);
        assert!(!glide.step(&mut camera, 0.07, SIZE, &SPANS));
        assert!((0..70).any(|_| glide.step(&mut camera, 0.016, SIZE, &SPANS)));
        let (x, y) = camera.to_view(to, SIZE);
        assert!((camera.span - 2048.).abs() < 1e-6 && (x - 200.).abs() < 1e-6 && (y - 300.).abs() < 1e-6);
        assert!((end.center.x - camera.center.x).abs() < 1e-9 && (end.center.y - camera.center.y).abs() < 1e-9);
        // A view the card leaves nothing of brings it to its middle.
        let end = Glide::bring(to, 400., (0., 0.), 2048.).end(camera, (300., 600.), &SPANS);
        assert!((end.to_view(to, (300., 600.)).0 - 150.).abs() < 1e-6);
    }

    #[test]
    fn a_brought_point_crosses_the_view_once() {
        let mut camera = Camera::new(Point { x: 0.45, y: 0.5 }, 1024., 0.);
        let to = Point { x: 0.65, y: 0.5 };
        let mut glide = Glide::bring(to, 400., (0., 0.), 32768.);
        let mut x = camera.to_view(to, SIZE).0;
        assert!((0..70).any(|_| {
            let done = glide.step(&mut camera, 0.016, SIZE, &SPANS);
            let now = camera.to_view(to, SIZE).0;
            assert!(now <= x + 1e-6 && now >= 200. - 1e-6, "it moves toward its pixel only");
            x = now;
            done
        }));
    }

    #[test]
    fn a_glide_held_back_stops_in_time() {
        let mut camera = camera();
        // Past the plane's edge: the camera's center stays within it.
        let mut glide = Glide::bring(Point { x: 1.5, y: 0.5 }, 0., (0., 0.), 1024.);
        assert!((0..70).any(|_| glide.step(&mut camera, 0.016, SIZE, &SPANS)));
    }

    #[test]
    fn fit_shows_the_whole_box() {
        let camera = Camera::fit(Point { x: 0.25, y: 0.5 }, Point { x: 0.75, y: 0.75 }, SIZE, &SPANS);
        assert_eq!((camera.center, camera.span), (Point { x: 0.5, y: 0.625 }, 1600.));
        let points = [Point { x: 0.75, y: 0.5 }, Point { x: 0.25, y: 0.75 }, Point { x: 0.5, y: 0.6 }];
        assert_eq!(extent(points), Some((Point { x: 0.25, y: 0.5 }, Point { x: 0.75, y: 0.75 })));
        assert_eq!(extent([]), None);
    }

    #[test]
    fn the_view_stays_inside_the_bounds() {
        let bounds = [Point { x: 0.25, y: 0.25 }, Point { x: 0.75, y: 0.75 }];
        // Wider than the view: an edge stops at the view's edge.
        let mut camera = Camera::new(Point { x: 0., y: 0.5 }, 4096., 0.);
        camera.keep_in(bounds, SIZE);
        assert_eq!(camera.center, Point { x: 0.25 + 400. / 4096., y: 0.5 });
        // Smaller than the view: in its middle.
        let mut camera = Camera::new(Point { x: 0., y: 1. }, 1000., 0.);
        camera.keep_in(bounds, SIZE);
        assert_eq!(camera.center, Point { x: 0.5, y: 0.5 });
    }

    #[test]
    fn tiles_cover_the_view_and_stay_in_the_pyramid() {
        let camera = camera();
        assert_eq!(camera.level(256., &(0..=8)), 2);
        assert_eq!(camera.level(256., &(3..=8)), 3);
        assert_eq!(camera.tiles(2, SIZE), (0..=3, 0..=3));
        assert_eq!(camera.tiles(0, SIZE), (0..=0, 0..=0));
        assert_eq!(camera.tile(2, 1, 1, SIZE), [144., 44., 400., 300.]);
        let corner = Camera::new(Point { x: 0., y: 1. }, 4096., 0.);
        assert_eq!(corner.tiles(4, SIZE), (0..=1, 14..=15));
        let edges = Camera::new(Point { x: 0.375, y: 0.375 }, 4096., 0.);
        assert_eq!(edges.tiles(2, (1024., 1024.)), (1..=1, 1..=1), "tiles that only touch the far edge are out");
    }

    fn near(a: Pixel, b: Pixel) -> bool {
        (a.0 - b.0).abs() < 1e-6 && (a.1 - b.1).abs() < 1e-6
    }

    #[test]
    fn a_turned_view_turns_about_its_middle_and_back() {
        let quarter = Camera::new(Point { x: 0.5, y: 0.5 }, 1024., std::f64::consts::FRAC_PI_2);
        // East of the middle comes below it on a map turned a quarter clockwise.
        assert!(near(quarter.to_view(Point { x: 0.5 + 100. / 1024., y: 0.5 }, SIZE), (400., 400.)));
        let at = quarter.to_plane((100., 50.), SIZE);
        assert!(near(quarter.to_view(at, SIZE), (100., 50.)));
        assert!((quarter.angle() - std::f64::consts::FRAC_PI_2).abs() < 1e-12);
        // A pan moves the map under the cursor, whatever its turn.
        let (mut panned, held) = (quarter, quarter.to_plane((300., 200.), SIZE));
        panned.pan((40., -25.));
        assert!(near(panned.to_view(held, SIZE), (340., 175.)));
    }

    #[test]
    fn a_turned_view_keeps_its_box_inside_the_bounds_and_skips_tiles_out_of_it() {
        let bounds = [Point { x: 0., y: 0. }, Point { x: 1., y: 1. }];
        // 800 x 600 turned a quarter is 600 x 800 on the plane.
        let mut camera = Camera::new(Point { x: 0., y: 0. }, 4096., std::f64::consts::FRAC_PI_2);
        camera.keep_in(bounds, SIZE);
        assert!((camera.center.x - 300. / 4096.).abs() < 1e-9 && (camera.center.y - 400. / 4096.).abs() < 1e-9);
        let eighth = Camera::new(Point { x: 0.5, y: 0.5 }, 4096., std::f64::consts::FRAC_PI_4);
        let (columns, rows) = eighth.tiles(4, SIZE);
        let all = columns.clone().count() * rows.clone().count();
        let seen = rows.flat_map(|row| columns.clone().map(move |column| (column, row))).filter(|&(c, r)| eighth.sees(4, c, r, SIZE));
        assert!(seen.count() < all, "the box's corners lie outside the turned view");
        assert!(eighth.sees(4, 8, 8, SIZE) && !eighth.sees(4, 0, 0, SIZE));
    }
}
