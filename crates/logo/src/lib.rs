//! The brand's mark: a pulse on a dark tile, its flat runs narrowing to a hair at the edges. One drawing for the
//! executable's icon file, the vector copy beside it, and the icons Impulse draws in the user's accent.

use std::array;

use tiny_skia::{Color, FillRule, Paint, Path, PathBuilder, Pixmap, Transform};

/// The beat in the mark's 16 px box, from where it leaves the baseline: up, down past it, back.
pub const BEAT: [(f32, f32); 4] = [(0., 0.), (2.6, -4.), (5.4, 4.4), (7.4, 0.)];
/// The line's color in the icon file.
pub const LIME: u32 = 0xC6FF3D;
const INK: u32 = 0x0A0B0A;
// In the 16 px box: where the beat starts, the baseline, the line's width, the tails' tips, the tile's corner.
const START: f32 = 4.4;
const BASE: f32 = 7.8;
const WIDTH: f32 = 0.9;
const TIP: f32 = 0.12;
const RADIUS: f32 = 3.2;
const SIZES: [u32; 8] = [16, 20, 24, 32, 40, 48, 64, 256];
// Up to this size the line's width and baseline sit on whole pixels, so its flat runs stay sharp.
const SNAP: u32 = 64;

/// The mark at `size` px with its line in `rgb` (0xRRGGBB): rows of straight RGBA.
pub fn draw(size: u32, rgb: u32) -> Vec<u8> {
    paint(size, rgb)
        .pixels()
        .iter()
        .flat_map(|pixel| {
            let color = pixel.demultiply();
            [color.red(), color.green(), color.blue(), color.alpha()]
        })
        .collect()
}

/// The executable's icon file: every size Windows asks for, lime.
pub fn ico() -> Vec<u8> {
    let images = SIZES.map(image);
    let mut file = [0u16, 1, SIZES.len() as u16].iter().flat_map(|word| word.to_le_bytes()).collect::<Vec<u8>>();
    let mut offset = 6 + 16 * images.len();
    for (size, image) in SIZES.iter().zip(&images) {
        // 0 stands for 256.
        let side = *size as u8;
        file.extend([side, side, 0, 0]);
        file.extend([1u16, 32].iter().flat_map(|word| word.to_le_bytes()));
        file.extend([image.len() as u32, offset as u32].iter().flat_map(|word| word.to_le_bytes()));
        offset += image.len();
    }
    images.iter().for_each(|image| file.extend(image));
    file
}

/// Plain bitmaps, only the largest a PNG: a packed resource section looks like a hidden payload to some antiviruses.
fn image(size: u32) -> Vec<u8> {
    if size == 256 {
        return paint(size, LIME).encode_png().expect("a pixmap encodes");
    }
    // The header counts the mask as a second half: a bit per pixel, rows of whole words, left empty as alpha does its job.
    let mut file = [40, size, size * 2, 1 | 32 << 16, 0, 0, 0, 0, 0, 0].map(u32::to_le_bytes).concat();
    for row in draw(size, LIME).chunks(size as usize * 4).rev() {
        file.extend(row.chunks(4).flat_map(|pixel| [pixel[2], pixel[1], pixel[0], pixel[3]]));
    }
    file.resize(file.len() + (size.div_ceil(32) * 4 * size) as usize, 0);
    file
}

/// The mark as a vector, lime and never snapped: for a size the icon file lacks.
pub fn svg() -> String {
    let d: String =
        outline(16., false).iter().enumerate().map(|(at, (x, y))| format!("{}{x:.3} {y:.3}", if at == 0 { 'M' } else { 'L' })).collect();
    format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 16 16\"><rect width=\"16\" height=\"16\" rx=\"{RADIUS}\" fill=\"#{INK:06X}\"/><path d=\"{d}Z\" fill=\"#{LIME:06X}\"/></svg>\n"
    )
}

fn paint(size: u32, rgb: u32) -> Pixmap {
    let mut pixmap = Pixmap::new(size, size).expect("a positive size");
    let s = size as f32;
    fill(&mut pixmap, &tile(s, RADIUS * s / 16.), INK);
    let line = outline(s, size <= SNAP);
    let mut path = PathBuilder::new();
    path.move_to(line[0].0, line[0].1);
    line[1..].iter().for_each(|&(x, y)| path.line_to(x, y));
    path.close();
    fill(&mut pixmap, &path.finish().expect("a closed outline"), rgb);
    pixmap
}

