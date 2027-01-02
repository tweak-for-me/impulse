//! Our dialogs over the kit's `Dialogs` host: it owns the scrim, the focus, Escape and the press beside the box.

use std::rc::Rc;

use gpui_kit::{
    AnyElement, App, Axis, Context, Div, ElementId, Entity, IntoElement, Render, ScrollHandle, SharedString, Stateful, StyleRefinement,
    Window,
    component::{h_flex, input::InputState, scroll::ScrollableElement, v_flex},
    div,
    prelude::*,
    px,
};
use i18n::{Arg, Key};
use tweak_ui::{
    Role, Text, tokens,
    widgets::{
        Dialog, DialogCard, DialogHandle, Dialogs, Press, Size, Variant, button, dialog, dialog_card, eyebrow, pages, pop_inner_radius,
        styled, text,
    },
};

use super::{
    key, open_web,
    text::{t, tf},
};

/// What a dialog's owner keeps of it: `None` until it opened.
pub trait Kept {
    fn close(&self, window: &mut Window, cx: &mut App);
    fn is_open(&self, cx: &App) -> bool;
}

impl Kept for Option<DialogHandle> {
    fn close(&self, window: &mut Window, cx: &mut App) {
        if let Some(handle) = self {
            handle.close(window, cx);
        }
    }

    fn is_open(&self, cx: &App) -> bool {
        self.as_ref().is_some_and(|handle| handle.is_open(cx))
    }
}

/// A form dialog's body, its parts spaced.
pub fn form(cx: &App) -> Div {
    v_flex().gap(tokens(cx).u(4.))
}

/// A form's part: `caption` over what the caller adds.
pub fn captioned(caption: Key, cx: &App) -> Div {
    v_flex().gap(tokens(cx).u(2.)).child(eyebrow(t(cx, caption), cx))
}

/// A form's foot: `cancel`, which closes `dialog`, then `yes`, which runs `on_yes` only while `ready`.
pub fn form_buttons<V: 'static>(
    dialog: &Option<DialogHandle>,
    cancel: Key,
    yes: Key,
    on_yes: fn(&mut V, &mut Window, &mut Context<V>),
    ready: bool,
    cx: &Context<V>,
) -> Div {
    let dialog = dialog.clone();
    h_flex()
        .justify_end()
        .gap(tokens(cx).u(2.))
        .child(
            button(cancel.0, t(cx, cancel), Variant::Outline, Role::Neutral, Size::Md, cx)
                .on_press(move |_, window, cx| dialog.close(window, cx)),
        )
        .child(
            button(yes.0, t(cx, yes), Variant::Solid, Role::Accent, Size::Md, cx)
                .on_press_unless(!ready, cx.listener(move |view, _, window, cx| on_yes(view, window, cx))),
        )
}

/// Opens `dialog` over the window's others. None without a host (a window made without `Root`).
pub fn open(dialog: Dialog, window: &mut Window, cx: &mut App) -> Option<DialogHandle> {
    Dialogs::of(window, cx).map(|dialogs| dialogs.open(dialog, window, cx))
}

/// [`open`], hung from the top: Settings' tabs and the lists differ in height, and a centered card would jump.
pub fn show(dialog: Dialog, window: &mut Window, cx: &mut App) -> Option<DialogHandle> {
    open(dialog.at_top(), window, cx)
}

/// [`show`], with the focus in `field`: asked for once the dialog took it for its card.
pub fn show_at(field: &Entity<InputState>, dialog: Dialog, window: &mut Window, cx: &mut App) -> Option<DialogHandle> {
    let shown = show(dialog, window, cx);
    field.update(cx, |field, cx| field.focus(window, cx));
    shown
}

/// A message's or a form's box around `body`, padded, under its title. With a `close` it has a ×; without, only the body's
/// buttons end it.
pub fn card(title: impl Into<SharedString>, close: Option<&DialogHandle>, body: impl IntoElement, cx: &App) -> DialogCard {
    closable(dialog_card().title(title).child(body), close, cx)
}

/// A list's or tabs' box `width` wide: the title in a bar over a rule, the body flush under it, padding itself.
pub fn headed(title: impl Into<SharedString>, width: f32, close: Option<&DialogHandle>, body: impl IntoElement, cx: &App) -> DialogCard {
    closable(dialog_card().headed().title(title).w(px(width)).child(body), close, cx)
}

fn closable(card: DialogCard, close: Option<&DialogHandle>, cx: &App) -> DialogCard {
    match close {
        Some(handle) => card.close_label(t(cx, key::CLOSE)).closable(handle),
        None => card,
    }
}

/// A dialog of `view`'s body (a message or a form) under the fixed `title`, which is its name for assistive tech in the
/// language it opens in; `width` for a narrow form, else the kit's.
pub fn titled<V: Render>(title: Key, width: Option<f32>, view: Entity<V>, cx: &App) -> Dialog {
    dialog(t(cx, title), move |handle, _, cx| card(t(cx, title), Some(handle), view.clone(), cx).when_some(width, |card, w| card.w(px(w))))
}

