//! What floats over the map and moves with it: the hovered pin's chip, the corner's buttons and menus, the player's
//! readout.

use client::map::state::Look;
use gpui_kit::{
    AnyElement, App, ClickEvent, Context, Div, Entity, Hsla, IntoElement, Role as Aria, SharedString, Stateful, Transformation, Window,
    base::Align,
    component::{h_flex, v_flex},
    div, img,
    prelude::*,
    px, radians,
};
use i18n::{Arg, Key};
use model::Map;
use tweak_ui::{
    Radius, Text, tokens,
    widgets::{
        Anchor, Popover, Press, Side, Size, WithTip, anchor_if, control as kit_control, icon, menu_control, popover, radio_group, rule,
        switch, text, tip,
    },
};

use super::{
    Stage,
    input::{Grip, KEY_ZOOM},
    player::player_menu,
};
use crate::{
    Load,
    map::{
        BUTTON, MARGIN,
        board::Board,
        kind,
        markers::HEAD_ABOVE,
        more::{More, WIDTH as MORE_WIDTH},
        pictures::{fill, picture, stand_in},
    },
    ui::{
        anchor,
        assets::Icon,
        floating, key,
        menu::menu_title,
        text::{failed, t, text as source_text, tf},
    },
};

const CHIP_WIDTH: f32 = 260.;
// 16:9 across the chip.
const CHIP_PICTURE: f32 = 146.;
// The chip's height below its picture, about.
const CHIP_TEXT: f32 = 76.;
const LAYERS_WIDTH: f32 = 260.;

/// What the corner shows beside its buttons.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Menu {
    Closed,
    Layers,
    More,
    Media,
}

impl Stage {
    /// Escape: a drag, the corner's menu or THIS SPOT; false when there was none. The focus goes to the map: where it was is
    /// drawn no more.
    pub fn close_top(&mut self, window: &mut Window, cx: &mut Context<Self>) -> bool {
        if self.drag.take().is_some_and(|drag| drag.moved || matches!(drag.grip, Grip::Told(_))) {
            // What was on its way stays where it was.
            cx.notify();
        } else if self.menu != Menu::Closed {
            self.take_focus(window, cx);
            self.set_menu(Menu::Closed, cx);
        } else if self.shown.target.is_some() {
            self.close_spot(window, cx);
        } else {
            return false;
        }
        true
    }

    /// The focus goes to the map before what its actions open takes it.
    pub(super) fn close_spot(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.take_focus(window, cx);
        self.shown.target = None;
        cx.notify();
    }

    /// FOLLOW ME, while the map places the player.
    pub(super) fn toggle_follow(&mut self, cx: &mut Context<Self>) {
        let board = self.board.read(cx);
        if board.player().is_some() && matches!(&board.map, Load::Ready(map) if map.frame.is_some()) {
            self.follow ^= true;
            self.center_on_player();
            cx.notify();
        }
    }

    /// One menu at a time, the right click one too.
    pub(super) fn set_menu(&mut self, menu: Menu, cx: &mut Context<Self>) {
        if menu != Menu::Closed {
            self.shown.target = None;
        }
        self.menu = menu;
        cx.notify();
    }

    /// The pin the cursor rests on, beside it: its picture across the top, then what it is.
    pub(super) fn chip(&mut self, map: &Map, board: &Board, window: &Window, cx: &App) -> Option<AnyElement> {
        let ((index, about), camera) = (self.shown.chip.clone().filter(|(pin, _)| board.selected() != Some(*pin))?, self.camera?);
        let tk = tokens(cx);
        let pin = &map.pins[index];
        let ((x, y), (width, height)) = (camera.to_view(pin.at, self.size()), self.size());
        let (wide, tall) = (f64::from(CHIP_WIDTH), f64::from(CHIP_TEXT + if pin.image.is_some() { CHIP_PICTURE } else { 0. }));
        let left = if x + 24. + wide > width { x - 24. - wide } else { x + 24. };
        let top = (y - HEAD_ABOVE - 40.).min(height - tall - f64::from(MARGIN)).max(f64::from(MARGIN));
        let info = v_flex()
            .p(tk.u(2.5))
            .gap(tk.u(0.75))
            .child(text(Text::Name, pin.name.clone(), cx).truncate().text_color(tk.color.text_1))
            .child(text(Text::Tag, kind(&board.layers, pin.group), cx).truncate().text_color(tk.color.text_3))
            .when(!about.is_empty(), |info| {
                info.child(text(Text::Hint, about, cx).pt(tk.u(0.75)).line_clamp(2).text_ellipsis().text_color(tk.color.text_2))
            })
            .when(board.saved.found(&pin.id), |info| {
                let accent = tk.color.accent.ink;
                info.child(
                    h_flex()
                        .pt(tk.u(0.75))
                        .gap(tk.u(1.25))
                        .child(icon(Icon::Check.path(), 10., accent))
                        .child(text(Text::Tag, t(cx, key::MAP_FOUND), cx).text_color(accent)),
                )
            });
        let preview = pin.image.as_ref().map(|image| {
            let under = stand_in(pin.group, map, board, &mut self.images, window, cx);
            picture(
                ("pin-pictures", index),
                under,
                [fill(img(image.preview.clone()), ("pin-media", index))],
                (CHIP_WIDTH - 2., CHIP_PICTURE),
            )
        });
        let chip = floating(cx)
            .overflow_hidden()
            .absolute()
            .left(px(left as f32))
            .top(px(top as f32))
            .w(px(CHIP_WIDTH))
            .flex()
            .flex_col()
            .children(preview)
            .child(info);
        Some(chip.into_any_element())
    }

