//! Pin markers and group icons as images: each look is an SVG rendered once and kept.

mod custom;
pub mod svg;
mod symbol;
mod world;

use std::sync::Arc;

use client::map::{state::Face, world::Style};
use gpui_kit::{AnyElement, App, Hsla, RenderImage, Rgba, Window, component::h_flex, div, img, prelude::*, px, rgb};
use image::{Frame, RgbaImage, imageops};
use model::{Glyph, Map};
use rustc_hash::FxHashMap as HashMap;
use tweak_ui::tokens;

use svg::{document, render};
use symbol::{Emblem, PICTURE, brightness, hex, marker_svg};
pub use symbol::{FOUND_OPACITY, GROUP_CELL, GROUP_RADIUS, HEAD_ABOVE, HEAD_RADIUS, Look, Marker, MarkerPalette, SIZE, TIP, ink};
use world::Template;
pub use world::{
    Backing, Detail, DrawnPin, Label, LabelAt, LabelPart, PlacedImage, Pose, WorldMarker, WorldPin, label_room, lightened, plate_height,
};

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
    Pending,
    Default,
}

/// What a marker's head shows: the default mark, a built-in group's glyph, or a picture composed into it.
#[derive(Clone, PartialEq, Eq, Hash)]
enum Head {
    Default,
    Glyph((usize, usize)),
    Picture(Face),
}

/// How a picture's colors are changed: kept, replaced by one, or gray.
#[derive(Clone, Copy)]
enum Shade {
    Plain,
    Tint(u32),
    Gray,
}

/// A marker without its icon.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
struct Blank {
    marker: Marker,
    scale: u32,
    palette: MarkerPalette,
    /// Else it is the map's.
    world: Option<WorldMarker>,
}

#[derive(PartialEq, Eq, Hash)]
enum Key {
    Marker(Blank, Head),
    Icon((usize, usize), u32, u32),
    Picture(Face, u32),
    Label(LabelPart, u32),
}

#[derive(Default)]
pub struct Images {
    made: HashMap<Key, Option<Arc<RenderImage>>>,
    custom: custom::Sprites,
    // Groups of one category share it. Only finished sprites enter the atlas.
    blanks: HashMap<Blank, Option<Arc<RenderImage>>>,
}

impl Images {
    /// One sprite at device resolution, including the picture once it loads.
    pub fn marker(&mut self, marker: Marker, icon: GroupIcon, scale: f32, palette: MarkerPalette, cx: &App) -> Option<Arc<RenderImage>> {
        self.sprite(Blank { marker, scale: scale.to_bits(), palette, world: None }, icon, cx)
    }

    /// As it stands in the game's own world.
    pub fn world_marker(&mut self, marker: Marker, icon: GroupIcon, world: WorldMarker, scale: f32, cx: &App) -> Option<PlacedImage> {
        // One dot for all styles and icons.
        let (world, icon) = match world {
            WorldMarker::Pin(_, Detail::Dot) => (WorldMarker::Pin(Style::Round, Detail::Dot), GroupIcon::Default),
            _ => (world, icon),
        };
        let blank = Blank { marker, scale: scale.to_bits(), palette: world::PALETTE, world: Some(world) };
        let (image, (left, top)) = match self.custom.sprite(blank, icon, cx) {
            Some(image) => (image, self.template(world).tip()),
            None => (self.sprite(blank, icon, cx)?, Template::of(world).tip()),
        };
        Some(PlacedImage { image, at: [left, top].map(|tip| -tip as f32 * scale), overlap: 0 })
    }

    /// For the dark faces of a 3D model, whatever the pin's color.
    pub fn model_icon(&mut self, icon: GroupIcon, scale: f32, cx: &App) -> Option<Arc<RenderImage>> {
        Some(self.world_marker(Marker::plain(world::PALETTE.light), icon, WorldMarker::ModelIcon, scale, cx)?.image)
    }

    /// At 0, 0.
    pub fn label_part(&mut self, part: LabelPart, scale: f32, cx: &App) -> Option<PlacedImage> {
        let overlap = part.overlap();
        let draw = |key: &Key| if let Key::Label(part, _) = key { part.draw(scale, cx) } else { None };
        let image = self.made.entry(Key::Label(part, scale.to_bits())).or_insert_with_key(draw).clone()?;
        Some(PlacedImage { image, at: [0.; 2], overlap })
    }

