//! What every slice draws with: the texts, the inputs, the dialog, the icons and the art cache. Colors, type and the
//! widgets are the kit's.

pub mod anchor;
pub mod art;
pub mod assets;
pub mod choices;
pub mod dialog;
pub mod flash;
pub mod fonts;
pub mod input;
pub mod key;
pub mod menu;
pub mod select;
pub mod text;

use std::rc::Rc;

use gpui_kit::{App, Context, Div, ElementId, Entity, Global, ParentElement, Pixels, SharedString, Stateful, Styled, Window, px};
use model::Failure;
use tweak_ui::{
    Role, Text, tokens,
    widgets::{Size, Toast, Toasts, Variant, badge, eyebrow, note, panel, pop, pressable, text, toast},
};

/// Set by `Settings` on each change of the look or the language: what a cache of drawn text observes.
pub struct Look;

impl Global for Look {}

/// What a menu's or a search's row does when chosen.
pub type Run = Rc<dyn Fn(&mut Window, &mut App)>;

/// Whether a press on `what` is its second in a row: the first only arms it.
pub fn pressed_again<T: PartialEq>(armed: &mut Option<T>, what: T) -> bool {
    let again = armed.as_ref() == Some(&what);
    *armed = (!again).then_some(what);
    again
}

/// A link from a source, a feed or a note: only a web address opens, never another app.
pub fn open_web(url: &str, cx: &mut App) {
    if url.starts_with("https://") || url.starts_with("http://") {
        cx.open_url(url);
    }
}

/// An entity of any type, for `redraw_on`.
pub trait Redraws<V> {
    fn redraw(&self, cx: &mut Context<V>);
}

impl<V: 'static, T: 'static> Redraws<V> for Entity<T> {
    fn redraw(&self, cx: &mut Context<V>) {
        cx.observe(self, |_, _, cx| cx.notify()).detach();
    }
}

/// Draws the view again whenever one of `entities` changes.
pub fn redraw_on<V>(entities: &[&dyn Redraws<V>], cx: &mut Context<V>) {
    entities.iter().for_each(|entity| entity.redraw(cx));
}

/// Shows `note` in the window's toasts, if it has any.
pub fn say(note: Toast, window: &mut Window, cx: &mut App) {
    if let Some(toasts) = Toasts::of(window, cx) {
        toasts.push(note, cx);
    }
}

pub fn say_undo(title: SharedString, icon: assets::Icon, window: &mut Window, cx: &mut App, undo: impl Fn(&mut App) + 'static) {
    let toast =
        toast(title).icon(icon.path()).action_with_icon(text::t(cx, key::PAGE_UNDO), assets::Icon::Undo.path(), move |_, cx| undo(cx));
    say(toast, window, cx);
}

/// Waits for `done`; a failure shows as a toast, `key` saying why.
pub fn say_failure(done: impl Future<Output = Result<(), Failure>> + 'static, key: i18n::Key, window: &mut Window, cx: &mut App) {
    window
        .spawn(cx, async move |cx| {
            let Err(failure) = done.await else { return };
            cx.update(|window, cx| say(note(text::failed(cx, key, &failure)).role(Role::Danger), window, cx)).ok();
        })
        .detach();
}

/// How tall a line of `role` is.
pub fn line_height(role: Text, cx: &App) -> Pixels {
    let tk = tokens(cx);
    let face = tk.character.of_text(role);
    (tk.text(face.size) * face.leading).round()
}

/// A status bar button: a ghost one, as low as the bar's text.
pub fn status_button(id: impl Into<ElementId>, name: impl Into<SharedString>, cx: &App) -> Stateful<Div> {
    pressable(id, name, Variant::Ghost, Role::Neutral, Size::Sm, cx).h(px(22.)).px(tokens(cx).u(1.5))
}

/// A collection's title and count, with its action at the far end.
pub fn section_head(name: i18n::Key, count: usize, cx: &App) -> Div {
    let tk = tokens(cx);
    gpui_kit::component::h_flex()
        .pt(tk.u(4.5))
        .pb(tk.u(1.))
        .gap(tk.u(2.))
        .child(eyebrow(text::t(cx, name), cx))
        .child(badge(count.to_string(), Role::Neutral).small())
        .child(gpui_kit::div().flex_1())
}

/// A card that stays over the map or the game. What opens and closes is the kit's `popover`: `pop` is only its look.
#[expect(clippy::disallowed_methods, reason = "the one card that takes the look alone")]
pub fn floating(cx: &App) -> Div {
    pop(cx)
}

/// A pane's centred notice: a tag, a title and a line under it.
pub fn notice_card(tag: SharedString, title: SharedString, body: SharedString, cx: &App) -> Div {
    let tk = tokens(cx);
    panel(cx)
        .flex()
        .flex_col()
        .items_center()
        .gap(tk.u(3.5))
        .px(tk.u(6.))
        .py(tk.u(14.))
        .child(text(Text::Eyebrow, tag, cx).text_color(tk.color.text_3))
        .child(text(Text::Title, title, cx).text_center().text_color(tk.color.text_1))
        .child(text(Text::Body, body, cx).max_w(px(420.)).text_center().text_color(tk.color.text_3))
}