    /// Bottom right: follow the player, zoom, layers and `⋯`, whose REFRESH stays while no map shows. None on the minimap.
    pub(super) fn corner(&self, map: Option<&Map>, board: &Board, cx: &Context<Self>) -> Option<impl IntoElement + use<>> {
        let more = self.more.as_ref()?;
        let tk = tokens(cx);
        let turned = self.turn.is_some() || self.camera.is_some_and(|camera| camera.angle() != 0.);
        let asks = self.tie.as_ref().is_some_and(|tie| tie.read(cx).asks());
        let buttons = v_flex()
            .occlude()
            .gap(tk.u(2.))
            .children(map.filter(|_| turned).map(|_| self.north_plate(cx)))
            // The marker that ties the map stands there.
            .when(asks, |buttons| buttons.child(div().h(px(BUTTON))))
            .children(map.filter(|map| board.tracks(map) && !asks).map(|_| self.follow_plate(board, cx)))
            .children(map.map(|_| zoom_plate(cx)))
            .child(self.menus_plate(map, board, more, cx));
        Some(buttons.absolute().right(px(MARGIN)).bottom(px(MARGIN)))
    }

    /// Where the trainer places the player: off, saying why, until there is a player to follow.
    fn follow_plate(&self, board: &Board, cx: &Context<Self>) -> Div {
        let name = t(cx, key::MAP_FOLLOW);
        let hint = if board.running() { with_key(&name, key::MAP_FOLLOW_KEY, cx) } else { t(cx, key::MAP_FOLLOW_OFF) };
        let follow = control("map-follow", name, Icon::Player, self.follow, Corner::All, cx)
            .aria_toggled(self.follow.into())
            // Off, it stays focusable: a focus that goes with it would leave the map's keys.
            .on_press(cx.listener(|stage, _, _, cx| stage.toggle_follow(cx)))
            .when(board.player().is_none(), |follow| follow.unavailable());
        plate(self.follow, vec![(follow, hint, None)], cx)
    }

    /// While the map is turned: north on it, and back up with a press.
    fn north_plate(&self, cx: &Context<Self>) -> Div {
        let name = t(cx, key::MAP_NORTH);
        let hint = with_key(&name, key::MAP_NORTH_KEY, cx);
        let angle = self.camera.map_or(0., |camera| camera.angle()) as f32;
        let north = turned_control("map-north", name, Icon::Compass, false, Corner::All, angle, cx)
            // The button goes once north is up: the focus stays in the map, where its keys work.
            .on_press(cx.listener(|stage, _, window, cx| {
                stage.focus.focus(window, cx);
                stage.turn_to(0., cx);
            }));
        plate(false, vec![(north, hint, None)], cx)
    }

    /// Layers, while a map shows, and `⋯`, each with its menu.
    fn menus_plate(&self, map: Option<&Map>, board: &Board, more: &Entity<More>, cx: &Context<Self>) -> Div {
        let layers = map.map(|map| {
            let shown = (self.menu == Menu::Layers).then(|| layers_menu(map, board, cx));
            let button = control("map-layers", t(cx, key::MAP_LAYERS), Icon::Layers, self.menu == Menu::Layers, Corner::Top, cx);
            let menu = self.menu(Menu::Layers, key::MAP_LAYERS, button, div().children(shown), cx);
            (menu.width(px(LAYERS_WIDTH)), t(cx, key::MAP_LAYERS), Some(anchor::MAP_LAYERS))
        });
        let corner = if map.is_some() { Corner::Bottom } else { Corner::All };
        let button = control("map-more", t(cx, key::MAP_MORE), Icon::More, self.menu == Menu::More, corner, cx);
        let more = self.menu(Menu::More, key::MAP_MORE, button, more.clone(), cx);
        let more = (more.width(px(MORE_WIDTH)), t(cx, key::MAP_MORE), Some(anchor::MAP_MORE));
        plate(matches!(self.menu, Menu::Layers | Menu::More), layers.into_iter().chain([more]).collect(), cx)
    }

