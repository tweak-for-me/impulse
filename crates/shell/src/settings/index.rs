//! A setting as Settings' search knows it; `setting` draws its row from the same value, so what is drawn is what is found.

use gpui_kit::{AnyView, App, Div, SharedString, div, prelude::*};
use i18n::Key;
use tweak_ui::{
    tokens,
    widgets::{Anchor, Anchored, anchor, eyebrow},
};

use super::row;
use crate::ui::text::t;

/// A fold of Appearance: one a setting sits in is opened before the setting is shown.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Fold {
    Color,
    Advanced,
    /// A surface's details: none of its rows is listed, a flat surface has none.
    Details,
}

#[derive(Clone, Copy, Debug)]
pub struct Setting {
    pub title: Key,
    /// `None`: what it says changes (a path, a size).
    pub hint: Option<Key>,
    /// The section it is drawn under, found by that name too.
    pub section: Option<Key>,
    pub fold: Option<Fold>,
}

impl Setting {
    pub const fn new(title: Key, hint: Key) -> Self {
        Self { title, hint: Some(hint), section: None, fold: None }
    }

    pub const fn bare(title: Key) -> Self {
        Self { title, hint: None, section: None, fold: None }
    }

    pub const fn under(self, section: Key) -> Self {
        Self { section: Some(section), ..self }
    }

    pub(super) const fn folded(self, fold: Fold) -> Self {
        Self { fold: Some(fold), ..self }
    }

    /// Its title and hint as drawn: a row drawn by hand takes them here, so it says what the search finds.
    pub fn texts(&self, cx: &App) -> (SharedString, SharedString) {
        (t(cx, self.title), self.hint.map(|hint| t(cx, hint)).unwrap_or_default())
    }

    /// Its row's anchor: its caption's id, which no other row of its page has.
    pub const fn anchor(&self) -> Anchor {
        Anchor::new(self.title.0)
    }
}

/// A page's settings in the order drawn; a row the page draws only in some states is left out.
pub type Listed = fn() -> Vec<Setting>;

/// A page another slice draws, and its settings.
pub struct TabView {
    pub view: AnyView,
    pub listed: Listed,
}

impl TabView {
    pub fn new(view: impl Into<AnyView>, listed: Listed) -> Self {
        Self { view: view.into(), listed }
    }
}

/// A group of settings under its name, a line below it.
pub(super) fn section(name: Key, cx: &App) -> Div {
    let tk = tokens(cx);
    div().flex().flex_col().pt(tk.u(4.5)).pb(tk.u(2.)).border_b_1().border_color(tk.color.stroke_1).child(eyebrow(t(cx, name), cx))
}

/// `setting`'s row (`row`), anchored for the search; the caller adds the control.
pub fn setting(setting: &Setting, cx: &App) -> Anchored<Div> {
    let (title, about) = setting.texts(cx);
    anchor(setting.anchor(), row(title, about, cx))
}

/// `setting` with the caller's hint, one that changes.
pub fn setting_about(setting: &Setting, about: impl Into<SharedString>, cx: &App) -> Anchored<Div> {
    anchor(setting.anchor(), row(t(cx, setting.title), about, cx))
}
