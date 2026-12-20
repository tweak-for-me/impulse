//! Settings: a rail beside the active page, a search over the rail. Other slices supply their own pages.

use gpui_kit::{
    AnyElement, App, Context, Div, Entity, EventEmitter, IntoElement, Render, ScrollHandle, SharedString, Window,
    component::{h_flex, input::InputState, scroll::ScrollableElement, v_flex},
    div,
    prelude::*,
    px,
};
use i18n::Key;
use tweak_ui::{
    Role, Text, tokens,
    widgets::{Anchor, DialogHandle, Shade, Spotted, anchor, badge, clipped, dialog, hint, rows, spot, switch, tabs, text},
};

use super::{
    Folders, Prefs, Setting, Settings, Shown, TabView,
    appearance::section,
    engine_rows::ENGINES,
    fonts::Matches,
    index::Fold,
    language::LANGUAGE,
    look_fields::LookFields,
    proxy::{PROXY, proxy_field},
    search::{Finder, Named, row_of},
    setting,
};
use crate::{
    engines::Engines,
    setup::{self, Setup},
    systray::TrayRelease,
    ui::{
        assets::Icon,
        dialog::{Kept, headed, show},
        key, section_head,
        text::t,
    },
};
use client::looks::Refused;

/// Links from outside Settings and from its search.
#[derive(Clone, Copy)]
pub enum Destination {
    Tab(Tab),
    Tables,
    /// A row on its page, scrolled to and flashed once the fold it sits in is open.
    Row(Tab, Anchor, Option<Fold>),
}

impl Destination {
    pub const SYNC: Self = Self::Tab(Tab::Sync);
}

#[derive(Clone, Copy, PartialEq)]
pub enum Tab {
    Appearance,
    Sources,
    Overlay,
    Hotkeys,
    Sounds,
    App,
    Resources,
    Sync,
    Plugins,
    About,
}

const TABS: [(Tab, Key, &str); 10] = [
    (Tab::Appearance, key::SETTINGS_APPEARANCE, "icons/palette.svg"),
    (Tab::Sources, key::SETTINGS_SOURCES, "icons/cpu.svg"),
    (Tab::Overlay, key::SETTINGS_OVERLAY, Icon::Layers.path()),
    (Tab::Hotkeys, key::SETTINGS_HOTKEYS, Icon::Keyboard.path()),
    (Tab::Sounds, key::SETTINGS_SOUNDS, Icon::Volume.path()),
    (Tab::App, key::SETTINGS_APP, Icon::Settings.path()),
    (Tab::Resources, key::SETTINGS_RESOURCES, "icons/hard-drive.svg"),
    (Tab::Sync, key::SETTINGS_SYNC, Icon::Cloud.path()),
    (Tab::Plugins, key::SETTINGS_PLUGINS, Icon::Code.path()),
    (Tab::About, key::SETTINGS_ABOUT, Icon::Info.path()),
];

impl Tab {
    /// Every page with its name and glyph, in the rail's order.
    pub fn all() -> impl Iterator<Item = (Tab, Key, &'static str)> {
        TABS.iter().copied()
    }
}

/// The dialog's open list: a folder row's picks, the languages, the stages or a font picker's families.
#[derive(PartialEq)]
pub(super) enum Menu {
    Folder(usize),
    Language,
    Stage,
    Font(Matches),
}

/// Which folds of the APPEARANCE tab are open.
#[derive(Default)]
pub(super) struct Folds([bool; 3]);

impl Folds {
    pub(super) fn is_open(&self, fold: Fold) -> bool {
        self.0[fold as usize]
    }

    pub(super) fn set(&mut self, fold: Fold, open: bool) {
        self.0[fold as usize] = open;
    }
}

/// The tabs other slices draw.
pub struct Tabs {
    pub scroll: ScrollHandle,
    pub overlay: TabView,
    pub hotkeys: TabView,
    pub sounds: TabView,
    pub resources: TabView,
    pub sync: TabView,
    pub plugins: TabView,
    pub about: TabView,
    /// Under Sources: the tables imported, which the search does not list.
    pub tables: gpui_kit::AnyView,
}

impl Tabs {
    /// The page another slice draws as `tab`; `None` for Settings' own.
    pub(super) fn of(&self, tab: Tab) -> Option<&TabView> {
        Some(match tab {
            Tab::Overlay => &self.overlay,
            Tab::Hotkeys => &self.hotkeys,
            Tab::Sounds => &self.sounds,
            Tab::Resources => &self.resources,
            Tab::Sync => &self.sync,
            Tab::Plugins => &self.plugins,
            Tab::About => &self.about,
            Tab::Appearance | Tab::Sources | Tab::App => return None,
        })
    }
}

