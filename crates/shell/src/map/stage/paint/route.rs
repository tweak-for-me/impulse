//! The tracked pin on the stage: dots from the player to it with the distance at their middle, and the pin itself over
//! the rest.

use gpui_kit::{App, BorderStyle, Bounds, Context, Div, Hsla, Window, component::h_flex, div, point, prelude::*, px, quad, size};
use model::Point;
use tweak_ui::{
    Text, tokens,
    widgets::{Press, WithTip, clipped, dot, icon, icon_button, text as styled_text},
};

use super::label::{LabelStyle, text};
use crate::{
    map::{
        MARGIN,
        board::{Board, Place},
        stage::{PaintLook, Stage, camera::Camera, motion::Walk},
        words::reading,
    },
    ui::{assets::Icon, floating, key, text::t},
};

// The dots' spacing and radius, and the glow's; a longer route spaces them wider rather than draw more.
const STEP: f64 = 14.;
const MOST: f64 = 240.;
const DOT: f64 = 2.2;
const GLOW: f64 = 5.;
// The distance rides this far above the route's middle.
const ABOVE: f32 = 12.;
const STRIP: f32 = 400.;

/// What a frame draws of the route, copied out of the board.
pub(super) struct Routing {
    pub place: Place,
    pub at: Point,
    pub distance: Option<f64>,
}

impl Stage {
    pub(super) fn paint_route(&mut self, route: &Routing, camera: &Camera, look: &PaintLook, window: &mut Window, cx: &mut App) {
        let Some(Walk { at: player, .. }) = self.player else { return };
        let (area, origin) = (self.size(), self.bounds.origin);
        let (from, to) = (camera.to_view(player, area), camera.to_view(route.at, area));
        let length = (to.0 - from.0).hypot(to.1 - from.1);
        if length < STEP / 2. {
            return;
        }
        let color = look.accent;
        let dot = |at: (f64, f64), radius: f64, color: Hsla, window: &mut Window| {
            let bounds = Bounds::new(
                origin + point(px((at.0 - radius) as f32), px((at.1 - radius) as f32)),
                size(px(radius as f32 * 2.), px(radius as f32 * 2.)),
            );
            window.paint_quad(quad(bounds, px(radius as f32), color, px(0.), color, BorderStyle::default()));
        };
        let dots = ((length / (length / MOST).max(STEP)) as usize).max(1);
        let on_view = |(x, y): (f64, f64)| x > -GLOW && y > -GLOW && x < area.0 + GLOW && y < area.1 + GLOW;
        for index in 1..dots {
            let t = index as f64 / dots as f64;
            let at = (from.0 + (to.0 - from.0) * t, from.1 + (to.1 - from.1) * t);
            if on_view(at) {
                dot(at, GLOW, Hsla { a: 0.16, ..color }, window);
                dot(at, DOT, color, window);
            }
        }
        if let Some(distance) = route.distance {
            let whole = distance.round() as i64;
            let label = match &self.shown.route {
                Some((held, label)) if *held == whole => label.clone(),
                _ => {
                    let label = whole.to_string().into();
                    self.shown.route = Some((whole, label));
                    self.shown.route.as_ref().map(|(_, label)| label.clone()).unwrap_or_default()
                }
            };
            let middle = origin + point(px(((from.0 + to.0) / 2.) as f32), px(((from.1 + to.1) / 2.) as f32 - ABOVE));
            let style = LabelStyle { height: look.count_size, color, shadow: true };
            text(label, middle, style, look, window, cx);
        }
    }

    /// Bottom middle, while a pin is tracked here, in one row: its name, and at the other end how far with NEXT UNFOUND and
    /// STOP as icons. Their buttons keep the focus in the map, whose keys work on.
    pub(in crate::map::stage) fn strip(&self, board: &Board, cx: &Context<Self>) -> Option<Div> {
        let to = board.routed()?;
        let tk = tokens(cx);
        let words = board.course(&to).map_or_else(|| t(cx, key::MAP_ROUTE_WAITING), |course| reading(&course, cx));
        let button = |id: &'static str, name: gpui_kit::SharedString, glyph: Icon| {
            icon_button(id, name, icon(glyph.path(), 13., tk.color.text_2), 24., cx).keeps_focus().tipped()
        };
        let next = button("route-next", t(cx, key::MAP_ROUTE_NEXT), Icon::ChevronRight)
            .on_press(cx.listener(|stage, _, _, cx| stage.board.update(cx, |board, cx| board.track_next(cx))));
        let stop = button("route-stop", t(cx, key::MAP_ROUTE_STOP), Icon::Close)
            .on_press(cx.listener(|stage, _, _, cx| stage.board.update(cx, |board, cx| board.untrack(cx))));
        let name = h_flex()
            .flex_1()
            .min_w_0()
            .gap(tk.u(2.))
            .items_center()
            .child(dot(tk.color.accent.base, 8., cx))
            .child(clipped("route-name", Text::Name, to.name.to_owned()).flex_1().min_w_0().text_color(tk.color.text_1));
        let way = h_flex()
            .flex_none()
            .gap(tk.u(1.))
            .items_center()
            .child(styled_text(Text::Meta, words, cx).text_color(tk.color.text_2).whitespace_nowrap().mr(tk.u(1.)))
            .child(next)
            .child(stop);
        let strip = floating(cx)
            .occlude()
            .w(px(STRIP))
            .px(tk.u(3.))
            .py(tk.u(2.))
            .child(h_flex().gap(tk.u(3.)).items_center().child(name).child(way));
        Some(div().absolute().bottom(px(MARGIN)).left_0().right_0().flex().justify_center().child(strip))
    }
}
