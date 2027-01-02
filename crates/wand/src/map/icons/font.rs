//! What an icon font draws: a glyph's outline or its picture.

use std::fmt::Write;

use model::Glyph;
use ttf_parser::{Face, GlyphId, OutlineBuilder, RasterImageFormat, Rect, gsub::SubstitutionSubtable};

/// The outline of the one glyph a subset holds.
pub fn outline(font: &[u8]) -> Option<Glyph> {
    let face = Face::parse(font, 0).ok()?;
    let mut glyph = None;
    for table in face.tables().cmap?.subtables {
        table.codepoints(|code| glyph = glyph.or_else(|| table.glyph_index(code)));
    }
    shape(&face, glyph?)
}

/// The glyph a font's ligatures turn `name` into.
pub fn ligature(face: &Face, name: &str) -> Option<GlyphId> {
    let spelled: Vec<GlyphId> = name.chars().map(|c| face.glyph_index(c)).collect::<Option<_>>()?;
    let (first, rest) = spelled.split_first()?;
    for lookup in face.tables().gsub?.lookups {
        for table in lookup.subtables.into_iter::<SubstitutionSubtable>() {
            let SubstitutionSubtable::Ligature(table) = table else { continue };
            let Some(set) = table.coverage.get(*first).and_then(|at| table.ligature_sets.get(at)) else { continue };
            if let Some(found) = set.into_iter().find(|ligature| ligature.components.into_iter().eq(rest.iter().copied())) {
                return Some(found.glyph);
            }
        }
    }
    None
}

/// The largest PNG the font draws `glyph` as.
pub fn png<'a>(face: &'a Face, glyph: GlyphId) -> Option<&'a [u8]> {
    face.glyph_raster_image(glyph, u16::MAX).filter(|image| image.format == RasterImageFormat::PNG).map(|image| image.data)
}

/// A glyph's outline; `None` for an empty one.
pub fn shape(face: &Face, glyph: GlyphId) -> Option<Glyph> {
    let mut path = Normalized::new(face.glyph_bounding_box(glyph)?)?;
    face.outline_glyph(glyph, &mut path)?;
    Some(Glyph { path: path.path })
}

/// Builds SVG path data fitted to the unit square, centered, y down.
struct Normalized {
    scale: f64,
    center: (f64, f64),
    path: String,
}

impl Normalized {
    fn new(bbox: Rect) -> Option<Self> {
        let (width, height) = (f64::from(bbox.x_max) - f64::from(bbox.x_min), f64::from(bbox.y_max) - f64::from(bbox.y_min));
        let size = width.max(height);
        (size > 0.).then(|| Self {
            scale: 1. / size,
            center: ((f64::from(bbox.x_min) + f64::from(bbox.x_max)) / 2., (f64::from(bbox.y_min) + f64::from(bbox.y_max)) / 2.),
            path: String::new(),
        })
    }

    fn put(&mut self, op: char, points: &[(f32, f32)]) {
        if !self.path.is_empty() {
            self.path.push(' ');
        }
        self.path.push(op);
        for &(x, y) in points {
            let x = (f64::from(x) - self.center.0) * self.scale + 0.5;
            let y = 0.5 - (f64::from(y) - self.center.1) * self.scale;
            let _ = write!(self.path, " {} {}", round(x), round(y));
        }
    }
}

impl OutlineBuilder for Normalized {
    fn move_to(&mut self, x: f32, y: f32) {
        self.put('M', &[(x, y)]);
    }

    fn line_to(&mut self, x: f32, y: f32) {
        self.put('L', &[(x, y)]);
    }

    fn quad_to(&mut self, x1: f32, y1: f32, x: f32, y: f32) {
        self.put('Q', &[(x1, y1), (x, y)]);
    }

    fn curve_to(&mut self, x1: f32, y1: f32, x2: f32, y2: f32, x: f32, y: f32) {
        self.put('C', &[(x1, y1), (x2, y2), (x, y)]);
    }

    fn close(&mut self) {
        self.put('Z', &[]);
    }
}

/// To four decimals; adding zero turns -0 into 0.
fn round(v: f64) -> f64 {
    (v * 1e4).round() / 1e4 + 0.
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_outline_is_fitted_centered_and_flipped() {
        let mut path = Normalized::new(Rect { x_min: 0, y_min: 0, x_max: 200, y_max: 100 }).unwrap();
        path.move_to(0., 0.);
        path.line_to(200., 0.);
        path.quad_to(200., 100., 100., 100.);
        path.curve_to(50., 100., 0., 50., 0., 0.);
        path.close();
        assert_eq!(path.path, "M 0 0.75 L 1 0.75 Q 1 0.25 0.5 0.25 C 0.25 0.25 0 0.5 0 0.75 Z");
        assert!(Normalized::new(Rect { x_min: 1, y_min: 1, x_max: 1, y_max: 1 }).is_none());
    }

    #[test]
    fn rounding_keeps_four_decimals_and_no_negative_zero() {
        assert_eq!(round(1. / 3.).to_string(), "0.3333");
        assert_eq!(round(-0.00001).to_string(), "0");
    }

    #[test]
    fn garbage_is_no_font() {
        assert!(outline(b"not a font").is_none());
    }
}