/// The dialog at most, a narrower or shorter window shrinks it.
const SIZE: (f32, f32) = (1032., 718.);
/// A page's widest: a row's name and its control stay in one glance.
const PAGE: f32 = 760.;

/// The page now visible, or `None` when Settings closed.
pub struct Looked(pub Option<Tab>);

pub struct SettingsView {
    pub(super) settings: Entity<Settings>,
    pub(super) folders: Entity<Folders>,
    pub(super) engines: Entity<Engines>,
    // The folder rows' path fields, one per row of `folders`.
    pub(super) fields: Vec<Entity<InputState>>,
    pub(super) look_fields: LookFields,
    pub(super) proxy: Entity<InputState>,
    /// The proxy last typed did not parse.
    pub(super) proxy_refused: bool,
    pub(super) menu: Option<Menu>,
    /// Why the last look was not saved or renamed.
    pub(super) refused: Option<Refused>,
    /// The id of the saved look whose name is being edited.
    pub(super) renaming: Option<u32>,
    pub(super) folds: Folds,
    pub(super) tabs: Tabs,
    tab: Tab,
    pub(super) dialog: Option<DialogHandle>,
    pub(super) finder: Finder,
    /// The setting the search last opened, flashing.
    spotted: Option<Spotted>,
    setup: Entity<Setup>,
}

impl EventEmitter<Looked> for SettingsView {}

impl SettingsView {
    pub fn new(
        settings: Entity<Settings>,
        folders: Entity<Folders>,
        engines: Entity<Engines>,
        tabs: Tabs,
        setup: Entity<Setup>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        cx.observe(&setup, |view, _, cx| {
            if view.tab == Tab::Sources && view.is_open(cx) {
                cx.notify();
            }
        })
        .detach();
        cx.observe_window_activation(window, |view, window, cx| {
            if window.is_window_active() && view.tab == Tab::Sources && view.is_open(cx) {
                view.setup.update(cx, |setup, cx| setup.refresh(cx));
            }
        })
        .detach();
        cx.observe(&settings, |_, _, cx| cx.notify()).detach();
        cx.observe(&folders, |_, _, cx| cx.notify()).detach();
        cx.observe(&engines, |_, _, cx| cx.notify()).detach();
        cx.subscribe_in(&folders, window, |view, folders, &Shown(at), window, cx| view.folder_shown(folders, at, window, cx)).detach();
        let (look_fields, proxy, finder) = (LookFields::new(window, cx), proxy_field(window, cx), Finder::new(window, cx));
        let mut view = Self {
            settings,
            folders,
            engines,
            fields: Vec::new(),
            look_fields,
            proxy,
            proxy_refused: false,
            menu: None,
            refused: None,
            renaming: None,
            folds: Folds::default(),
            tabs,
            tab: Tab::Appearance,
            dialog: None,
            finder,
            spotted: None,
            setup,
        };
        view.fields_follow(window, cx);
        view.proxy_follows(window, cx);
        view
    }

    pub fn is_open(&self, cx: &App) -> bool {
        self.dialog.is_open(cx)
    }

    pub fn open(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.is_open(cx) {
            return;
        }
        // What the last look left open or refused is cleared as the next opens: the card drew it through its exit.
        (self.refused, self.renaming) = (None, None);
        let view = cx.entity();
        let card = move |handle: &DialogHandle, _: &mut Window, cx: &mut App| {
            headed(t(cx, key::SETTINGS), SIZE.0, Some(handle), view.clone(), cx).h(px(SIZE.1)).max_h_full()
        };
        let closed = cx.weak_entity();
        let settings = dialog(t(cx, key::SETTINGS), card).on_close(move |window, cx| {
            closed
                .update(cx, |view, cx| {
                    if !view.is_open(cx) {
                        view.spotted = None;
                        view.menu = None;
                        view.find_anew(window, cx);
                        cx.emit(Looked(None));
                    }
                })
                .ok();
        });
        self.dialog = show(settings, window, cx);
        // An update may have installed a newer version since the last look.
        self.folders.update(cx, |folders, cx| folders.scan(cx));
        self.fields_follow(window, cx);
        self.proxy_follows(window, cx);
        self.show_tab(self.tab, cx);
    }

