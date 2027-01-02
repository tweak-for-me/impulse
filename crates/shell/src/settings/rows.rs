//! The rows Settings' pages are made of, its own and the other slices'.

use gpui_kit::{AnyElement, App, Div, SharedString, component::h_flex, div, prelude::*, px};
use tweak_ui::{
    Text, tokens,
    widgets::{Shade, clipped, hint, text},
};

/// A setting's name over what it does (none: no line).
pub fn label(title: impl Into<SharedString>, about: impl Into<SharedString>, cx: &App) -> Div {
    described(title, about.into(), false, None, cx)
}

/// `cut`: the hint stays on one line, cut where the box ends, its whole in a tip.
/// `after`: a mark of the caller's after the name.
fn described(title: impl Into<SharedString>, about: SharedString, cut: bool, after: Option<AnyElement>, cx: &App) -> Div {
    let tk = tokens(cx);
    let title = text(Text::Name, title, cx).text_color(tk.color.text_1);
    let label = div().flex().flex_col().gap(px(3.)).child(h_flex().gap(tk.u(1.5)).child(title).children(after));
    if about.is_empty() {
        return label;
    }
    let about = match cut {
        true => clipped(about.clone(), Text::Hint, about).text_color(tk.color.text_3).into_any_element(),
        false => hint(about, cx).into_any_element(),
    };
    label.child(about)
}

/// A setting's row: the control the caller adds keeps its width; the hint takes one line. Without one the row is tighter.
pub fn row(title: impl Into<SharedString>, about: impl Into<SharedString>, cx: &App) -> Div {
    row_of(None, title.into(), about.into(), true, cx)
}

/// `row` after a mark of what it is about.
pub fn row_with(lead: impl IntoElement, title: impl Into<SharedString>, about: impl Into<SharedString>, cx: &App) -> Div {
    row_of(Some(lead.into_any_element()), title.into(), about.into(), true, cx)
}

/// `row` whose hint takes the lines it needs.
pub fn row_in_full(title: impl Into<SharedString>, about: impl Into<SharedString>, cx: &App) -> Div {
    row_of(None, title.into(), about.into(), false, cx)
}

fn row_of(lead: Option<AnyElement>, title: SharedString, about: SharedString, cut: bool, cx: &App) -> Div {
    let tk = tokens(cx);
    let (least, pad) = if about.is_empty() { (0., 1.) } else { (56., 2.5) };
    div()
        .flex()
        .items_center()
        .min_h(px(least))
        .py(tk.u(pad))
        .gap(tk.u(4.))
        .border_b_1()
        .border_color(tk.color.stroke_1)
        .children(lead)
        .child(described(title, about, cut, None, cx).flex_1().min_w_0())
}

/// A store's row: its mark, name, what it holds and its size; the caller adds the action.
pub fn entry(mark: Option<Shade>, title: SharedString, about: SharedString, size: SharedString, cx: &App) -> Div {
    entry_with(mark, title, about, size, None, cx)
}

/// `entry` with a tag after the name: what the store's content is in.
pub fn entry_with(
    mark: Option<Shade>,
    title: SharedString,
    about: SharedString,
    size: SharedString,
    tag: Option<AnyElement>,
    cx: &App,
) -> Div {
    let tk = tokens(cx);
    h_flex()
        .min_h(px(52.))
        .gap(tk.u(3.))
        .border_b_1()
        .border_color(tk.color.stroke_1)
        .children(mark.map(|mark| mark.square(10.)))
        .child(described(title, about, false, tag, cx).flex_1().min_w_0())
        .child(text(Text::Code, size, cx).text_color(tk.color.text_1))
}
