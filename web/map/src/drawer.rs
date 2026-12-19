use gpui::{
    Axis, Context, Div, Entity, HitboxBehavior, SharedString, Stateful, StyleRefinement, Toggled, TouchDragEvent, TouchPhase, Window,
    canvas, component::h_flex, div, img, prelude::*, px, relative,
};
use map_view::{Action, Card, CardChanged, Stage, TilesSettled};
use tweak_ui::{
    Role, Text, motion, tokens,
    widgets::{self, Press, Size, Variant, checkbox, clipped, icon, icon_button, pop, pressable, text},
};

use crate::header;

pub const HEIGHT: f32 = 218.;
const GAP: f32 = 10.;
const CLOSE: f32 = 44.;

pub struct Probe {
    stage: Entity<Stage>,
    card: Option<Card>,
    open: bool,
    pull: Option<f32>,
    offset: f32,
}

fn signal(name: &str) {
    let event = web_sys::Event::new(name).unwrap();
    let _ = web_sys::window().unwrap().dispatch_event(&event);
}

impl Probe {
    pub fn new(stage: Entity<Stage>, cx: &mut Context<Self>) -> Self {
        cx.subscribe(&stage, |_, _, _: &TilesSettled, _| signal("probe-tiles")).detach();
        cx.subscribe(&stage, |root, stage, _: &CardChanged, cx| {
            let card = stage.read(cx).card();
            if root.open != card.is_some() {
                root.open = card.is_some();
                signal(if root.open { "probe-open" } else { "probe-close" });
            }
            if let Some(card) = card {
                root.pull = None;
                root.card = Some(card);
            }
            cx.notify();
        })
        .detach();
        Self { stage, card: None, open: false, pull: None, offset: HEIGHT + GAP }
    }

    pub fn stats(&self, cx: &gpui::App) -> String {
        let mut state = serde_json::to_value(self.stage.read(cx).stats()).unwrap();
        state["drawer"] = serde_json::json!(self.offset);
        if let Some(card) = &self.card
            && self.open
        {
            state["selected"] = serde_json::json!(card.id.as_ref());
            state["found"] = card.found.into();
            state["tracked"] = card.tracked.into();
        }
        state.to_string()
    }

    pub fn dismiss(&self, cx: &mut Context<Self>) -> bool {
        self.stage.update(cx, |stage, cx| stage.dismiss(cx))
    }

    fn swipe(&mut self, event: &TouchDragEvent, cx: &mut Context<Self>) {
        if !self.open {
            return;
        }
        let dy = f32::from(event.position.y - event.start_position.y).clamp(0., HEIGHT);
        match event.phase {
            TouchPhase::Started => self.pull = Some(0.),
            _ if self.pull.is_none() => return,
            TouchPhase::Moved => self.pull = Some(dy),
            TouchPhase::Ended if dy >= HEIGHT * 0.3 => {
                self.pull = Some(dy);
                self.dismiss(cx);
            }
            TouchPhase::Ended | TouchPhase::Cancelled => self.pull = None,
        }
        cx.notify();
    }

    fn action(&self, button: Stateful<Div>, id: SharedString, action: Action, cx: &Context<Self>) -> Stateful<Div> {
        button.keeps_focus().on_press_unless(
            !self.open,
            cx.listener(move |root, _, _, cx| {
                root.stage.update(cx, |stage, cx| stage.act(&id, action, cx));
            }),
        )
    }

    fn drawer(&mut self, window: &mut Window, cx: &mut Context<Self>) -> Option<Stateful<Div>> {
        let progress = motion::arrive("pin-drawer", self.open, window, cx).progress;
        self.offset = (HEIGHT + GAP) * (1. - progress) + self.pull.unwrap_or(0.) * progress;
        if !self.open && progress == 0. {
            self.card = None;
            self.pull = None;
        }
        let card = self.card.as_ref()?;
        let tk = tokens(cx);
        let close = icon_button("card-close", env!("close"), icon("icons/close.svg", 14., tk.color.text_3), CLOSE, cx);
        let head = header::head(
            None::<Div>,
            header::badge(card.color, img(card.glyph.clone()).size(px(20.)), cx),
            header::title(header::name(card.name.clone(), cx), card.category, cx),
            self.action(close, card.id.clone(), Action::Close, cx),
            cx,
        );
        let control = |id, label, active| {
            let (variant, role) = if active { (Variant::Soft, Role::Accent) } else { (Variant::Outline, Role::Neutral) };
            pressable(id, label, variant, role, Size::Md, cx).flex_1().min_w_0().h(px(46.)).px(tk.u(2.)).aria_toggled(if active {
                Toggled::True
            } else {
                Toggled::False
            })
        };
        let name = if card.found { env!("map-found") } else { env!("map-mark-found") };
        let found = control("card-found", name, card.found)
            .flex_none()
            .w(relative(0.4))
            .child(checkbox("card-found-box", name, card.found, cx))
            .child(clipped("found-label", Text::Label, env!("map-found")).min_w_0());
        let name = if card.tracked { env!("map-route-stop-tracking") } else { env!("map-route-track") };
        let track = control("card-track", name, card.tracked).child(clipped("track-label", Text::Label, name).min_w_0());
        let foot = h_flex()
            .flex_none()
            .gap(tk.u(2.))
            .p(tk.u(3.5))
            .border_t_1()
            .border_color(tk.color.stroke_2)
            .child(self.action(found, card.id.clone(), Action::Found, cx))
            .child(self.action(track, card.id.clone(), Action::Track, cx));
        let handle = div().flex_none().mt(px(10.)).mx_auto().w(px(44.)).h(px(4.)).rounded_full().bg(tk.color.text_4);
        let description = text(Text::Body, card.description.clone(), cx)
            .text_color(tk.color.text_2)
            .line_height(relative(1.2))
            .px(tk.u(3.5))
            .pt(tk.u(1.))
            .flex_1()
            .min_h_0()
            .overflow_hidden();
        let root = cx.entity();
        let swipe = canvas(
            |bounds, window, _| window.insert_hitbox(bounds, HitboxBehavior::Normal),
            move |_, hit, window, _| {
                window.on_axis_drag(&hit, Axis::Vertical, root.entity_id(), move |event, _, cx| {
                    root.update(cx, |root, cx| root.swipe(event, cx));
                });
            },
        )
        // Axis reservations consume taps too. Keep the close button and footer outside the drag surface.
        .absolute()
        .left_0()
        .right(px(CLOSE) + tk.u(header::CLOSE_INSET))
        .top_0()
        .bottom_0();
        let body = div().relative().flex().flex_col().flex_1().min_h_0().child(handle).child(head).child(description).child(swipe);
        let margin = GAP.max((f32::from(window.viewport_size().width) - 480.) / 2.);
        Some(
            pop(cx)
                .id("pin-drawer")
                .occlude()
                .absolute()
                .left(px(margin))
                .right(px(margin))
                .bottom(px(GAP - self.offset))
                .h(px(HEIGHT))
                .flex()
                .flex_col()
                .overflow_hidden()
                .child(body)
                .child(foot),
        )
    }
}

impl Render for Probe {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        widgets::navigable(div().size_full().relative().overflow_hidden())
            .child(self.stage.clone().cached(StyleRefinement::default().size_full()))
            .children(self.drawer(window, cx))
    }
}