    pub fn open_at(&mut self, link: Destination, window: &mut Window, cx: &mut Context<Self>) {
        self.tab = match link {
            Destination::Tab(tab) | Destination::Row(tab, ..) => tab,
            Destination::Tables => Tab::Sources,
        };
        if self.is_open(cx) {
            self.show_tab(self.tab, cx);
        } else {
            self.open(window, cx);
        }
        match link {
            Destination::Tables => self.tabs.scroll.scroll_to_top_of_item(1),
            // Once its page and its fold are drawn.
            Destination::Row(_, row, fold) => {
                if let Some(fold) = fold {
                    self.folds.set(fold, true);
                }
                self.spotted = Some(spot(row, window, cx));
            }
            Destination::Tab(_) => {}
        }
    }

    fn show_tab(&mut self, tab: Tab, cx: &mut Context<Self>) {
        self.tab = tab;
        self.menu = None;
        self.spotted = None;
        self.tabs.scroll.set_offset(Default::default());
        if tab == Tab::Sources {
            self.setup.update(cx, |setup, cx| setup.refresh(cx));
        }
        cx.emit(Looked(Some(tab)));
        cx.notify();
    }

    pub fn close(&self, window: &mut Window, cx: &mut App) {
        self.dialog.close(window, cx);
    }

    pub(super) fn edit_prefs(&self, change: impl FnOnce(&mut Prefs), cx: &mut App) {
        self.settings.update(cx, |settings, cx| settings.edit(change, cx));
    }

    fn rail(&self, cx: &Context<Self>) -> Div {
        let tk = tokens(cx);
        let index = |tab| TABS.iter().position(|&(id, ..)| id == tab).unwrap_or_default();
        let (alpha, view) = (t(cx, key::ALPHA), cx.weak_entity());
        let labels = TABS.map(|(_, name, _)| t(cx, name));
        let rail = tabs("settings-tabs", t(cx, key::SETTINGS), labels, index(self.tab), move |at, _, cx| {
            view.update(cx, |view, cx| view.show_tab(TABS[at].0, cx)).ok();
        })
        .vertical()
        .icons(TABS.map(|(_, _, glyph)| glyph))
        .badge(index(Tab::Plugins), alpha.clone(), badge(alpha, Role::Warning).small());
        let pages = match self.searching(cx) {
            true => self.finds_list(cx),
            false => rail.flex_1().min_h_0().into_any_element(),
        };
        v_flex()
            .flex_none()
            .w(px(226.))
            .gap(tk.u(3.))
            .px(tk.u(3.))
            .py(tk.u(4.))
            .bg(tk.color.sunken)
            .border_r_1()
            .border_color(tk.color.stroke_1)
            .child(self.search_field(cx))
            .child(pages)
    }

    pub(super) fn sources_listed() -> Vec<Setting> {
        vec![ENGINES]
    }

    pub(super) fn app_listed() -> Vec<Setting> {
        vec![LANGUAGE, CLOSE_TO_TRAY, TRAY_RELEASE, ASK_UNCONFIRMED, HIDE_FROM_CAPTURE, PROXY]
    }

    fn sources(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let engines = self.engine_rows(cx);
        let folders = self.folder_rows(cx);
        let parts = self.setup.read(cx).parts();
        let tk = tokens(cx);
        let folders = (!folders.is_empty()).then(|| section(key::SOURCES_FOLDERS, cx).children(folders));
        let components = (!parts.is_empty()).then(|| {
            let anchored =
                setup::rows(&self.setup, |_| true, cx).into_iter().zip(parts).map(|(row, part)| anchor(row_of(PART, &part.id), row));
            v_flex()
                .pb(tk.u(2.))
                .border_b_1()
                .border_color(tk.color.stroke_1)
                .child(section_head(key::SETUP_TITLE, parts.len(), cx).children(setup::updates(&self.setup, cx)))
                .child(rows().flush().rows(anchored))
        });
        v_flex().child(engines).children(folders).children(components)
    }

    /// The components as the search finds them, by what their rows say.
    pub(super) fn components_named(&self, cx: &App) -> Vec<Named> {
        let parts = self.setup.read(cx).parts().iter();
        parts.map(|part| Named::new(row_of(PART, &part.id), &part.name, &part.about, cx)).collect()
    }