/// `titled`, for a body of lists or tabs: a `headed` box `width` wide.
pub fn listed<V: Render>(title: Key, width: f32, view: Entity<V>, cx: &App) -> Dialog {
    dialog(t(cx, title), move |handle, _, cx| headed(t(cx, title), width, Some(handle), view.clone(), cx))
}

/// `listed`, for a [`rail`] beside a page: as large as a dialog gets, a smaller window shrinks it.
pub fn paged<V: Render>(title: Key, view: Entity<V>, cx: &App) -> Dialog {
    dialog(t(cx, title), move |handle, _, cx| {
        // Cached: the host builds the card anew in every frame.
        let body = view.clone().cached(StyleRefinement::default().flex_1().min_h_0());
        headed(t(cx, title), 1032., Some(handle), body, cx).h(px(718.)).max_h_full()
    })
}

/// A `paged` dialog's list of pages, `width` wide.
pub fn rail(width: f32, cx: &App) -> Div {
    let tk = tokens(cx);
    v_flex()
        .flex_none()
        .w(px(width))
        .gap(tk.u(3.))
        .px(tk.u(3.))
        .py(tk.u(4.))
        .rounded_bl(pop_inner_radius(cx))
        .bg(tk.color.sunken)
        .border_r_1()
        .border_color(tk.color.stroke_1)
}

/// A `paged` dialog's body: its `rail`, and the page shown, the `at`th, scrolled by `scroll`.
pub fn beside(rail: Div, id: &'static str, at: usize, page: impl IntoElement, scroll: &ScrollHandle) -> Div {
    let page = div().relative().flex_1().min_w_0().child(pages(id, at, Axis::Vertical, page)).vertical_scrollbar(scroll);
    div().flex().size_full().child(rail).child(page)
}

/// Asks before something that cannot be undone to `name`: `words` over CANCEL and `yes`, which closes it and runs `on_yes`.
pub fn ask(
    (title, words, yes): (Key, Key, Key),
    name: &str,
    on_yes: impl Fn(&mut Window, &mut App) + 'static,
    window: &mut Window,
    cx: &mut App,
) -> Option<DialogHandle> {
    let (words, yes) = (tf(cx, words, &[("name", Arg::Str(name))]), t(cx, yes));
    let (title, cancel, close) = (t(cx, title), t(cx, key::CANCEL), t(cx, key::CLOSE));
    let on_yes = Rc::new(on_yes);
    let asked = dialog(title.clone(), move |handle, _, cx| {
        let (no, sure, on_yes) = (handle.clone(), handle.clone(), on_yes.clone());
        let buttons = [
            button("ask-no", cancel.clone(), Variant::Outline, Role::Neutral, Size::Md, cx)
                .on_press(move |_, window, cx| no.close(window, cx)),
            button("ask-yes", yes.clone(), Variant::Solid, Role::Danger, Size::Md, cx).on_press(move |_, window, cx| {
                sure.close(window, cx);
                on_yes(window, cx);
            }),
        ];
        card(title.clone(), None, message(words.clone(), buttons, cx), cx).close_label(close.clone()).closable(handle)
    });
    show(asked, window, cx)
}

/// A dialog's body: `words` at reading size over `buttons` pressed to the right.
pub fn message(words: impl IntoElement, buttons: impl IntoIterator<Item = Stateful<Div>>, cx: &App) -> Div {
    let t = tokens(cx);
    v_flex()
        .gap(t.u(4.))
        .child(styled(div(), Text::Body, t).text_color(t.color.text_2).child(words))
        .child(h_flex().justify_end().gap(t.u(2.)).pt(t.u(1.)).children(buttons))
}

/// Rows under a caption over a rule.
pub fn group(head: SharedString, rows: impl IntoIterator<Item = Div>, cx: &App) -> Div {
    let tk = tokens(cx);
    let head = eyebrow(head, cx).pb(tk.u(1.5)).border_b_1().border_color(tk.color.stroke_1);
    v_flex().child(head).children(rows)
}

/// A line of a dialog's lists: what leads it, its name, a line under, and what goes under that.
pub fn row(lead: AnyElement, name: SharedString, meta: Option<SharedString>, below: Option<AnyElement>, cx: &App) -> Div {
    let tk = tokens(cx);
    let words = v_flex()
        .flex_1()
        .min_w_0()
        .gap(px(2.))
        .child(text(Text::Name, name, cx))
        .children(meta.map(|meta| text(Text::Hint, meta, cx).text_color(tk.color.text_3)))
        .children(below.map(|below| div().pt(tk.u(1.5)).child(below)));
    h_flex().items_center().gap(tk.u(3.)).min_h(px(48.)).py(tk.u(2.)).border_b_1().border_color(tk.color.stroke_1).child(lead).child(words)
}

/// A source's page: only a web address opens.
pub fn link(id: impl Into<ElementId>, label: SharedString, role: Role, size: Size, url: &str, cx: &App) -> Stateful<Div> {
    let url = url.to_owned();
    button(id, label, Variant::Link, role, size, cx).on_press(move |_, _, cx| open_web(&url, cx))
}
