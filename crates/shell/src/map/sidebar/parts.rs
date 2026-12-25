//! What the sidebar's sections and lists are made of: a foldable section's header, its counts and marks, and their words.

use client::map::state::{GroupDiff, Hide, Pack, Tally};
use gpui_kit::{
    AnyElement, App, ClickEvent, Div, ElementId, IntoElement, Role as Aria, SharedString, Stateful, Window, component::h_flex, div,
    prelude::*, px,
};
use i18n::{Arg, Key};
use model::Map;
use tweak_ui::{
    Text, tokens,
    widgets::{Check, Checkbox, Press, clipped, control, icon, list_row, text},
};

use crate::{
    map::board::Board,
    ui::{
        assets::Icon,
        key,
        text::{t, tf},
    },
};

/// Distinct features can share a source ID. The pin index belongs to the map, not the sort order.
pub(super) fn pin_key(map: &Map, index: usize) -> ElementId {
    ("pin", gpui_kit::hash(&(index, &map.pins[index].id))).into()
}

pub(super) fn bulk(tally: Tally, on: bool) -> (Key, bool) {
    if on { (key::MAP_MARK_ALL_FOUND, tally.found < tally.total) } else { (key::MAP_CLEAR_FOUND, tally.found > 0) }
}

pub(super) fn places_text(count: usize, cx: &App) -> SharedString {
    tf(cx, key::MAP_PLACES, &[("places", Arg::Num(count as f64)), ("count", Arg::Num(count as f64))])
}

pub(super) fn empty(board: &Board, cx: &App) -> AnyElement {
    let tk = tokens(cx);
    let message = if board.searching() { key::MAP_NO_MATCHES } else { key::MAP_EMPTY_VIEW };
    text(Text::Hint, t(cx, message), cx).px(tk.u(3.5)).text_color(tk.color.text_3).into_any_element()
}

pub(super) fn tally(Tally { found, total }: Tally) -> String {
    if found > 0 { format!("{found}/{total}") } else { total.to_string() }
}

/// A header's or a row's count.
pub(super) fn count_note(words: String, cx: &App) -> Div {
    text(Text::Meta, words, cx).text_color(tokens(cx).color.text_3)
}

/// What the packs on change, as chips: their pins added, the map's they hide.
pub(super) fn changed(GroupDiff { added, hidden }: GroupDiff, cx: &App) -> Div {
    let tk = tokens(cx);
    let chip = |words: String, color| text(Text::Meta, words, cx).text_color(color);
    h_flex()
        .flex_none()
        .gap(tk.u(1.))
        .when(added > 0, |chips| chips.child(chip(format!("+{added}"), tk.color.accent.ink)))
        .when(hidden > 0, |chips| chips.child(chip(format!("\u{2212}{hidden}"), tk.color.text_3)))
}

/// The pack on that hides the map's pin `index`, when one does.
pub(super) fn hiding_pack<'a>(board: &'a Board, map: &Map, index: usize) -> Option<&'a Pack> {
    (board.layers.hider(index) == Hide::Packs).then(|| board.saved.hidden_by(&map.pins[index].id).next()).flatten()
}

/// The dot of what holds or is My map's pins.
pub(super) fn mine_dot(cx: &App) -> Div {
    div().size(px(5.)).flex_none().rounded_full().bg(tokens(cx).color.accent.ink)
}

/// A box over `shown` of `all`.
pub(super) fn tri(shown: usize, all: usize) -> Check {
    match shown {
        0 => Check::Off,
        shown if shown == all => Check::On,
        _ => Check::Mixed,
    }
}

/// A foldable section's header: an optional box first, then an optional badge, the title, a note and the chevron.
#[expect(clippy::too_many_arguments, reason = "a header's parts and its press")]
pub(super) fn section(
    id: impl Into<ElementId>,
    open: bool,
    badge: Option<AnyElement>,
    title: impl Into<SharedString>,
    note: Div,
    check: Option<Checkbox>,
    on_toggle: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    cx: &App,
) -> Stateful<Div> {
    let tk = tokens(cx);
    let (id, title): (ElementId, _) = (id.into(), title.into());
    let fold = div()
        .id(id.clone())
        .flex()
        .items_center()
        .flex_1()
        .min_w_0()
        .h_full()
        .gap(tk.u(2.))
        .children(badge)
        .child(clipped((id.clone(), "title"), Text::Group, title.clone()).flex_1().min_w_0().text_color(tk.color.text_1))
        .child(note)
        .child(icon(
            if open { Icon::ChevronDown } else { Icon::ChevronRight }.path(),
            11.,
            if open { tk.color.accent.ink } else { tk.color.text_3 },
        ));
    let fold = control(fold, Aria::Button, title, cx).aria_expanded(open).on_press(on_toggle);
    // The row lights as a whole; its box and its fold stay two controls side by side.
    list_row((id, "row"), false, cx).h(px(40.)).px(tk.u(3.5)).gap(tk.u(2.5)).children(check).child(fold)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_box_over_some_of_its_items_is_mixed() {
        assert_eq!(tri(0, 3), Check::Off);
        assert_eq!(tri(2, 3), Check::Mixed);
        assert_eq!(tri(3, 3), Check::On);
    }
}