fn fill(pixmap: &mut Pixmap, path: &Path, rgb: u32) {
    let [_, r, g, b] = rgb.to_be_bytes();
    let mut paint = Paint::default();
    paint.set_color(Color::from_rgba8(r, g, b, 255));
    pixmap.fill_path(path, &paint, FillRule::Winding, Transform::identity(), None);
}

/// A square of side `s` with round corners of radius `r`.
fn tile(s: f32, r: f32) -> Path {
    // A cubic's handle for a quarter circle.
    let k = r * 0.552_284_8;
    let mut path = PathBuilder::new();
    path.move_to(r, 0.);
    path.line_to(s - r, 0.);
    path.cubic_to(s - r + k, 0., s, r - k, s, r);
    path.line_to(s, s - r);
    path.cubic_to(s, s - r + k, s - r + k, s, s - r, s);
    path.line_to(r, s);
    path.cubic_to(r - k, s, 0., s - r + k, 0., s - r);
    path.line_to(0., r);
    path.cubic_to(0., r - k, r - k, 0., r, 0.);
    path.close();
    path.finish().expect("a closed tile")
}

/// The line's outline in a box of side `s`: the beat with mitered joins, the flat runs on either side narrowing from
/// its width to a hair at the box's edges. `snap` puts the width and the baseline's edges on whole pixels.
fn outline(s: f32, snap: bool) -> Vec<(f32, f32)> {
    let k = s / 16.;
    let width = if snap { (WIDTH * k).round().max(1.) } else { WIDTH * k };
    let base = if snap { (BASE * k - width / 2.).round() + width / 2. } else { BASE * k };
    let (half, tip) = (width / 2., TIP * k / 2.);
    let at = |(x, y): (f32, f32)| ((START + x) * k, base + y * k);
    let points = [(0., base), at(BEAT[0]), at(BEAT[1]), at(BEAT[2]), at(BEAT[3]), (s, base)];
    let (top, bottom) = (side(&points, -half), side(&points, half));
    // The beat rises from its first join and climbs into its last: the full width runs to the top's first inner
    // corner and from the bottom's last.
    let (left, right) = (top[1].0, bottom[4].0);
    let mut outline = vec![(0., base - tip)];
    outline.extend(&top[1..5]);
    outline.extend([(right, base - half), (s, base - tip), (s, base + tip)]);
    outline.extend(bottom[1..5].iter().rev());
    outline.extend([(left, base + half), (0., base + tip)]);
    outline
}

/// The polyline moved `offset` along its normals (positive: down the page), mitered at the joins.
fn side(points: &[(f32, f32); 6], offset: f32) -> [(f32, f32); 6] {
    let normals: [(f32, f32); 5] = array::from_fn(|at| {
        let (dx, dy) = (points[at + 1].0 - points[at].0, points[at + 1].1 - points[at].1);
        let length = dx.hypot(dy);
        (-dy / length, dx / length)
    });
    array::from_fn(|at| {
        let ((ax, ay), (bx, by)) = (normals[at.saturating_sub(1)], normals[at.min(4)]);
        let miter = offset / (1. + ax * bx + ay * by);
        (points[at].0 + (ax + bx) * miter, points[at].1 + (ay + by) * miter)
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_line_takes_the_color_and_the_corners_stay_clear() {
        let pixels = draw(32, 0xFF0000);
        assert_eq!(pixels.len(), 32 * 32 * 4);
        assert_eq!(pixels[3], 0, "a corner is outside the tile");
        assert!(pixels.chunks(4).any(|pixel| pixel == [255, 0, 0, 255]));
        assert!(!pixels.chunks(4).any(|pixel| pixel[..3] == [0xC6, 0xFF, 0x3D]));
    }

    #[test]
    fn a_snapped_line_has_whole_pixel_flat_runs() {
        // 16 px: one row, full in the middle of a tail, nothing above or below it.
        let pixels = draw(16, 0xFF0000);
        let red = |x: usize, y: usize| pixels[(y * 16 + x) * 4];
        let row = (0..16).find(|&y| red(3, y) > 200).expect("the left tail");
        assert!(red(3, row - 1) <= 0x0A && red(3, row + 1) <= 0x0A);
    }

    #[test]
    fn the_icon_file_lists_every_size() {
        let file = ico();
        assert_eq!(file[..6], [0, 0, 1, 0, 8, 0]);
        assert_eq!(file[6 + 16 * 7], 0, "256 is written as 0");
    }
}
