//! What the overlay adds to the map's camera and pin settings: the live camera and where the position comes from, and the way
//! to see the pins change in the game.

use gpui_kit::{
    App, Context, Entity, IntoElement, Render, Window,
    component::{h_flex, v_flex},
    div,
    prelude::*,
    px,
};
use i18n::{Arg, Key};
use model::CanvasEvent;
use tweak_ui::{
    Radius, Role, Text, tokens,
    widgets::{Edge, Press, Shade, Size, Variant, WithTip, bar, button, icon, setting_row, spinner, text, tip},
};

use crate::{
    library::Library,
    map::Maps,
    overlay::{Layer, camera::GameCamera, in_game::InGameEvent},
    run::Runs,
    settings::Settings,
    trainer::Trainers,
    ui::{
        assets::Icon,
        key, redraw_on,
        text::{t, tf},
        tweaks::{INSET, titled},
    },
};

/// As high as the readout.
const SIGN: f32 = 28.;

/// SEE IN THE GAME, and back: only while pins stand there.
pub(super) struct Look {
    layer: Entity<Layer>,
    game_camera: Entity<GameCamera>,
    settings: Entity<Settings>,
}

impl Look {
    pub fn new(layer: Entity<Layer>, game_camera: &Entity<GameCamera>, settings: &Entity<Settings>, cx: &mut Context<Self>) -> Self {
        redraw_on(&[&layer, game_camera, settings], cx);
        // The sidebar it is in shows what works in the game as it runs (`InGame::inside`).
        let in_game = layer.read(cx).in_game.clone();
        cx.subscribe(&in_game, |_, _, event: &InGameEvent, cx| {
            if !matches!(event, InGameEvent::Canvas(CanvasEvent::Input { .. })) {
                cx.notify();
            }
        })
        .detach();
        Self { layer, game_camera: game_camera.clone(), settings: settings.clone() }
    }
}

impl Render for Look {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let layer = self.layer.read(cx);
        let peeking = layer.peeking();
        let (label, role) = if peeking { (key::WORLD_LOOK_BACK, Role::Accent) } else { (key::WORLD_LOOK, Role::Neutral) };
        let stand = layer.is_over() && self.game_camera.read(cx).found() && self.settings.read(cx).prefs().world.shows_pins();
        if !peeking && !stand {
            return div().hidden();
        }
        div().pt(tokens(cx).u(1.)).child(
            button("world-look", t(cx, label), Variant::Outline, role, Size::Sm, cx)
                .w_full()
                .on_press(cx.listener(move |look, _, _, cx| look.layer.update(cx, |layer, cx| layer.peek(!peeking, cx)))),
        )
    }
}

pub(super) struct Camera {
    game_camera: Entity<GameCamera>,
    maps: Entity<Maps>,
    library: Entity<Library>,
    runs: Entity<Runs>,
    settings: Entity<Settings>,
}

impl Camera {
    pub fn new(
        game_camera: Entity<GameCamera>,
        maps: &Entity<Maps>,
        library: &Entity<Library>,
        runs: &Entity<Runs>,
        trainers: &Entity<Trainers>,
        settings: &Entity<Settings>,
        cx: &mut Context<Self>,
    ) -> Self {
        redraw_on(&[&game_camera, library, runs, trainers, settings], cx);
        Self { game_camera, maps: maps.clone(), library: library.clone(), runs: runs.clone(), settings: settings.clone() }
    }

    fn state<'a>(&self, cx: &'a App) -> (Key, Option<&'a GameCamera>) {
        let game = self.runs.read(cx).live_game();
        if game.is_none() || game != self.library.read(cx).opened().map(|game| &game.id) {
            return (key::OVERLAY_WORLD_WAITS, None);
        }
        let camera = self.game_camera.read(cx);
        (camera.status_text(cx), Some(camera))
    }
}

/// `None`: nothing to look for it in.
fn role(state: Key) -> Option<Role> {
    match state {
        key::OVERLAY_WORLD_SEES => Some(Role::Accent),
        key::OVERLAY_WORLD_LOOKS => Some(Role::Warning),
        key::OVERLAY_WORLD_UNFOUND => Some(Role::Danger),
        _ => None,
    }
}

impl Render for Camera {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let (state, camera) = self.state(cx);
        let finds = camera.is_some_and(|camera| camera.can_find(cx));
        if camera.is_none() && !self.settings.read(cx).prefs().world.on {
            return div().hidden();
        }
        let tk = tokens(cx);
        let lamp = role(state).map_or(tk.color.text_4, |role| tk.color.tone(role).base);
        let follows_camera = self.maps.read(cx).follows_camera(cx);
        let source = match follows_camera {
            Some(true) => key::WORLD_SOURCE_CAMERA,
            Some(false) => key::WORLD_SOURCE_TRAINER,
            None => key::WORLD_SOURCE_NONE,
        };
        let told = camera.filter(|_| follows_camera == Some(true)).and_then(|camera| camera.learned_player_distance(cx));
        let source = camera.map(|_| text(Text::Meta, t(cx, source), cx).text_color(tk.color.text_3));
        let status = v_flex().min_w_0().child(titled(state, None, cx)).children(source).children(told.map(|n| {
            let distance = tf(cx, key::OVERLAY_WORLD_BEHIND_TOLD, &[("n", Arg::Num(n.round().into()))]);
            text(Text::Meta, distance, cx).text_color(tk.color.text_3)
        }));
        let status = h_flex().min_w_0().gap(tk.u(2.)).child(Shade::Solid(lamp).square(7.)).child(status);
        let find = div().flex_none().when(finds, |place| {
            place.child(
                button("world-camera", t(cx, key::OVERLAY_WORLD_FIND), Variant::Outline, Role::Neutral, Size::Sm, cx)
                    .on_press(cx.listener(|camera, _, _, cx| camera.game_camera.update(cx, |game_camera, cx| game_camera.find(cx)))),
            )
        });
        bar(Edge::Top, cx).flex_none().px(tk.u(INSET)).py(tk.u(1.5)).child(setting_row(status, find, cx))
    }
}

/// The camera's state as an icon, beside the map's readout.
pub(super) struct Sign(Entity<Camera>);

impl Sign {
    pub fn new(camera: Entity<Camera>, cx: &mut Context<Self>) -> Self {
        redraw_on(&[&camera], cx);
        Self(camera)
    }
}

impl Render for Sign {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let (state, _) = self.0.read(cx).state(cx);
        let chip = div().id("world-sign");
        let Some(role) = role(state) else { return chip.hidden().into_any_element() };
        let tk = tokens(cx);
        let tone = tk.color.tone(role);
        let looks = state == key::OVERLAY_WORLD_LOOKS;
        chip.relative()
            .flex()
            .items_center()
            .justify_center()
            .size(px(SIGN))
            .rounded(tk.radius(Radius::Base))
            .border_1()
            .border_color(tone.edge)
            .bg(tk.color.scrim)
            .child(icon(Icon::Camera.path(), if looks { 11. } else { 14. }, tone.ink))
            .when(looks, |chip| chip.child(spinner(Icon::Loader.path(), 22., tone.ink, cx).absolute()))
            .occlude()
            .tip(tip(t(cx, state)))
            .into_any_element()
    }
}