    /// `menu` beside its button.
    fn menu(&self, menu: Menu, name: Key, button: Stateful<Div>, content: impl IntoElement + 'static, cx: &Context<Self>) -> Popover {
        let (open, stage) = (self.menu == menu, cx.weak_entity());
        popover(t(cx, name), button, move |_, _, _| content)
            .open(open)
            .on_open_change(move |open, window, cx| {
                _ = stage.update(cx, |stage, cx| {
                    // Not the button's: from there the map's keys do not reach it.
                    stage.take_focus(window, cx);
                    stage.set_menu(if open { menu } else { Menu::Closed }, cx);
                });
            })
            .side(Side::Left)
            .align(Align::End)
            .tight()
    }

    /// Where the player is, and what went wrong last.
    pub(super) fn readout(&self, board: &Board, cx: &App) -> impl IntoElement {
        let tk = tokens(cx);
        let chip = |role: Text, content: SharedString, ink: Hsla, edge: Hsla| {
            text(role, content, cx)
                .px(tk.u(2.))
                .py(tk.u(1.))
                .rounded(tk.radius(Radius::Base))
                .border_1()
                .border_color(edge)
                .bg(tk.color.scrim)
                .text_color(ink)
        };
        h_flex()
            .absolute()
            .left(px(MARGIN))
            .bottom(px(MARGIN))
            .gap(tk.u(2.))
            .when_some(board.player(), |strip, [x, y, z]| {
                strip.child({
                    let (ax, ay, az) = (t(cx, key::MAP_AXIS_X), t(cx, key::MAP_AXIS_Y), t(cx, key::MAP_AXIS_Z));
                    chip(Text::Code, format!("{ax} {x:.0} · {ay} {y:.0} · {az} {z:.0}").into(), tk.color.accent.ink, tk.color.accent.edge)
                })
            })
            .children(self.sign.clone())
            .when_some(board.note.as_ref(), |strip, failure| {
                strip.child(chip(Text::Meta, failed(cx, key::TELEPORT_FAILED, failure), tk.color.warning.ink, tk.color.warning.edge))
            })
            .children(self.beside.clone().filter(|_| !self.docked))
    }
}

fn zoom_plate(cx: &Context<Stage>) -> Div {
    let button = |id, label, glyph, corner, by: f64| {
        let name = t(cx, label);
        let press = cx.listener(move |stage: &mut Stage, _: &ClickEvent, _, cx| stage.key_zoom(by, cx));
        (control(id, name.clone(), glyph, false, corner, cx).on_press(press), name, None)
    };
    let zoom_in = button("map-zoom-in", key::MAP_ZOOM_IN, Icon::Plus, Corner::Top, KEY_ZOOM);
    let zoom_out = button("map-zoom-out", key::MAP_ZOOM_OUT, Icon::Minus, Corner::Bottom, 1. / KEY_ZOOM);
    plate(false, vec![zoom_in, zoom_out], cx)
}

/// A button's name with the key that does the same.
fn with_key(name: &str, key: Key, cx: &App) -> SharedString {
    tf(cx, key::MAP_WITH_KEY, &[("name", Arg::Str(name)), ("key", Arg::Str(&t(cx, key)))])
}