    fn app(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let language = self.language_row(cx);
        let release = self.settings.read(cx).prefs().tray_release;
        let release = self.pref(&TRAY_RELEASE, TrayRelease::CHOICES, release, |p, release| p.tray_release = release, cx).border_b_1();
        let prefs = self.settings.read(cx).prefs();
        let (close_to_tray, hidden, ask_unconfirmed) = (!prefs.quit_on_close, prefs.hide_from_capture, !prefs.skip_unconfirmed_warning);
        let in_game = prefs.overlay_in_game() || client::wine();
        let toggle = |id: &'static str, entry: Setting, on: bool, set: fn(&mut Prefs, bool)| {
            setting(&entry, cx).child(
                switch(id, t(cx, entry.title), on, cx)
                    .on_press(cx.listener(move |view, _, _, cx| view.edit_prefs(|prefs| set(prefs, !on), cx))),
            )
        };
        // The in-game overlay is drawn in the game's own picture, which a capture takes whole.
        let capture =
            Setting { hint: Some(if in_game { key::HIDE_FROM_CAPTURE_INSIDE } else { key::HIDE_FROM_CAPTURE_HINT }), ..HIDE_FROM_CAPTURE };
        div()
            .flex()
            .flex_col()
            .flex_1()
            .min_w_0()
            .child(language)
            .child(toggle("close-to-tray", CLOSE_TO_TRAY, close_to_tray, |p, on| p.quit_on_close = !on))
            .child(release)
            // On until ALWAYS PLAY was pressed in the question itself.
            .child(toggle("unconfirmed-ask", ASK_UNCONFIRMED, ask_unconfirmed, |p, on| p.skip_unconfirmed_warning = !on))
            .child(toggle("hide-from-capture", capture, hidden, |p, on| p.hide_from_capture = on))
            .child(self.proxy_row(cx).border_b_0())
    }
}

/// A component's row, by its id.
const PART: Anchor = Anchor::new("sources-part");
const CLOSE_TO_TRAY: Setting = Setting::new(key::CLOSE_TO_TRAY, key::CLOSE_TO_TRAY_HINT);
const TRAY_RELEASE: Setting = Setting::new(key::TRAY_RELEASE, key::TRAY_RELEASE_HINT);
const ASK_UNCONFIRMED: Setting = Setting::new(key::RUN_UNCONFIRMED_ASK, key::RUN_UNCONFIRMED_ASK_HINT);
/// Found by its name alone: its hint depends on where the overlay is drawn.
const HIDE_FROM_CAPTURE: Setting = Setting::bare(key::HIDE_FROM_CAPTURE);

impl Render for SettingsView {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let body = match (self.tab, self.tabs.of(self.tab)) {
            (_, Some(page)) => page.view.clone().into_any_element(),
            (Tab::Appearance, _) => self.appearance(cx).into_any_element(),
            (Tab::Sources, _) => self.sources(cx).into_any_element(),
            _ => self.app(cx).into_any_element(),
        };
        let tk = tokens(cx);
        let block = || v_flex().flex_none().w_full().max_w(px(PAGE));
        let page = v_flex()
            .id("settings-page")
            .size_full()
            .items_center()
            .px(tk.u(8.))
            .pt(tk.u(3.))
            .pb(tk.u(7.))
            .overflow_y_scroll()
            .track_scroll(&self.tabs.scroll)
            .child(block().child(body))
            .when(self.tab == Tab::Sources, |page| page.child(block().child(self.tabs.tables.clone())));
        div()
            .flex()
            .flex_1()
            .min_h_0()
            .child(self.rail(cx))
            .child(div().relative().flex_1().min_w_0().child(page).vertical_scrollbar(&self.tabs.scroll))
    }
}

/// A setting's name over what it does (none: no line).
pub fn label(title: impl Into<SharedString>, about: impl Into<SharedString>, cx: &App) -> Div {
    described(title, about.into(), false, None, cx)
}

/// `cut`: the hint stays on one line, cut where the box ends, its whole in a tip.
/// `after`: a mark of the caller's after the name.
fn described(title: impl Into<SharedString>, about: SharedString, cut: bool, after: Option<AnyElement>, cx: &App) -> Div {
    let tk = tokens(cx);
    let title = text(Text::Label, title, cx).text_color(tk.color.text_1);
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
    let tk = tokens(cx);
    let about = about.into();
    let (least, pad) = if about.is_empty() { (0., 1.) } else { (56., 2.5) };
    div()
        .flex()
        .items_center()
        .min_h(px(least))
        .py(tk.u(pad))
        .gap(tk.u(4.))
        .border_b_1()
        .border_color(tk.color.stroke_1)
        .child(described(title, about, true, None, cx).flex_1().min_w_0())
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