    fn sprite(&mut self, blank: Blank, icon: GroupIcon, cx: &App) -> Option<Arc<RenderImage>> {
        let Blank { marker, scale, palette, world } = blank;
        let scale = f32::from_bits(scale);
        let (head, emblem) = icon.parts();
        self.made
            .entry(Key::Marker(blank, head))
            .or_insert_with(|| {
                let template = world.map(Template::of);
                let factor = f64::from(scale) * template.map_or(marker.look.scale(), |_| 1.);
                let (width, height) = template.map_or(SIZE, Template::size);
                let make = || {
                    let svg = match template {
                        Some(template) => template.draw(marker, emblem),
                        None => marker_svg(marker, emblem, palette),
                    };
                    render(&svg, (width * factor).round() as u32, (height * factor).round() as u32, cx)
                };
                let GroupIcon::Picture(_, picture) = icon else { return make() };
                let sprite = self.blanks.entry(blank).or_insert_with(make).clone()?;
                let Some(within) = template.map_or(Some(PICTURE), Template::icon) else { return Some(sprite) };
                let shade = match (marker.look, marker.found) {
                    (Look::Selected, _) if template.is_none() => Shade::Tint(marker.ink(palette)),
                    (_, true) => Shade::Gray,
                    _ => Shade::Plain,
                };
                Some(composed(sprite, picture, within, factor, shade))
            })
            .clone()
    }

