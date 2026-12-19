//! Marker geometry, ink and vector artwork, independent of the image cache.

use model::Level;

/// A marker's box in view pixels.
pub const SIZE: (f64, f64) = (26., 38.);
/// The pin's point: the marker's tip, from the box's top left.
pub const TIP: (f64, f64) = (13., 36.5);
/// The round head, from the tip.
pub const HEAD_ABOVE: f64 = 19.5;
pub const HEAD_RADIUS: f64 = 11.;
pub const FOUND_OPACITY: f32 = 0.5;

// Drawn in a 24 x 32 box with the tip at (12, 31.5); the view box leaves room for the stroke and the level mark.
const VIEW_BOX: &str = "-1 -5 26 38";
const SHAPE: &str = "M12 31.5C12 31.5 1 20.6 1 12a11 11 0 0 1 22 0c0 8.6-11 19.5-11 19.5z";

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub enum Look {
    Plain,
    Hovered,
    Selected,
}

impl Look {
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
    let mark = match icon {
        Emblem::Picture => String::new(),
        Emblem::Glyph(path) => {
            format!(r#"<g transform="translate(5.5 5.5) scale(13)"><path d="{}" fill="{}"/></g>"#, path, hex(ink))
        }
        Emblem::Default => format!(r#"<circle cx="12" cy="12" r="3.5" fill="{}"/>"#, hex(ink)),
    };
    let level = match marker.level {
        Some(Level::Above) => {
            format!(r#"<path d="M8.5-1h7L12-4.6z" fill="{}" stroke="{}" stroke-width="0.8"/>"#, hex(palette.light), hex(palette.dark))
        }
        Some(Level::Below) => {
            format!(r#"<path d="M8.5-4.6h7L12-1z" fill="{}" stroke="{}" stroke-width="0.8"/>"#, hex(palette.light), hex(palette.dark))
        }
        None => String::new(),
    };
    let check = if marker.found {
        format!(
            r#"<circle cx="20" cy="4" r="4.6" fill="{}" stroke="{}"/><path d="M17.8 4.1l1.5 1.5 2.9-3" fill="none" stroke="{}" stroke-width="1.5"/>"#,
            hex(palette.light),
            hex(palette.dark),
            hex(palette.dark)
        )
    } else {
        String::new()
    };
    let opacity = if marker.found && !selected { FOUND_OPACITY } else { 1. };
    format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="{VIEW_BOX}"><g opacity="{opacity}"><path d="{SHAPE}" fill="none" stroke="{}" stroke-opacity="0.45" stroke-width="3"/><path d="{SHAPE}" fill="{}" stroke="{}" stroke-width="1.5"/>{mark}</g>{level}{check}</svg>"#,
        hex(palette.dark),
        hex(body),
        hex(stroke),
    )
}

pub(super) fn hex(color: u32) -> String {
    format!("#{:06x}", color & 0xFF_FF_FF)
}

pub fn ink(fill: u32, palette: MarkerPalette) -> u32 {
    if brightness(fill) > 140 { palette.dark } else { palette.light }
}

pub(super) fn brightness(color: u32) -> u32 {
    let [_, red, green, blue] = color.to_be_bytes().map(u32::from);
    (red * 299 + green * 587 + blue * 114) / 1000
}
