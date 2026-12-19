//! Pin markers and group icons as images: each look is an SVG rendered once and kept.

use std::sync::Arc;

use client::map::state::Face;
use gpui_kit::{
    AnyElement, App, DevicePixels, Hsla, RenderImage, Rgba, SvgSize, Window, component::h_flex, div, img, prelude::*, px, rgb, size,
};
use image::{Frame, RgbaImage, imageops};
use model::Glyph;
use rustc_hash::FxHashMap as HashMap;
use tweak_ui::tokens;

mod symbol;
use symbol::{Emblem, brightness, hex, marker_svg};
pub use symbol::{FOUND_OPACITY, HEAD_ABOVE, HEAD_RADIUS, Look, Marker, MarkerPalette, SIZE, TIP, ink};

/// A picture icon over the head: its left and top in the box, and its side.
pub const PICTURE: (f64, f64, f64) = (5.5, 9.5, 15.);

impl MarkerPalette {
    pub fn of(cx: &App) -> Self {
        let tk = tokens(cx);
        let (base, text) = (rgb_u32(tk.stage.base), rgb_u32(tk.color.text_1));
        let (dark, light) = if tk.dark { (base, text) } else { (text, base) };
        Self { accent: rgb_u32(tk.color.accent.base), dark, light }
    }
}

/// An icon as drawn, with what its images are kept by: the built-in group of a glyph, the face of a picture.
#[derive(Clone, Copy)]
pub enum GroupIcon<'a> {
    Glyph((usize, usize), &'a Glyph),
    Picture(&'a Face, &'a RgbaImage),
    Default,
}

/// What a marker's head shows: the default mark, a built-in group's glyph, or nothing under a picture drawn over it.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
enum Head {
    Default,
    Glyph((usize, usize)),
    Picture,
}

#[derive(Clone, PartialEq, Eq, Hash)]
enum Key {
    Marker(Marker, Head, u32, MarkerPalette),
    Icon((usize, usize), u32, u32),
    Picture(Face, u32, Option<u32>),
}

#[derive(Default)]
pub struct Images {
    made: HashMap<Key, Option<Arc<RenderImage>>>,
}

impl Images {
    /// A marker in `icon`, its picture left to draw over it; `scale` is the window's: images are made at device pixels.
    pub fn marker(&mut self, marker: Marker, icon: GroupIcon, scale: f32, palette: MarkerPalette, cx: &App) -> Option<Arc<RenderImage>> {
        let factor = f64::from(scale) * marker.look.scale();
        let (width, height) = ((SIZE.0 * factor).round() as u32, (SIZE.1 * factor).round() as u32);
        let head = match icon {
            GroupIcon::Glyph(at, _) => Head::Glyph(at),
            GroupIcon::Picture(..) => Head::Picture,
            GroupIcon::Default => Head::Default,
        };
        let key = Key::Marker(marker, head, height, palette);
        self.made
            .entry(key)
            .or_insert_with(|| {
                let emblem = match icon {
                    GroupIcon::Glyph(_, glyph) => Emblem::Glyph(&glyph.path),
                    GroupIcon::Picture(..) => Emblem::Picture,
                    GroupIcon::Default => Emblem::Default,
                };
                render(&marker_svg(marker, emblem, palette), width, height, cx)
            })
            .clone()
    }

    /// A group's glyph alone, `side` view pixels square.
    pub fn icon(&mut self, group: (usize, usize), glyph: &Glyph, color: Hsla, side: f32, scale: f32, cx: &App) -> Option<Arc<RenderImage>> {
        let pixels = (side * scale).round() as u32;
        let rgba: Rgba = color.into();
        let key = Key::Icon(group, pixels, rgba_u32(color));
        let svg = || {
            format!(
                r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 1 1"><path d="{}" fill="{}" fill-opacity="{:.3}"/></svg>"#,
                glyph.path,
                hex(rgb_u32(color)),
                rgba.a
            )
        };
        self.made.entry(key).or_insert_with(|| render(&svg(), pixels, pixels, cx)).clone()
    }

    /// A picture icon, fitted and centered in a square `pixels` across; `tint`: its shape in that color.
    pub fn picture(&mut self, face: &Face, picture: &RgbaImage, pixels: u32, tint: Option<u32>) -> Arc<RenderImage> {
        let key = Key::Picture(face.clone(), pixels, tint);
        self.made.entry(key).or_default().get_or_insert_with(|| fitted(picture, pixels, tint)).clone()
    }

