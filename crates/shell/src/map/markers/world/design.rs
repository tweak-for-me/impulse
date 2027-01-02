//! How pins look, as data: a style is a `Design`.

use client::map::world::Style;
use model::Solid;

use super::{
    super::{
        svg::document,
        symbol::{Emblem, FOUND_OPACITY, Look, Marker, check, emblem, hex, ink},
    },
    Detail, PALETTE, lightened,
};

struct Design {
    small: Template<'static>,
    full: Template<'static>,
    tracked: Template<'static>,
    aimed: Template<'static>,
    label: LabelAt,
}

/// Where a pin's label goes. The way pins of one place part and the shoulder their count is on follow from it.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum LabelAt {
    Above,
    /// The pin's picture is the beginning of its flag.
    Beside,
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub enum WorldMarker {
    Pin(Style, Detail),
    /// The icon on the faces of a 3D model.
    ModelIcon,
    /// A 3D model as the settings show it, flat.
    Model(Solid),
}

/// A marker but for its colors and icon, drawn round the pin's place, which is at 0, 0.
#[derive(Clone, Copy)]
pub(in crate::map::markers) struct Template<'a> {
    /// What of it is seen: left, top, width and height.
    view: [f64; 4],
    scale: f64,
    /// Where the icon goes: its left, top and side. None is shown without.
    icon: Option<(f64, f64, f64)>,
    /// Nothing is round the icon: it takes the pin's color and an edge of its own.
    bare: bool,
    /// `{fill}` is the pin's color, `{rim}` tells the tracked pin and the one aimed at.
    svg: &'a str,
}

