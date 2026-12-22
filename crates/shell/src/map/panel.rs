//! The open game's map panel on the page: its first map's preview, a click opens the map; without a map, LINK A MAP
//! while a source has titles.

use std::sync::Arc;

use client::library::Game;
use gpui_kit::{
    App, ClickEvent, Corners, Div, Entity, IntoElement, ObjectFit, Role as Aria, SharedString, Window, component::h_flex, div, image_cache,
    img, prelude::*, px, retain_all,
};
use tweak_ui::{
    Role, Text, tokens,
    widgets::{Press, Size, Variant, brackets, button, control, icon, icon_button, panel, panel_inner_radius, rounded_grid, text},
};

use super::{MapView, Maps};
use crate::{
    library::Library,
    ui::{assets::Icon, key, text::t},
};

const HEIGHT: f32 = 204.;

/// Whether the page shows the panel: a map, or a title to link.
pub fn paneled(maps: &Entity<Maps>, cx: &App) -> bool {
    let maps = maps.read(cx);
    maps.mapped() || linkable(maps, cx)
}

/// A source has titles to link the game to, or one has not been fetched yet (the picker asks it).
pub(super) fn linkable(maps: &Maps, cx: &App) -> bool {
    let titles = maps.titles().read(cx);
    !titles.all().is_empty() || titles.pending()
}

/// The caller gives it a width. `view` is read on a press only: read here, all that moves on the open map would redraw
/// the page under it.
pub fn map_panel(view: &Entity<MapView>, maps: &Entity<Maps>, library: &Entity<Library>, game: &Arc<Game>, cx: &App) -> Div {
    let tk = tokens(cx);
    let maps = maps.read(cx);
    let offer = maps.offers().first();
    panel(cx)
        .relative()
        .flex()
        .flex_col()
        .child(
            h_flex()
                .h(px(34.))
                .pl(tk.u(3.))
                .pr(tk.u(1.5))
                .justify_between()
                .border_b_1()
                .border_color(tk.color.stroke_1)
                .child(
                    h_flex()
                        .gap(tk.u(1.5))
                        .text_color(tk.color.text_3)
                        .child(text(Text::Meta, t(cx, key::MAP_TITLE), cx))
                        .child(text(Text::Meta, "/", cx).text_color(tk.color.text_4))
                        .child(text(
                            Text::Meta,
                            offer.map_or_else(|| SharedString::new_static("-"), |offer| offer.name.clone().into()),
                            cx,
                        )),
                )
                .when(offer.is_some(), |header| {
                    header.child(
                        icon_button("map", t(cx, key::MAP_OPEN), icon(Icon::Expand.path(), 13., tk.color.text_3), 26., cx)
                            .on_press(opens(view)),
                    )
                }),
        )
        .child(match offer {
            Some(offer) => {
                let inside = panel_inner_radius(cx);
                let corners = Corners { bottom_left: inside, bottom_right: inside, ..Corners::default() };
                let preview = div()
                    .id("map-preview")
                    .relative()
                    .h(px(HEIGHT))
                    .rounded_b(inside)
                    .overflow_hidden()
                    .bg(tk.color.sunken)
                    .cursor_pointer()
                    .child(rounded_grid(20., tk.color.stroke_1, corners))
                    // Out of the flow: an image in it takes its own height at the box's width. Its own cache, freed
                    // with the panel: `img`'s global one keeps every preview until quit.
                    .when_some(offer.thumbnail.clone(), |preview, url| {
                        let cache = image_cache(retain_all(SharedString::from(url.clone()))).absolute().top_0().left_0().size_full();
                        preview.child(cache.child(img(url).size_full().rounded_b(inside).object_fit(ObjectFit::Cover)))
                    });
                control(preview, Aria::Button, t(cx, key::MAP_OPEN), cx).on_press(opens(view)).into_any_element()
            }
            None => div()
                .h(px(HEIGHT))
                .p(tk.u(4.))
                .flex()
                .flex_col()
                .gap(tk.u(3.5))
                .items_center()
                .justify_center()
                .text_center()
                .child(text(Text::Label, t(cx, key::MAP_NONE), cx).text_color(tk.color.text_4))
                .when(linkable(maps, cx), |empty| {
                    empty.child(
                        button("map-link", t(cx, key::MAP_LINK), Variant::Outline, Role::Neutral, Size::Sm, cx).on_press(links(view, game)),
                    )
                })
                // A link whose title has no maps (or whose source left) would otherwise stay for good.
                .when(linked(library, cx), |empty| {
                    let library = library.clone();
                    empty.child(
                        button("map-unlink", t(cx, key::MAP_UNLINK), Variant::Outline, Role::Neutral, Size::Sm, cx)
                            .on_press(move |_, _, cx| unlink(&library, cx)),
                    )
                })
                .into_any_element(),
        })
        .children(brackets(cx))
}

fn opens(view: &Entity<MapView>) -> impl Fn(&ClickEvent, &mut Window, &mut App) + 'static {
    let view = view.clone();
    move |_, window, cx| view.update(cx, |map, cx| map.show(window, cx))
}

/// The open game has a map linked by hand.
pub(super) fn linked(library: &Entity<Library>, cx: &App) -> bool {
    let library = library.read(cx);
    library.open_id().is_some_and(|id| library.link(id).is_some())
}

pub(super) fn unlink(library: &Entity<Library>, cx: &mut App) {
    let Some(id) = library.read(cx).open_id().cloned() else { return };
    library.update(cx, |library, cx| library.unlink(&id, cx));
}

fn links(view: &Entity<MapView>, game: &Arc<Game>) -> impl Fn(&ClickEvent, &mut Window, &mut App) + 'static {
    let (view, game) = (view.clone(), game.clone());
    move |_, window, cx| {
        let linker = view.read(cx).linker().clone();
        linker.update(cx, |linker, cx| linker.open(&game, window, cx))
    }
}