    /// An icon alone, a glyph in `color`; a small square for the default mark.
    pub fn glyph(&mut self, mark: GroupIcon, color: impl Into<Hsla>, side: f32, window: &Window, cx: &App) -> AnyElement {
        let color = color.into();
        let scale = window.scale_factor();
        let image = match mark {
            GroupIcon::Glyph(at, glyph) => self.icon(at, glyph, color, side, scale, cx),
            GroupIcon::Picture(face, picture) => Some(self.picture(face, picture, (side * scale).round() as u32, None)),
            GroupIcon::Default => None,
        };
        match image {
            Some(image) => img(image).size(px(side)).flex_none().into_any_element(),
            None => h_flex()
                .size(px(side))
                .flex_none()
                .justify_center()
                .child(div().size(px(side * 0.45)).flex_none().bg(color))
                .into_any_element(),
        }
    }

    /// Forgets every image; the caller drops them from the atlas.
    pub fn clear(&mut self) -> Vec<Arc<RenderImage>> {
        self.made.drain().filter_map(|(_, image)| image).collect()
    }
}

/// `picture` scaled to fit a clear square `side` across, in the atlas's BGRA; `tint` keeps only its alpha.
fn fitted(picture: &RgbaImage, side: u32, tint: Option<u32>) -> Arc<RenderImage> {
    let (width, height) = picture.dimensions();
    let scale = f64::from(side) / f64::from(width.max(height));
    let fit = |length: u32| ((f64::from(length) * scale).round() as u32).clamp(1, side.max(1));
    let scaled = imageops::resize(picture, fit(width), fit(height), imageops::FilterType::Triangle);
    let mut square = RgbaImage::new(side.max(1), side.max(1));
    let offset = |length: u32| i64::from((side.max(1) - length) / 2);
    imageops::overlay(&mut square, &scaled, offset(scaled.width()), offset(scaled.height()));
    let [_, red, green, blue] = tint.unwrap_or_default().to_be_bytes();
    for texel in square.pixels_mut() {
        if tint.is_some() {
            texel.0[..3].copy_from_slice(&[red, green, blue]);
        }
        texel.0.swap(0, 2);
    }
    Arc::new(RenderImage::new([Frame::new(square)]))
}

fn render(svg: &str, width: u32, height: u32, cx: &App) -> Option<Arc<RenderImage>> {
    let renderer = cx.svg_renderer();
    let parsed = renderer.parse_svg(svg.as_bytes()).map_err(|e| log::debug!("map icon: {e}")).ok()?;
    let exact = SvgSize::ExactSize(size(DevicePixels(width as i32), DevicePixels(height as i32)));
    renderer.render_parsed(&parsed, exact).ok()
}

fn rgb_u32(color: Hsla) -> u32 {
    let Rgba { r, g, b, .. } = color.into();
    let byte = |v: f32| (v.clamp(0., 1.) * 255.).round() as u8;
    u32::from_be_bytes([0, byte(r), byte(g), byte(b)])
}

fn rgba_u32(color: Hsla) -> u32 {
    let Rgba { r, g, b, a } = color.into();
    let byte = |v: f32| (v.clamp(0., 1.) * 255.).round() as u8;
    u32::from_be_bytes([byte(a), byte(r), byte(g), byte(b)])
}

/// `color`, or a muted tone where it would vanish on the panels.
pub fn legible(color: u32, cx: &App) -> Hsla {
    let tk = tokens(cx);
    let b = brightness(color);
    if (tk.dark && b < 60) || (!tk.dark && b > 200) { tk.color.text_3 } else { rgb(color).into() }
}

#[cfg(test)]
mod tests {
    use image::{Rgba, RgbaImage};

    #[test]
    fn a_tinted_picture_keeps_its_shape_in_the_tint() {
        let mut picture = RgbaImage::from_pixel(4, 4, Rgba([255, 255, 255, 0]));
        picture.put_pixel(1, 1, Rgba([255, 255, 255, 255]));
        let tinted = super::fitted(&picture, 4, Some(0x10_20_30));
        let bytes = tinted.as_bytes(0).unwrap();
        let at = |x: usize, y: usize| &bytes[(y * 4 + x) * 4..][..4];
        assert_eq!(at(1, 1), [0x30, 0x20, 0x10, 255], "BGRA in the tint");
        assert_eq!(at(0, 0)[3], 0, "the clear stays clear");
        let plain = super::fitted(&picture, 4, None);
        assert_eq!(&plain.as_bytes(0).unwrap()[(4 + 1) * 4..][..4], [255, 255, 255, 255]);
    }
}
