//! The map's toolbar: the sidebar's switch, a tab per map of the game; in the modal also the link to another title's maps
//! and the close.

use gpui_kit::{Context, IntoElement, component::h_flex, prelude::*, px};
use model::MapOffer;
use tweak_ui::{
    Role, Text, tokens,
    widgets::{Edge, Press, Size, Variant, bar, button, icon, icon_button, text, toggle},
};

use super::{
    MapEvent, MapView,
    keys::ToggleSidebar,
    panel::{linkable, linked, unlink},
};
use crate::ui::{assets::Icon, key, text::t};

impl MapView {
    pub(super) fn toolbar(&self, cx: &Context<Self>) -> impl IntoElement {
        let tk = tokens(cx);
        let maps = self.maps.read(cx);
        let chosen = maps.chosen();
        let tab = |(index, offer): (usize, &MapOffer)| {
            toggle(("map-tab", index), offer.name.clone(), index == chosen, Size::Sm, cx)
                .on_press(cx.listener(move |view, _, _, cx| view.maps.update(cx, |maps, cx| maps.pick(index, cx))))
        };
        let tabs = h_flex()
            .id("map-tabs")
            .flex_1()
            .min_w_0()
            .gap(tk.u(1.5))
            .overflow_x_scroll()
            .children(maps.offers().iter().enumerate().map(tab));
        let sidebar = icon_button("map-sidebar", t(cx, key::MAP_SIDEBAR), icon(Icon::Sidebar.path(), 14., tk.color.text_3), 32., cx)
            .on_press(cx.listener(|view, _, window, cx| view.toggle_sidebar(&ToggleSidebar, window, cx)));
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
            return bar;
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
        bar.children(link).children(unlink).child(close)
    }
}
