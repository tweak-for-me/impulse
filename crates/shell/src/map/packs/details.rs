//! A pack's DETAILS…: what it changes of the map, by kind: what it adds, hides and replaces by its copies, and its files.

use std::rc::Rc;

use client::map::state::Pack;
use gpui_kit::{
    App, Div, SharedString, Stateful, Window,
    component::{h_flex, v_flex},
    prelude::*,
    px,
};
use i18n::{Arg, Key};
use model::Map;
use tweak_ui::{
    Role, Text, tokens,
    widgets::{Dialog, Press, Size, Variant, badge, button, clipped, dialog, eyebrow, text},
};

use super::pack_badge;
use crate::{
    map::group,
    ui::{
        dialog::headed,
        key,
        text::{t, tf},
    },
};

const WIDTH: f32 = 440.;

/// A line of a kind: whether it is new, its name and its count.
type Row = (bool, SharedString, SharedString);

/// What COMPARE ON MAP does.
pub type OnCompare = Rc<dyn Fn(&mut Window, &mut App)>;

/// DETAILS of `pack` over `map`, its lines made once; with `compare`, COMPARE ON MAP, which closes it first.
pub fn details(pack: Rc<Pack>, map: &Map, compare: Option<OnCompare>, cx: &App) -> Dialog {
    let kinds = changed(&pack, map, cx);
    dialog(t(cx, key::MAP_PACK_CHANGES), move |handle, _, cx| {
        let (tk, about) = (tokens(cx), &pack.about);
        let who = h_flex()
            .gap(tk.u(2.))
            .child(pack_badge(&pack))
            .child(clipped("pack-details-name", Text::Name, about.name.clone()).flex_1().min_w_0().text_color(tk.color.text_1))
            .child(text(Text::Meta, about.author.clone(), cx).text_color(tk.color.text_3));
        let words = (!about.description.is_empty()).then(|| text(Text::Body, about.description.clone(), cx).text_color(tk.color.text_2));
        let kinds = kinds.iter().enumerate().map(|(at, (title, rows))| kind(at, *title, rows, cx));
        let list = v_flex()
            .id("pack-details")
            .max_h(px(480.))
            .overflow_y_scroll()
            .p(tk.u(4.))
            .gap(tk.u(4.))
            .child(who)
            .children(words)
            .children(kinds);
        let compare = compare.clone().map(|compare| {
            let close = handle.clone();
            let press = button("pack-details-compare", t(cx, key::MAP_PACK_COMPARE), Variant::Outline, Role::Neutral, Size::Md, cx)
                .on_press(move |_, window, cx| {
                    close.close(window, cx);
                    compare(window, cx);
                });
            h_flex().justify_end().px(tk.u(4.)).pb(tk.u(4.)).child(press)
        });
        headed(t(cx, key::MAP_PACK_CHANGES), WIDTH, Some(handle), v_flex().child(list).children(compare), cx)
    })
}

/// What `pack` changes of `map`, by the kinds it has.
fn changed(pack: &Pack, map: &Map, cx: &App) -> Vec<(Key, Vec<Row>)> {
    let changes = pack.changes(map);
    let num = |count: usize| Arg::Num(count as f64);
    let categories = changes.categories.iter().map(|(name, groups, pins)| {
        let count = tf(cx, key::MAP_PACK_GROUPS_PINS, &[("groups", num(*groups)), ("pins", num(*pins))]);
        (true, name.clone().into(), count)
    });
    let added = changes.added.iter().map(|added| {
        let named = tf(cx, key::MAP_PACK_IN_GROUP, &[("category", Arg::Str(&added.category)), ("group", Arg::Str(&added.group))]);
        (added.new, named, tf(cx, key::MAP_PACK_PINS, &[("count", num(added.pins))]))
    });
    let pins = |indexes: &[usize]| -> Vec<Row> {
        let row = |&index: &usize| (false, map.pins[index].name.clone().into(), group(map, &map.pins[index]).name.clone().into());
        indexes.iter().map(row).collect()
    };
    let files = (changes.icons + changes.media > 0).then(|| {
        let counts = [("icons", num(changes.icons)), ("media", num(changes.media))];
        (false, tf(cx, key::MAP_PACK_FILES_COUNT, &counts), SharedString::default())
    });
    let mut kinds = vec![
        (key::MAP_PACK_ADDED, categories.chain(added).collect()),
        (key::MAP_PACK_HIDDEN, pins(&changes.hidden)),
        (key::MAP_PACK_REPLACED, pins(&changes.moved)),
        (key::MAP_PACK_FILES, files.into_iter().collect()),
    ];
    kinds.retain(|(_, rows)| !rows.is_empty());
    kinds
}

/// A kind's heading over its lines.
fn kind(at: usize, title: Key, rows: &[Row], cx: &App) -> Stateful<Div> {
    let tk = tokens(cx);
    let lines = rows.iter().enumerate().map(|(index, (new, name, count))| {
        h_flex()
            .gap(tk.u(2.))
            .when(*new, |line| line.child(badge(t(cx, key::MAP_NEW), Role::Accent)))
            .child(clipped(("line", index), Text::Name, name.clone()).flex_1().min_w_0().text_color(tk.color.text_2))
            .child(text(Text::Meta, count.clone(), cx).text_color(tk.color.text_3))
    });
    v_flex().id(("pack-details-kind", at)).gap(tk.u(1.5)).child(eyebrow(t(cx, title), cx)).children(lines)
}
