use std::cell::RefCell;

use gpui_kit::{
    App, Div, Entity, Window,
    component::{h_flex, v_flex},
    img,
    prelude::*,
};
use model::SourceId;
use tweak_ui::{
    tokens,
    widgets::{frame, pager},
};

use super::Plugins;
use crate::{
    map::markers::{Detail, GroupIcon, Images, Look, Marker, Pose, WorldMarker},
    ui::art::drop_images,
};

pub(super) fn samples(plugins: &Entity<Plugins>, id: &SourceId, window: &mut Window, cx: &mut App) -> Option<Div> {
    let owner = plugins.read(cx).settings.clone();
    let (_, count) = owner.read(cx).pin_page(id, 0)?;
    let page = window.use_keyed_state("plugin-pin-page", cx, |_, _| (id.clone(), 0usize));
    let (last, at) = page.read(cx);
    let at = if id == last { (*at).min(count - 1) } else { 0 };
    let images = window.use_keyed_state("plugin-pin-art", cx, |window, cx| {
        cx.on_release_in(window, |images: &mut RefCell<Images>, window, _| drop_images(images.get_mut().clear(), window)).detach();
        RefCell::new(Images::default())
    });
    let (pack, _) = owner.read(cx).pin_page(id, at)?;
    pack.load(owner.downgrade(), cx);
    let mut images = images.read(cx).borrow_mut();
    drop_images(images.pin_art(pack.art(), true), window);
    let design = pack.style.design;
    let roles = [(design.normal, Detail::Full), (design.tracked, Detail::Tracked), (design.aimed, Detail::Aimed)];
    let stands = roles.map(|(_, detail)| {
        let pose = Pose { tracked: detail == Detail::Tracked, aimed: detail == Detail::Aimed, distance: 10., count: 1, parted: false };
        pose.body(Some(design), Marker::plain(0x7ce6ab))
    });
    images.sample_bodies(owner.read(cx), stands.into_iter(), window, cx);
    let tk = tokens(cx);
    let cells = roles.into_iter().zip(stands).map(|((shape, detail), stand)| {
        let mut marker = Marker::plain(design.tint.unwrap_or(0x7ce6ab));
        if detail == Detail::Tracked {
            marker.look = Look::Selected;
        }
        let scale = window.scale_factor();
        let mark = images.world_marker(marker, GroupIcon::Default, WorldMarker::Pin(shape, detail), scale, cx);
        let mark = mark.map(|mark| {
            let [w, h] = mark.size();
            img(mark.image).w(tk.px(w / scale)).h(tk.px(h / scale))
        });
        let body = images.sample(stand).map(|picture| img(picture).size(tk.px(76.)));
        v_flex().flex_1().items_center().justify_end().children(mark).children(body)
    });
    let strip = h_flex().items_end().w_full().children(cells);
    let frame = frame(cx).p(tk.u(3.));
    if count == 1 {
        return Some(frame.child(strip));
    }
    let id = id.clone();
    let pages = pager("pin-styles", pack.style.title.clone(), at, count)
        .label(pack.style.title.clone())
        .on_page(move |i, _, cx| {
            page.update(cx, |page, cx| {
                *page = (id.clone(), i);
                cx.notify();
            })
        })
        .child(strip);
    Some(frame.child(pages))
}
