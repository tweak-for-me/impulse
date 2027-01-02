//! The map tabs between the two sidebar switches.

use client::map::{own::OwnMaps, screen::Side};
use gpui_kit::{App, Context, Div, IntoElement, MouseButton, Stateful, Window, component::h_flex, prelude::*, px};
use model::MapOffer;
use tweak_ui::{
    Role, Text, tokens,
    widgets::{Edge, Press, Size, Variant, WithTip, anchor, bar, button, icon, icon_button, text, tip, toggle},
};

use super::{
    MapEvent, MapView,
    own::{add_map, edit_map},
    panel::{linkable, linked, unlink},
    words::with_key,
};
use crate::ui::{anchor, assets::Icon, key, text::t};

impl MapView {
    pub(super) fn toolbar(&self, cx: &Context<Self>) -> impl IntoElement {
        let tk = tokens(cx);
        let maps = self.maps.read(cx);
        let chosen = maps.chosen();
        let tab = |(index, offer): (usize, &MapOffer)| {
            let tab = toggle(("map-tab", index), offer.name.clone(), index == chosen, Size::Sm, cx)
                .on_press(cx.listener(move |view, _, _, cx| view.maps.update(cx, |maps, cx| maps.pick(index, cx))));
            if OwnMaps::holds(&offer.id) { self.own_tab(tab, offer, cx).into_any_element() } else { tab.into_any_element() }
        };
        let add = icon_button("map-own-add", t(cx, key::MAP_OWN_ADD), icon(Icon::Plus.path(), 12., tk.color.text_3), 26., cx);
        let view = cx.weak_entity();
        // From the button the map's keys do not reach it.
        let made = move |window: &mut Window, cx: &mut App| _ = view.update(cx, |view, cx| view.take_focus(window, cx));
        let add = add_map(add, &self.maps, made, cx).tipped();
        let tabs = h_flex()
            .id("map-tabs")
            .flex_1()
            .min_w_0()
            .gap(tk.u(1.5))
            .overflow_x_scroll()
            .children(maps.offers().iter().enumerate().map(tab))
            .child(add);
        let switch = |side, id: &'static str, name, glyph: Icon, shortcut| {
            let active = self.side == side;
            let ink = if active { tk.color.accent.ink } else { tk.color.text_3 };
            let name = with_key(&t(cx, name), shortcut, cx);
            icon_button(id, name, icon(glyph.path(), 15., ink), 32., cx)
                .aria_toggled(active.into())
                .on_press(cx.listener(move |view, _, window, cx| view.toggle_side(side, window, cx)))
                .tipped()
        };
        let sidebar = switch(Side::Places, "map-sidebar", key::MAP_SIDEBAR, Icon::Sidebar, key::MAP_SIDEBAR_KEY);
        let pins = anchor(anchor::MAP_PINS, switch(Side::Pins, "map-pins", key::OVERLAY_WORLD, Icon::Standing, key::WORLD_SIDEBAR_KEY));
        let bar = bar(Edge::Bottom, cx)
            .h(px(44.))
            .flex_none()
            .flex()
            .items_center()
            .px(tk.u(1.5))
            .gap(tk.u(2.5))
            .child(sidebar)
            .child(text(Text::Meta, t(cx, key::MAP_TITLE), cx).text_color(tk.color.text_3))
            .child(tabs);
        if self.docked {
            return bar.child(pins);
        }
        // A game with maps of its own takes a plugin's by hand only.
        let link = linkable(maps, cx).then(|| {
            button("map-toolbar-link", t(cx, key::MAP_LINK), Variant::Outline, Role::Neutral, Size::Sm, cx).on_press(cx.listener(
                |view, _, window, cx| {
                    let Some(game) = view.library.read(cx).opened().cloned() else { return };
                    view.linker.update(cx, |linker, cx| linker.open(&game, window, cx));
                },
            ))
        });
        let unlink = linked(&self.library, cx).then(|| {
            button("map-toolbar-unlink", t(cx, key::MAP_UNLINK), Variant::Outline, Role::Neutral, Size::Sm, cx)
                .on_press(cx.listener(|view, _, _, cx| unlink(&view.library, cx)))
        });
        let close = icon_button("map-close", t(cx, key::CLOSE), icon(Icon::Close.path(), 12., tk.color.text_3), 32., cx)
            .on_press(cx.listener(|_, _, _, cx| cx.emit(MapEvent::Close)));
        bar.children(link).children(unlink).child(pins).child(close)
    }

    /// The tab of a map of the user's own: a right press edits it.
    fn own_tab(&self, tab: Stateful<Div>, offer: &MapOffer, cx: &Context<Self>) -> impl IntoElement + use<> {
        let (pressed, closed, view) = (offer.id.clone(), offer.id.clone(), cx.weak_entity());
        let tab = tab.on_mouse_down(
            MouseButton::Right,
            cx.listener(move |view, _, _, cx| {
                view.edited = Some(pressed.clone());
                cx.notify();
            }),
        );
        edit_map(tab, offer.clone(), &self.maps, cx)
            .open(self.edited.as_ref() == Some(&offer.id))
            // The left press asks to open it too, and is the tab's.
            .on_open_change(move |open, _, cx| {
                _ = view.update(cx, |view, cx| {
                    if !open && view.edited.as_ref() == Some(&closed) {
                        view.edited = None;
                        cx.notify();
                    }
                });
            })
            .tip(tip(t(cx, key::MAP_OWN_EDIT)))
    }
}