const DOT: Template = Template {
    view: [-6., -6., 12., 12.],
    scale: 1.,
    icon: None,
    bare: false,
    svg: r##"<circle r="5.5" fill="#fff" fill-opacity="0.4"/><circle r="5" fill="#080b12"/><circle r="3.25" fill="{fill}"/>"##,
};
const BADGE: Template = Template {
    view: [-16., -33., 32., 34.],
    icon: Some((-7.5, -25.5, 15.)),
    svg: r##"<path d="M-5-5.5H5L0 0Z" fill="#080b12"/><circle cy="-18" r="12.75" fill="{fill}" stroke="#080b12" stroke-width="1.5"/>"##,
    ..DOT
};
const RINGED: Template = Template {
    view: [-18., -39., 36., 40.],
    icon: Some((-7.5, -28.5, 15.)),
    svg: r##"<path d="M-5-5H5L0 0Z" fill="#080b12"/><circle cy="-21" r="16.5" fill="#080b12" fill-opacity="0.7"/><circle cy="-21" r="15.5" fill="{rim}"/><circle cy="-21" r="12.75" fill="{fill}" stroke="#080b12" stroke-width="1.5"/>"##,
    ..BADGE
};
/// Round on the left, flat on the right.
const PENNANT: Template = Template {
    view: [-13.5, -32.25, 25.5, 33.],
    icon: Some((-7.5, -25.875, 15.)),
    svg: r##"<path d="M-4-6H4L0 0Z" fill="#080b12"/><path d="M0-31.125H9.375a1.875 1.875 0 0 1 1.875 1.875V-7.5a1.875 1.875 0 0 1-1.875 1.875H0a12.75 12.75 0 0 1 0-25.5Z" fill="{fill}" stroke="#080b12" stroke-width="1.125"/>"##,
    ..DOT
};
const PENNANT_RINGED: Template = Template {
    view: [-16.5, -35.25, 31.5, 36.],
    icon: Some((-7.5, -26.625, 15.)),
    svg: r##"<defs><path id="body" d="M0-31.125H9.375a1.875 1.875 0 0 1 1.875 1.875V-7.5a1.875 1.875 0 0 1-1.875 1.875H0a12.75 12.75 0 0 1 0-25.5Z"/></defs><path d="M-4-4.5H4L0 0Z" fill="#080b12"/><g transform="translate(0 -0.75)" stroke-linejoin="round"><use href="#body" fill="none" stroke="#080b12" stroke-opacity="0.7" stroke-width="6.4"/><use href="#body" fill="none" stroke="{rim}" stroke-width="4.9"/><use href="#body" fill="{fill}" stroke="#080b12" stroke-width="1.125"/></g>"##,
    ..PENNANT
};
const BARE: Template = Template { view: [-17., -30., 34., 31.], icon: Some((-11., -24., 22.)), bare: true, svg: "", ..DOT };
const UNDERLINED: Template = Template {
    view: [-17., -30., 34., 38.],
    svg: r##"<rect x="-12" y="2" width="24" height="5" rx="2.5" fill="#080b12" fill-opacity="0.85"/><rect x="-11" y="3" width="22" height="3" rx="1.5" fill="{rim}"/>"##,
    ..BARE
};
const MODEL_ICON: Template = Template { view: [-32., -32., 64., 64.], icon: Some((-29., -29., 58.)), bare: true, svg: "", ..DOT };
const DIAMOND: Template = Template {
    view: [-17., -33., 34., 34.],
    icon: Some((-6.5, -22.5, 13.)),
    svg: r##"<path d="M0-31L15-16 0-1-15-16Z" fill="{fill}" stroke="#080b12" stroke-width="2" stroke-linejoin="round"/>"##,
    ..DOT
};
const DIAMOND_RINGED: Template = Template {
    view: [-21., -41., 42., 42.],
    icon: Some((-6.5, -26.5, 13.)),
    svg: r##"<path d="M0-40L20-20 0 0-20-20Z" fill="#080b12" fill-opacity="0.7"/><path d="M0-38.5L18.5-20 0-1.5-18.5-20Z" fill="{rim}"/><path d="M0-35L15-20 0-5-15-20Z" fill="{fill}" stroke="#080b12" stroke-width="1.5"/>"##,
    ..DIAMOND
};
/// Of the models, about as `overlay::models` has them: a unit is 32 pixels.
const MODEL: [f64; 4] = [-16., -40., 32., 40.];
const MEDAL: Template = Template {
    view: MODEL,
    svg: r##"<path d="M-3.4 -16H3.4L0 -1.3Z" fill="{fill}"/><circle cy="-28" r="10.7" fill="{fill}"/><circle cy="-28" r="8" fill="#080b12"/><circle cy="-28" r="3" fill="#fff"/>"##,
    ..DOT
};
const BEACON: Template = Template {
    view: MODEL,
    svg: r##"<g fill="none" stroke="{fill}" stroke-width="1.5"><ellipse cy="-4.6" rx="5.7" ry="2"/><ellipse cy="-14.4" rx="4.8" ry="1.7"/><ellipse cy="-24.3" rx="3.9" ry="1.4"/><ellipse cy="-34.1" rx="3" ry="1.1"/></g>"##,
    ..DOT
};
const CHEVRONS: Template = Template {
    view: MODEL,
    svg: r##"<path d="M-6.4 -13.6L0 -9.6L6.4 -13.6M-7.8 -24.1L0 -19.2L7.8 -24.1M-9.3 -34.6L0 -28.8L9.3 -34.6" fill="none" stroke="{fill}" stroke-width="3.2"/>"##,
    ..DOT
};

const fn sized(scale: f64, template: Template<'static>) -> Template<'static> {
    Template { scale, ..template }
}

const ROUND: Design = Design {
    small: sized(20. / 24., BADGE),
    full: sized(26. / 24., BADGE),
    tracked: sized(26. / 24., RINGED),
    aimed: sized(32. / 24., RINGED),
    label: LabelAt::Above,
};
const FLAG: Design = Design {
    small: PENNANT,
    full: sized(4. / 3., PENNANT),
    tracked: sized(4. / 3., PENNANT_RINGED),
    aimed: sized(1.45, PENNANT_RINGED),
    label: LabelAt::Beside,
};
const ICON: Design =
    Design { small: sized(18. / 22., BARE), full: BARE, tracked: UNDERLINED, aimed: sized(28. / 22., UNDERLINED), label: LabelAt::Above };
const DIAMONDS: Design = Design {
    small: sized(0.8, DIAMOND),
    full: sized(1.05, DIAMOND),
    tracked: sized(1.05, DIAMOND_RINGED),
    aimed: sized(1.3, DIAMOND_RINGED),
    label: LabelAt::Above,
};

impl Design {
    fn of(style: Style) -> &'static Self {
        match style {
            Style::Round => &ROUND,
            Style::Flag => &FLAG,
            Style::Icon => &ICON,
            Style::Diamond => &DIAMONDS,
        }
    }

    fn template(&self, detail: Detail) -> &Template<'static> {
        match detail {
            Detail::Dot => &DOT,
            Detail::Small => &self.small,
            Detail::Full => &self.full,
            Detail::Tracked => &self.tracked,
            Detail::Aimed => &self.aimed,
        }
    }
}

