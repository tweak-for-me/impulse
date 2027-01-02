//! The gallery of how a pin may look in the game.

use client::map::world::{Settings, Style};
use gpui_kit::{App, Context, Div, Window, component::v_flex, div, prelude::*, px};
use i18n::Key;
use model::Solid;
use tweak_ui::{
    Radius, tokens,
    widgets::{Dropdown, MenuEvent, RadioGroup, RadioLook, radio_group},
};

use super::{
    Pins,
    preview::{examples, ground, laid},
};
use crate::{
    map::markers::{Detail, DrawnPin, GroupIcon, Label, LabelAt, Marker, WorldMarker, WorldPin, lightened},
    ui::{key, select::select_face, text::t, tweaks::titled},
};

/// Room for the highest.
const HEIGHT: f32 = 50.;
/// For the name on a flag.
const ROOM: u16 = 44;
/// Where the map has no group with a color.
const FILL: u32 = 0x7ce6ab;

const SOLIDS: [(Option<Solid>, Key); 4] = [
    (None, key::OFF),
    (Some(Solid::Medal), key::WORLD_SOLID_MEDAL),
    (Some(Solid::Beacon), key::WORLD_SOLID_BEACON),
    (Some(Solid::Chevrons), key::WORLD_SOLID_CHEVRONS),
];

fn name(style: Style) -> Key {
    match style {
        Style::Round => key::WORLD_STYLE_ROUND,
        Style::Flag => key::WORLD_STYLE_FLAG,
        Style::Icon => key::WORLD_STYLE_ICON,
        Style::Diamond => key::WORLD_STYLE_DIAMOND,
    }
}

/// Over an option's name.
fn tile(drawn: DrawnPin, window: &Window, cx: &App) -> Div {
    let round = (tokens(cx).radius(Radius::Base) - px(1.)).max(px(0.));
    let ground = div().w_full().h(px(HEIGHT)).flex().items_center().justify_center().rounded_t(round).bg(ground(cx));
    ground.child(laid(drawn, window).0)
}

impl Pins {
    pub(super) fn packs(&self, cx: &Context<Self>) -> Option<Div> {
        let (names, at) = self.settings.read(cx).pin_choices();
        if names.len() < 2 {
            return None;
        }
        let (settings, snapshot) = (self.settings.clone(), names.clone());
        let pick = move |index, cx: &mut App| settings.update(cx, |s, cx| s.pick_pins(&snapshot, index, cx));
        let title = t(cx, key::WORLD_STYLE);
        let tk = tokens(cx);
        let block = v_flex().gap(tk.u(1.)).pb(tk.u(1.)).child(titled(key::WORLD_STYLE, None, cx));
        if names.len() <= 5 {
            return Some(block.child(radio_group("world-pack", title, names.iter().cloned(), at, move |i, _, cx| pick(i, cx))));
        }
        let pins = cx.weak_entity();
        let event = move |event, _: &mut Window, cx: &mut App| {
            pins.update(cx, |pins, cx| {
                pins.choosing = matches!(event, MenuEvent::Open(true));
                if let MenuEvent::Pick(at) = event {
                    pick(at, cx);
                }
                cx.notify();
            })
            .ok();
        };
        let face = |label| select_face("world-pack", label, cx).w_full();
        Some(block.child(Dropdown::windowed(face, title, names.clone(), at, tk.px(320.), event).open(self.choosing)))
    }

    pub(super) fn styles(&mut self, now: Settings, window: &Window, cx: &App) -> RadioGroup {
        let board = self.board.read(cx);
        let (fill, face, _) = examples(board).first().copied().unwrap_or((FILL, None, ""));
        let pictures = Style::ALL.map(|style| {
            // A flag is told from the rest by what goes on from its marker.
            let label = (LabelAt::of(style) == LabelAt::Beside).then(|| Label {
                name: Some((t(cx, key::WORLD_CAMP), None)),
                room: ROOM,
                distance: 12.,
            });
            let (marker, icon) = (Marker::plain(fill), board.icon(face, cx));
            let pin = WorldPin { style, detail: Detail::Small, marker, icon, count: 1, label };
            tile(self.images.world_pin(&pin, window.scale_factor(), cx), window, cx)
        });
        let at = Style::ALL.iter().position(|&style| style == now.style).unwrap_or(0);
        let set = self.change(|world, at: usize| world.style = Style::ALL[at]);
        let names = Style::ALL.map(|style| t(cx, name(style)));
        let looks = radio_group("world-style", t(cx, key::WORLD_STYLE), names, at, move |at, _, cx| set(at, cx));
        looks.look(RadioLook::Tiles(4)).pictures(pictures).pb(tokens(cx).u(1.))
    }

    pub(super) fn solids(&mut self, now: Settings, window: &Window, cx: &App) -> Div {
        let fill = examples(self.board.read(cx)).first().map_or(FILL, |example| example.0);
        let (marker, scale) = (Marker::plain(lightened(fill)), window.scale_factor());
        let pictures = SOLIDS.map(|(solid, _)| {
            let model = solid.map(WorldMarker::Model);
            let marker = model.and_then(|model| self.images.world_marker(marker, GroupIcon::Default, model, scale, cx));
            tile(DrawnPin { marker, ..DrawnPin::default() }, window, cx)
        });
        let at = SOLIDS.iter().position(|&(solid, _)| solid == now.solid).unwrap_or(0);
        let set = self.change(|world, at: usize| world.solid = SOLIDS[at].0);
        let names = SOLIDS.map(|(_, name)| t(cx, name));
        let models = radio_group("world-solid", t(cx, key::WORLD_SOLID), names, at, move |at, _, cx| set(at, cx));
        let models = models.look(RadioLook::Tiles(4)).pictures(pictures);
        let tk = tokens(cx);
        v_flex().gap(tk.u(1.)).pb(tk.u(1.)).child(titled(key::WORLD_SOLID, None, cx)).child(models)
    }
}