/// MAP STYLE, the map's tile sets when it has more than one, then SHOW ON MAP: its layers, grouping on the minimap for a
/// map it shows, the rises while the player's height is told.
fn layers_menu(map: &Map, board: &Board, cx: &Context<Stage>) -> Div {
    let (tk, view, tracks) = (tokens(cx), board.saved.view(), board.tracks(map));
    let title = |label: Key| menu_title(label, cx);
    let look = view.look;
    let layer = |slot: usize, label: Key, field: fn(&mut Look) -> &mut bool| {
        let (label, on) = (t(cx, label), *field(&mut look.clone()));
        let switch = switch(("map-layer", slot), label.clone(), on, cx)
            .size(Size::Sm)
            .on_press(cx.listener(move |stage, _, _, cx| stage.board.update(cx, |board, cx| board.set_layer(field, !on, cx))));
        menu_control(("map-layer-name", slot), label, switch, cx)
    };
    let style = (map.tile_sets.len() > 1).then(|| {
        let ids: Vec<String> = map.tile_sets.iter().map(|set| set.id.clone()).collect();
        let names = map.tile_sets.iter().map(|set| source_text(cx, &set.name));
        let stage = cx.weak_entity();
        let pick = move |at: usize, _: &mut Window, cx: &mut App| {
            let id = ids[at].clone();
            stage.update(cx, |stage, cx| stage.board.update(cx, |board, cx| board.filter(|view| view.tile_set = Some(id), cx))).ok();
        };
        let sets = radio_group("map-style", t(cx, key::MAP_STYLE), names, view.tile_set_of(map).0, pick).px(tk.u(2.5)).pb(tk.u(1.5));
        v_flex().child(title(key::MAP_STYLE)).child(sets).child(rule(cx))
    });
    v_flex()
        .children(style)
        .child(title(key::MAP_SHOW_ON_MAP))
        .when(!map.labels.is_empty(), |menu| menu.child(layer(0, key::MAP_LAYER_LABELS, |look| &mut look.labels)))
        .when(!map.regions.is_empty(), |menu| menu.child(layer(1, key::MAP_LAYER_REGIONS, |look| &mut look.regions)))
        .child(layer(2, key::MAP_LAYER_CLUSTERS, |look| &mut look.clusters))
        .when(look.clusters && map.frame.is_some(), |menu| {
            menu.child(layer(3, key::MAP_LAYER_MINI_CLUSTERS, |look| &mut look.mini_clusters))
        })
        .when(board.standing().is_some(), |menu| menu.child(layer(4, key::MAP_LAYER_RISES, |look| &mut look.rises)))
        .when(tracks, |menu| menu.child(player_menu(cx)))
        // As far from the end as from the sides: a switch's row has less room under it than the player's choices.
        .pb(tk.u(if tracks { 1. } else { 2. }))
}

#[derive(Clone, Copy)]
enum Corner {
    All,
    Top,
    Bottom,
}

/// A map button without a panel, for a `plate`; `on` lights it in the accent, `corner` rounds its wash to the plate's.
fn control(id: &'static str, name: SharedString, glyph: Icon, on: bool, corner: Corner, cx: &App) -> Stateful<Div> {
    turned_control(id, name, glyph, on, corner, 0., cx)
}

/// A control whose glyph is turned clockwise by `turn` radians.
fn turned_control(id: &'static str, name: SharedString, glyph: Icon, on: bool, corner: Corner, turn: f32, cx: &App) -> Stateful<Div> {
    let tk = tokens(cx);
    let hover = tk.color.hover;
    let inner = (tk.radius(Radius::Base) - px(1.)).max(px(0.));
    let shape = |el: Stateful<Div>| match corner {
        Corner::All => el.rounded(inner),
        Corner::Top => el.rounded_t(inner),
        Corner::Bottom => el.rounded_b(inner),
    };
    let face = shape(div().id(id))
        .flex()
        .items_center()
        .justify_center()
        .cursor_pointer()
        .when(on, |el| el.bg(tk.color.accent.soft))
        .hover(move |style| style.bg(hover))
        .child(
            icon(glyph.path(), 15., if on { tk.color.accent.ink } else { tk.color.text_2 })
                .with_transformation(Transformation::rotate(radians(turn))),
        );
    kit_control(face, Aria::Button, name, cx)
}

/// One panel for its buttons, a hairline between them: a panel each would be a glass each, seamed where they meet. Each
/// button's tip opens toward the map; a tour finds one by its anchor.
fn plate<E>(on: bool, buttons: Vec<(E, SharedString, Option<Anchor>)>, cx: &App) -> Div
where
    E: StatefulInteractiveElement + Styled + IntoElement,
{
    let tk = tokens(cx);
    let hairline = tk.material.pop.stroke;
    floating(cx)
        .rounded(tk.radius(Radius::Base))
        .when(on, |el| el.border_color(tk.color.accent.edge))
        .w(px(BUTTON))
        .h(px(BUTTON * buttons.len() as f32))
        .flex()
        .flex_col()
        .children(buttons.into_iter().enumerate().map(|(at, (button, hint, target))| {
            let button = button.flex_1().w_full().when(at > 0, |button| button.border_t_1().border_color(hairline));
            anchor_if(target, button.tip(tip(hint).side(Side::Left)))
        }))
}