impl LabelAt {
    pub fn of(style: Style) -> Self {
        Design::of(style).label
    }
}

impl<'a> Template<'a> {
    pub fn custom(mark: &'a model::styles::Mark, detail: Detail) -> Self {
        let [left, top, side] = mark.icon;
        let scale = if detail == Detail::Small { 0.75 } else { 1. };
        Self { view: mark.view, scale, icon: Some((left, top, side)), bare: false, svg: &mark.svg }
    }

    /// Half the icon's side and its centre above the foot.
    pub fn head(&self) -> [f32; 2] {
        self.icon.map_or([0.; 2], |(_, top, side)| [side / 2., -top - side / 2.].map(|at| (at * self.scale) as f32))
    }

    pub fn of(marker: WorldMarker) -> &'static Template<'static> {
        match marker {
            WorldMarker::Pin(style, detail) => Design::of(style).template(detail),
            WorldMarker::ModelIcon => &MODEL_ICON,
            WorldMarker::Model(Solid::Medal) => &MEDAL,
            WorldMarker::Model(Solid::Beacon) => &BEACON,
            WorldMarker::Model(Solid::Chevrons) => &CHEVRONS,
        }
    }

    /// How far to the right of the pin's place it goes.
    pub fn right(&self) -> f32 {
        ((self.view[0] + self.view[2]) * self.scale) as f32
    }

    pub fn size(&self) -> (f64, f64) {
        (self.view[2] * self.scale, self.view[3] * self.scale)
    }

    /// The pin's place in the picture.
    pub fn tip(&self) -> (f64, f64) {
        (-self.view[0] * self.scale, -self.view[1] * self.scale)
    }

    pub fn icon(&self) -> Option<(f64, f64, f64)> {
        let (left, top, side) = self.icon?;
        Some(((left - self.view[0]) * self.scale, (top - self.view[1]) * self.scale, side * self.scale))
    }

    pub fn draw(&self, marker: Marker, icon: Emblem<'_>) -> String {
        let rim = if marker.look == Look::Selected { PALETTE.accent } else { PALETTE.light };
        let body = self.svg.replace("{fill}", &hex(marker.fill)).replace("{rim}", &hex(rim));
        let placed = |x: f64, y: f64, part: String| format!(r#"<g transform="translate({x} {y})">{part}</g>"#);
        // The map's marker has its head round 12, 12 and its check round 20, 4: here on the icon's corner, clear of a picture.
        let (icon, check) = self.icon.map_or_else(Default::default, |(left, top, side)| {
            let icon = if self.bare { bare(icon, marker.fill, side) } else { emblem(icon, ink(marker.fill, PALETTE), side) };
            let check = check(marker.found, PALETTE);
            (placed(left + side / 2. - 12., top + side / 2. - 12., icon), placed(left + side - 20., top - 4., check))
        });
        let opacity = if marker.found { FOUND_OPACITY } else { 1. };
        document(self.view, &format!(r#"<g opacity="{opacity}">{body}{icon}</g>{check}"#))
    }
}

/// Its edge is dark, so that it holds on any ground.
fn bare(icon: Emblem<'_>, fill: u32, side: f64) -> String {
    let (at, fill) = (12. - side / 2., hex(lightened(fill)));
    match icon {
        Emblem::Picture => String::new(),
        Emblem::Glyph(path) => format!(
            r##"<path transform="translate({at} {at}) scale({side})" d="{path}" fill="{fill}" stroke="#080b12" stroke-width="0.19" stroke-linejoin="round" paint-order="stroke"/>"##
        ),
        Emblem::Default => format!(r##"<circle cx="12" cy="12" r="8" fill="{fill}" stroke="#080b12" stroke-width="2"/>"##),
    }
}
