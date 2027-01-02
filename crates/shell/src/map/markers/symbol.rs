//! Marker geometry, ink and vector artwork, independent of the image cache.

use model::Level;

/// A marker's box in view pixels.
pub const SIZE: (f64, f64) = (26., 38.);
/// The pin's point: the marker's tip, from the box's top left.
pub const TIP: (f64, f64) = (13., 36.5);
/// The round head, from the tip.
pub const HEAD_ABOVE: f64 = 19.5;
pub const HEAD_RADIUS: f64 = 11.;
/// A picture's left, top and side in the box.
pub const PICTURE: (f64, f64, f64) = (5.5, 9.5, 15.);
pub const GROUP_RADIUS: f64 = 13.;
pub const GROUP_CELL: f64 = 44.;
pub const FOUND_OPACITY: f32 = 0.5;

// Drawn in a 24 x 32 box with the tip at (12, 31.5); the view box leaves room for the stroke and the level mark.
const VIEW_BOX: &str = "-1 -5 26 38";
const GLYPH_SIDE: f64 = 13.;
const SHAPE: &str = "M12 31.5C12 31.5 1 20.6 1 12a11 11 0 0 1 22 0c0 8.6-11 19.5-11 19.5z";
const ABOVE: &str = "M8.5-1h7L12-4.6z";
const BELOW: &str = "M8.5-4.6h7L12-1z";
const TICK: &str = "M17.8 4.1l1.5 1.5 2.9-3";
const BRIGHTNESS: [u32; 3] = [299, 587, 114];
const CUTOFF: u32 = 140;

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub enum Look {
    Plain,
    Hovered,
    Selected,
}

impl Look {
    pub fn of<T: PartialEq>(pin: T, selected: Option<T>, hovered: Option<T>) -> Self {
        match Some(pin) {
            pin if pin == selected => Self::Selected,
            pin if pin == hovered => Self::Hovered,
            _ => Self::Plain,
        }
    }

    pub fn pixels(self, device: f32) -> (u32, u32) {
        let factor = f64::from(device) * self.scale();
        ((SIZE.0 * factor).round() as u32, (SIZE.1 * factor).round() as u32)
    }

    pub fn scale(self) -> f64 {
        match self {
            Self::Plain => 1.,
            Self::Hovered => 1.2,
            Self::Selected => 1.35,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct MarkerPalette {
    pub accent: u32,
    pub dark: u32,
    pub light: u32,
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct Marker {
    pub fill: u32,
    pub look: Look,
    pub found: bool,
    pub level: Option<Level>,
}

impl Marker {
    pub fn plain(fill: u32) -> Self {
        Self { fill, look: Look::Plain, found: false, level: None }
    }

    pub fn ink(&self, palette: MarkerPalette) -> u32 {
        let fill = self.fill;
        if self.look != Look::Selected {
            ink(fill, palette)
        } else if ink(fill, palette) == palette.dark {
            fill
        } else {
            palette.dark
        }
    }
}

pub enum Emblem<'a> {
    Default,
    Picture,
    Glyph(&'a str),
}

pub fn marker_svg(marker: Marker, icon: Emblem<'_>, palette: MarkerPalette) -> String {
    let (selected, fill, ink) = (marker.look == Look::Selected, marker.fill, marker.ink(palette));
    let (body, stroke) = if selected { (palette.light, palette.accent) } else { (fill, palette.light) };
    let mark = emblem(icon, ink, PICTURE.2);
    let level = match marker.level {
        Some(level) => {
            let path = if level == Level::Above { ABOVE } else { BELOW };
            format!(r#"<path d="{path}" fill="{}" stroke="{}" stroke-width="0.8"/>"#, hex(palette.light), hex(palette.dark))
        }
        None => String::new(),
    };
    let check = check(marker.found, palette);
    let opacity = if marker.found && !selected { FOUND_OPACITY } else { 1. };
    format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="{VIEW_BOX}"><g opacity="{opacity}"><path d="{SHAPE}" fill="none" stroke="{}" stroke-opacity="0.45" stroke-width="3"/><path d="{SHAPE}" fill="{}" stroke="{}" stroke-width="1.5"/>{mark}</g>{level}{check}</svg>"#,
        hex(palette.dark),
        hex(body),
        hex(stroke),
    )
}

pub(super) fn emblem(icon: Emblem<'_>, ink: u32, side: f64) -> String {
    match icon {
        Emblem::Picture => String::new(),
        Emblem::Glyph(path) => {
            let size = GLYPH_SIDE.min(side);
            let at = 12. - size / 2.;
            format!(r#"<g transform="translate({at} {at}) scale({size})"><path d="{path}" fill="{}"/></g>"#, hex(ink))
        }
        Emblem::Default => format!(r#"<circle cx="12" cy="12" r="{}" fill="{}"/>"#, 3.5_f64.min(side / 2.), hex(ink)),
    }
}

pub(super) fn check(found: bool, palette: MarkerPalette) -> String {
    if found {
        format!(
            r#"<circle cx="20" cy="4" r="4.6" fill="{}" stroke="{}"/><path d="{TICK}" fill="none" stroke="{}" stroke-width="1.5"/>"#,
            hex(palette.light),
            hex(palette.dark),
            hex(palette.dark)
        )
    } else {
        String::new()
    }
}

pub(super) fn hex(color: u32) -> String {
    format!("#{:06x}", color & 0xFF_FF_FF)
}

pub fn ink(fill: u32, palette: MarkerPalette) -> u32 {
    if brightness(fill) > CUTOFF { palette.dark } else { palette.light }
}

pub(super) fn brightness(color: u32) -> u32 {
    let [_, red, green, blue] = color.to_be_bytes().map(u32::from);
    let [r, g, b] = BRIGHTNESS;
    (red * r + green * g + blue * b) / (r + g + b)
}

#[test]
fn panel_marker_art() {
    use std::{env, fs, path::Path};
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../web/panel/src/map/renderer/art.ts");
    let (width, height) = SIZE;
    let (left, top, side) = PICTURE;
    let glyph_x = TIP.0 - GLYPH_SIDE / 2.;
    let glyph_y = TIP.1 - HEAD_ABOVE - GLYPH_SIDE / 2.;
    let [red, green, blue] = BRIGHTNESS;
    let scale = Look::Selected.scale();
    let inset = height - TIP.1;
    let art = format!(
        r#"// Generated by `IMPULSE_BLESS=1 cargo test -p shell panel_marker_art`.
export const box = {{ width: {width}, height: {height} }};
export const headAbove = {HEAD_ABOVE};
export const groupRadius = {GROUP_RADIUS};
export const groupCell = {GROUP_CELL};
export const picture = {{ left: {left}, top: {top}, side: {side} }};
export const glyph = {{ left: {glyph_x}, top: {glyph_y}, side: {GLYPH_SIDE} }};
export const tipInset = {inset};
export const selectedScale = {scale};
export const foundOpacity = {FOUND_OPACITY};
export const shape = '{SHAPE}';
export const above = '{ABOVE}';
export const below = '{BELOW}';
export const tick = '{TICK}';
export const contrast = {{ red: {red}, green: {green}, blue: {blue}, cutoff: {CUTOFF} }};
"#
    );
    if env::var("IMPULSE_BLESS").as_deref() == Ok("1") {
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(&path, &art).unwrap();
    }
    assert_eq!(fs::read_to_string(path).unwrap().replace("\r\n", "\n"), art);
}