    /// A group's glyph alone, `side` view pixels square.
    pub fn icon(&mut self, group: (usize, usize), glyph: &Glyph, color: Hsla, side: f32, scale: f32, cx: &App) -> Option<Arc<RenderImage>> {
        let pixels = (side * scale).round() as u32;
        let rgba: Rgba = color.into();
        let key = Key::Icon(group, pixels, rgba_u32(color));
        let svg = || {
            let (path, fill, opacity) = (&glyph.path, hex(rgb_u32(color)), rgba.a);
            document([0, 0, 1, 1], &format!(r#"<path d="{path}" fill="{fill}" fill-opacity="{opacity:.3}"/>"#))
        };
        self.made.entry(key).or_insert_with(|| render(&svg(), pixels, pixels, cx)).clone()
    }

    /// A picture icon, fitted and centered in a square `pixels` across.
    fn picture(&mut self, face: &Face, picture: &RgbaImage, pixels: u32) -> Arc<RenderImage> {
        let key = Key::Picture(face.clone(), pixels);
        let image = || Arc::new(RenderImage::new([Frame::new(fitted(picture, pixels, Shade::Plain))]));
        self.made.entry(key).or_default().get_or_insert_with(image).clone()
    }

    /// An icon alone, a glyph in `color`; a small square for the default mark.
    pub fn glyph(&mut self, mark: GroupIcon, color: impl Into<Hsla>, side: f32, window: &Window, cx: &App) -> AnyElement {
        let color = color.into();
        let scale = window.scale_factor();
        let image = match mark {
            GroupIcon::Glyph(at, glyph) => self.icon(at, glyph, color, side, scale, cx),
            GroupIcon::Picture(face, picture) => Some(self.picture(face, picture, (side * scale).round() as u32)),
            GroupIcon::Pending | GroupIcon::Default => None,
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
        self.blanks.clear();
        self.made.drain().filter_map(|(_, image)| image).chain(self.custom.clear()).collect()
    }
}

/// `picture` scaled to fit a clear square `side` across, in the atlas's BGRA, shaded; a tint keeps only its alpha.
fn fitted(picture: &RgbaImage, side: u32, shade: Shade) -> RgbaImage {
    let (width, height) = picture.dimensions();
    let scale = f64::from(side) / f64::from(width.max(height));
    let fit = |length: u32| ((f64::from(length) * scale).round() as u32).clamp(1, side.max(1));
    let scaled = imageops::resize(picture, fit(width), fit(height), imageops::FilterType::Triangle);
    let mut square = RgbaImage::new(side.max(1), side.max(1));
    let offset = |length: u32| i64::from((side.max(1) - length) / 2);
    imageops::overlay(&mut square, &scaled, offset(scaled.width()), offset(scaled.height()));
    for texel in square.pixels_mut() {
        match shade {
            Shade::Plain => {}
            Shade::Tint(color) => texel.0[..3].copy_from_slice(&color.to_be_bytes()[1..]),
            Shade::Gray => {
                let [red, green, blue, _] = texel.0.map(f32::from);
                texel.0[..3].fill((0.2126 * red + 0.7152 * green + 0.0722 * blue).round() as u8);
            }
        }
        texel.0.swap(0, 2);
    }
    square
}

/// `sprite` with `picture` laid over its head, where its left, top and side fall at `factor` on whole device pixels.
fn composed(
    sprite: Arc<RenderImage>,
    picture: &RgbaImage,
    (left, top, side): (f64, f64, f64),
    factor: f64,
    shade: Shade,
) -> Arc<RenderImage> {
    let (width, height) = (sprite.size(0).width.0 as u32, sprite.size(0).height.0 as u32);
    let Some(mut base) = sprite.as_bytes(0).and_then(|bytes| RgbaImage::from_raw(width, height, bytes.to_vec())) else { return sprite };
    let snap = |at: f64| (at * factor).round();
    // Both are BGRA, straight alpha, so the blend is channel-order blind.
    imageops::overlay(&mut base, &fitted(picture, snap(side) as u32, shade), snap(left) as i64, snap(top) as i64);
    Arc::new(RenderImage::new([Frame::new(base)]))
}

/// How a map's own pin looks.
pub fn appearance(map: &Map, index: usize, found: bool, look: Look) -> (Marker, Option<Face>) {
    let pin = &map.pins[index];
    let category = &map.categories[pin.group.0];
    let face = category.groups.get(pin.group.1).and_then(|group| group.icon.as_ref()).map(|_| Face::Map(pin.group));
    (Marker { fill: category.color, look, found, level: pin.level }, face)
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
    use std::sync::Arc;

    use gpui_kit::RenderImage;
    use image::{Frame, Rgba, RgbaImage};

    use super::{PICTURE, Shade, composed, fitted};

    #[test]
    fn a_tinted_picture_keeps_its_shape_in_the_tint() {
        let mut picture = RgbaImage::from_pixel(4, 4, Rgba([255, 255, 255, 0]));
        picture.put_pixel(1, 1, Rgba([255, 255, 255, 255]));
        let tinted = fitted(&picture, 4, Shade::Tint(0x10_20_30));
        assert_eq!(tinted.get_pixel(1, 1).0, [0x30, 0x20, 0x10, 255], "BGRA in the tint");
        assert_eq!(tinted.get_pixel(0, 0).0[3], 0, "the clear stays clear");
        assert_eq!(fitted(&picture, 4, Shade::Plain).get_pixel(1, 1).0, [255, 255, 255, 255]);
    }

    #[test]
    fn a_gray_picture_uses_rec_709_and_keeps_alpha() {
        let picture = RgbaImage::from_pixel(2, 2, Rgba([255, 0, 0, 128]));
        assert_eq!(fitted(&picture, 2, Shade::Gray).get_pixel(0, 0).0, [54, 54, 54, 128]);
    }

    fn sprite(color: [u8; 4]) -> Arc<RenderImage> {
        Arc::new(RenderImage::new([Frame::new(RgbaImage::from_pixel(26, 38, Rgba(color)))]))
    }

    fn pixel(image: &RenderImage, x: usize, y: usize) -> [u8; 4] {
        image.as_bytes(0).unwrap()[(y * 26 + x) * 4..][..4].try_into().unwrap()
    }

    #[test]
    fn a_picture_lands_on_the_sprite_at_a_whole_pixel_inset() {
        let picture = RgbaImage::from_pixel(8, 8, Rgba([255, 0, 0, 255]));
        let image = composed(sprite([10, 20, 30, 255]), &picture, PICTURE, 1., Shade::Plain);
        assert_eq!(pixel(&image, 6, 10), [0, 0, 255, 255], "PICTURE's 5.5, 9.5 snapped, BGRA");
        assert_eq!(pixel(&image, 5, 10), [10, 20, 30, 255]);
        assert_eq!(pixel(&image, 6, 9), [10, 20, 30, 255]);
        assert_eq!(pixel(&image, 20, 24), [0, 0, 255, 255]);
        assert_eq!(pixel(&image, 21, 24), [10, 20, 30, 255]);
    }

    #[test]
    fn a_clear_picture_pixel_leaves_the_sprite_and_a_half_one_blends() {
        let mut picture = RgbaImage::from_pixel(15, 15, Rgba([0, 0, 0, 0]));
        picture.put_pixel(1, 1, Rgba([255, 255, 255, 128]));
        let image = composed(sprite([0, 0, 0, 255]), &picture, PICTURE, 1., Shade::Plain);
        assert_eq!(pixel(&image, 6, 10), [0, 0, 0, 255]);
        let [blue, _, _, alpha] = pixel(&image, 7, 11);
        // imageops truncates the floating-point blend to bytes.
        assert!(alpha.abs_diff(255) <= 1);
        assert!(blue.abs_diff(128) <= 1, "straight alpha, not premultiplied: {blue}");
    }
}
