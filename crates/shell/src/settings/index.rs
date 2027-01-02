//! A setting as Settings' search knows it; `setting` draws its row from the same value, so what is drawn is what is found.

use gpui_kit::{AnyElement, AnyView, App, Div, ScrollHandle, SharedString, div, prelude::*};
use i18n::Key;
use tweak_ui::{
    tokens,
    widgets::{Anchor, Anchored, anchor, eyebrow},
};

use super::row;
use crate::ui::{assets::Icon, key, text::t};

/// A fold of Appearance: one a setting sits in is opened before the setting is shown.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Fold {
    Color,
    Advanced,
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

// HELP needs the same links before any views exist.
macro_rules! native_tabs {
    ($($tab:ident: $name:ident, $icon:ident);+ $(;)?) => {
        #[derive(Clone, Copy, Debug, PartialEq, Eq)]
        pub enum Tab { $($tab),+ }

        impl Tab {
            pub(super) const ALL: &[(Self, Key, &'static str)] = &[$((Self::$tab, key::$name, Icon::$icon.path())),+];
        }
    };
}

native_tabs! {
    Appearance: SETTINGS_APPEARANCE, Palette;
    Sources: SETTINGS_SOURCES, Cpu;
    Overlay: SETTINGS_OVERLAY, Layers;
    Hotkeys: SETTINGS_HOTKEYS, Keyboard;
    Sounds: SETTINGS_SOUNDS, Volume;
    App: SETTINGS_APP, Settings;
    Resources: SETTINGS_RESOURCES, Drive;
    Sync: SETTINGS_SYNC, Cloud;
    Plugins: SETTINGS_PLUGINS, Code;
    About: SETTINGS_ABOUT, Info;
}

impl Tab {
    pub fn all() -> impl ExactSizeIterator<Item = (Self, Key, &'static str)> {
        Self::ALL.iter().copied()
    }

    pub fn page(self, view: impl Into<AnyView>, listed: Listed) -> TabView {
        TabView { tab: self, view: view.into(), listed, strip: None }
    }
}

pub struct TabView {
    tab: Tab,
    pub(super) view: AnyView,
    pub(super) listed: Listed,
    pub(super) strip: Option<Strip>,
}

type Strip = Box<dyn Fn(&App) -> AnyElement>;

impl TabView {
    /// What stays above the page while it scrolls.
    pub fn strip(self, strip: impl Fn(&App) -> AnyElement + 'static) -> Self {
        Self { strip: Some(Box::new(strip)), ..self }
    }
}

pub(super) enum Body {
    Appearance,
    Sources,
    App,
    Slice(TabView),
}

pub struct Tabs {
    pub(super) scroll: ScrollHandle,
    pub(super) pages: [Body; Tab::ALL.len()],
}

impl Tabs {
    /// Bind once by native id. Contributions never enter this array.
    pub fn new(scroll: ScrollHandle, views: impl IntoIterator<Item = TabView>) -> Self {
        let mut slots = [const { None }; Tab::ALL.len()];
        for view in views {
            let at = view.tab as usize;
            slots[at] = Some(view);
        }
        let pages = std::array::from_fn(|at| match Tab::ALL[at].0 {
            Tab::Appearance => Body::Appearance,
            Tab::Sources => Body::Sources,
            Tab::App => Body::App,
            _ => Body::Slice(slots[at].take().expect("missing native settings page")),
        });
        Self { scroll, pages }
    }
}

/// One resolved contribution, keyed by its qualified id, not its translated title.
pub struct ExtraTab {
    pub id: String,
    pub title: SharedString,
    pub view: AnyView,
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
