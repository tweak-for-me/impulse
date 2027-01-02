//! Settings: the rail and the active page, with a search over the rail.

use std::rc::Rc;

use client::looks::Refused;
use gpui_kit::{
    AnyElement, AnyView, App, Context, Div, Entity, EventEmitter, IntoElement, Render, SharedString, Window,
    component::{input::InputState, v_flex},
    prelude::*,
    px,
};
use model::SourceId;
use tweak_ui::{
    tokens,
    widgets::{Anchor, DialogHandle, ListBox, Press, Spotted, spot, tabs},
};

use super::{
    ExtraTab, Prefs, Settings, SourcesView, Tabs,
    appearance::{LookFields, Matches},
    index::{Body, Fold, Tab},
    proxy::proxy_field,
    search::Finder,
};
use crate::ui::{
    assets::Icon,
    choices::{CHOICE_HEIGHT, choice},
    dialog::{Kept, beside, paged, rail, show},
    key, redraw_on,
    text::t,
};

/// Links from outside Settings and from its search.
#[derive(Clone)]
pub enum Destination {
    Tab(Tab),
    /// A row on its page, scrolled to and flashed once what it sits in is open.
    Row(Tab, Anchor, Option<Within>),
    Extra(SharedString),
    Browse,
    Plugin(SourceId, String),
}

/// What of a page a row is drawn in.
#[derive(Clone, Copy)]
pub enum Within {
    Fold(Fold),
    /// The tab of Sources, by its place.
    Source(usize),
}

impl Destination {
    pub const SYNC: Self = Self::Tab(Tab::Sync);
}

/// The dialog's open list: the languages, the stages or a font picker's families.
#[derive(PartialEq)]
pub(super) enum Menu {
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

/// Rail callbacks and search results must not keep a disabled view alive.
pub(super) struct ExtraTitle {
    pub id: SharedString,
    pub title: SharedString,
}

pub(super) const EXTRA_ICON: &str = Icon::Code.path();

struct Extras {
    titles: Rc<[ExtraTitle]>,
    views: Vec<AnyView>,
}

fn extra_at(titles: &[ExtraTitle], id: &str) -> Option<usize> {
    titles.iter().position(|tab| &*tab.id == id).map(|at| Tab::ALL.len() + at)
}

fn retained(at: usize, before: &[ExtraTitle], after: &[ExtraTitle]) -> Option<usize> {
    match at.checked_sub(Tab::ALL.len()) {
        Some(extra) => extra_at(after, &before[extra].id),
        None => Some(at),
    }
}

/// A page's widest: a row's name and its control stay in one glance.
const PAGE: f32 = 760.;

/// The native page now visible, or `None` on a contribution or when Settings closed.
pub struct Looked(pub Option<Tab>);

pub struct SettingsView {
    pub(super) plugins: Entity<crate::plugins::Plugins>,
    pub(super) settings: Entity<Settings>,
    pub(super) sources: Entity<SourcesView>,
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
    extras: Option<Extras>,
    /// Into the native pages followed by the contributions.
    at: usize,
    pub(super) dialog: Option<DialogHandle>,
    pub(super) finder: Finder,
    /// The setting the search last opened, flashing.
    spotted: Option<Spotted>,
}

impl EventEmitter<Looked> for SettingsView {}

impl SettingsView {
    pub fn new(
        settings: Entity<Settings>,
        plugins: Entity<crate::plugins::Plugins>,
        sources: Entity<SourcesView>,
        tabs: Tabs,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        cx.observe_window_activation(window, |view, window, cx| {
            if window.is_window_active() && view.at == Tab::Sources as usize && view.is_open(cx) {
                view.sources.update(cx, |sources, cx| sources.refresh(cx));
            }
        })
        .detach();
        redraw_on(&[&settings, &sources, &plugins], cx);
        cx.subscribe_in(&plugins, window, |view, plugins, trial: &crate::plugins::TryLook, window, cx| {
            let owner = plugins.read(cx);
            let Some(p) = owner.installed(&trial.0).cloned() else { return };
            let art = owner.icon(&p);
            view.close(window, cx);
            view.settings.update(cx, |settings, cx| settings.try_look(&p, art, trial.1, window, cx));
        })
        .detach();
        let (look_fields, proxy, finder) = (LookFields::new(window, cx), proxy_field(window, cx), Finder::new(window, cx));
        let mut view = Self {
            settings,
            plugins,
            sources,
            look_fields,
            proxy,
            proxy_refused: false,
            menu: None,
            refused: None,
            renaming: None,
            folds: Folds::default(),
            tabs,
            extras: None,
            at: Tab::Appearance as usize,
            dialog: None,
            finder,
            spotted: None,
        };
        view.fields_follow(window, cx);
        view.proxy_follows(window, cx);
        view
    }

    pub(super) fn extra_titles(&self) -> &[ExtraTitle] {
        self.extras.as_ref().map_or(&[], |extras| &extras.titles)
    }

    /// Replaces the resolved list in caller order. A surviving id keeps its scroll through a reorder.
    pub fn set_extra_tabs(&mut self, tabs: Vec<ExtraTab>, cx: &mut Context<Self>) {
        if tabs.is_empty() && self.extras.is_none() {
            return;
        }
        let (titles, views): (Vec<_>, _) =
            tabs.into_iter().map(|tab| (ExtraTitle { id: tab.id.into(), title: tab.title }, tab.view)).unzip();
        let kept = retained(self.at, self.extra_titles(), &titles);
        self.extras = (!titles.is_empty()).then(|| Extras { titles: titles.into(), views });
        if let Some(at) = kept {
            self.at = at;
        } else {
            self.at = Tab::Appearance as usize;
            self.tabs.scroll.set_offset(Default::default());
            if self.is_open(cx) {
                cx.emit(Looked(Some(Tab::Appearance)));
            }
        }
        if self.searching(cx) {
            self.refind(cx);
        } else {
            cx.notify();
        }
    }

    pub fn active_extra(&self, cx: &App) -> Option<&str> {
        let at = self.at.checked_sub(Tab::ALL.len())?;
        self.is_open(cx).then(|| &*self.extra_titles()[at].id)
    }

    pub fn is_open(&self, cx: &App) -> bool {
        self.dialog.is_open(cx)
    }

    /// On the tab of the last look, as it was left.
    pub fn open(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.open_tab(self.at, window, cx);
    }

    /// A link can outlive the contribution in an open palette.
    pub fn open_extra(&mut self, id: &str, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(at) = extra_at(self.extra_titles(), id) {
            self.open_tab(at, window, cx);
        }
    }

    fn open_tab(&mut self, at: usize, window: &mut Window, cx: &mut Context<Self>) {
        if self.is_open(cx) {
            return self.show_tab(at, cx);
        }
        // What the last look left open or refused is cleared as the next opens: the card drew it through its exit.
        (self.refused, self.renaming) = (None, None);
        let closed = cx.weak_entity();
        let settings = paged(key::SETTINGS, cx.entity(), cx).on_close(move |window, cx| {
            closed
                .update(cx, |view, cx| {
                    if !view.is_open(cx) {
                        view.spotted = None;
                        view.close_lists(cx);
                        view.find_anew(window, cx);
                        cx.emit(Looked(None));
                    }
                })
                .ok();
        });
        self.dialog = show(settings, window, cx);
        self.fields_follow(window, cx);
        self.proxy_follows(window, cx);
        self.show_tab(at, cx);
    }

    pub fn open_at(&mut self, link: Destination, window: &mut Window, cx: &mut Context<Self>) {
        match link {
            Destination::Tab(tab) => self.open_tab(tab as usize, window, cx),
            Destination::Browse => self.plugins.update(cx, |p, cx| p.browse(None, cx)),
            Destination::Plugin(id, field) => self.plugins.update(cx, |p, cx| p.present(&id, Some(&field), cx)),
            Destination::Extra(id) => self.open_extra(&id, window, cx),
            Destination::Row(tab, row, within) => {
                self.open_tab(tab as usize, window, cx);
                match within {
                    Some(Within::Fold(fold)) => self.folds.set(fold, true),
                    Some(Within::Source(at)) => self.show_source(at, cx),
                    None => {}
                }
                // Once its page and what it sits in are drawn.
                self.spotted = Some(spot(row, window, cx));
            }
        }
    }

    /// Opens Sources at what `source` has here.
    pub fn open_source(&mut self, source: &SourceId, window: &mut Window, cx: &mut Context<Self>) {
        self.open_tab(Tab::Sources as usize, window, cx);
        if let Some(at) = self.sources.read(cx).tab_of(source, cx) {
            self.show_source(at, cx);
        }
    }

    fn show_source(&mut self, at: usize, cx: &mut Context<Self>) {
        if self.sources.update(cx, |sources, cx| sources.show(at, cx)) {
            self.tabs.scroll.set_offset(Default::default());
        }
    }

    /// Its own open list and Sources' one.
    pub(super) fn close_lists(&mut self, cx: &mut Context<Self>) {
        self.menu = None;
        self.sources.update(cx, |sources, cx| sources.close_list(cx));
    }

    fn show_tab(&mut self, at: usize, cx: &mut Context<Self>) {
        if self.at != at {
            self.tabs.scroll.set_offset(Default::default());
        }
        self.at = at;
        self.close_lists(cx);
        self.spotted = None;
        let tab = Tab::ALL.get(at).map(|&(tab, ..)| tab);
        if tab == Some(Tab::Sources) {
            self.sources.update(cx, |sources, cx| sources.refresh(cx));
        }
        cx.emit(Looked(tab));
        cx.notify();
    }

    pub fn close(&self, window: &mut Window, cx: &mut App) {
        self.dialog.close(window, cx);
    }

    pub(super) fn edit_prefs(&self, change: impl FnOnce(&mut Prefs), cx: &mut App) {
        self.settings.update(cx, |settings, cx| settings.edit(change, cx));
    }

    fn tab_list(&self, cx: &Context<Self>) -> AnyElement {
        let view = cx.weak_entity();
        let labels = Tab::all().map(|(_, name, _)| t(cx, name));
        let native = tabs("settings-tabs", t(cx, key::SETTINGS), labels, self.at, move |at, _, cx| {
            view.update(cx, |view, cx| view.show_tab(at, cx)).ok();
        })
        .vertical()
        .icons(Tab::all().map(|(_, _, glyph)| glyph));
        let updates = self.plugins.read(cx).update_count();
        let native = native.when(updates != 0, |tabs| {
            let count = SharedString::from(updates.to_string());
            tabs.badge(Tab::Plugins as usize, count.clone(), tweak_ui::widgets::badge(count, tweak_ui::Role::Accent))
        });
        let Some(extras) = &self.extras else { return native.flex_1().min_h_0().into_any_element() };

        // The kit's tabs use the label as identity. Contributions can share a title.
        let (keys, titles) = (extras.titles.clone(), extras.titles.clone());
        let current = self.at.checked_sub(Tab::ALL.len());
        let view = cx.weak_entity();
        let list = ListBox::windowed(
            v_flex().id("settings-extras").flex_none(),
            t(cx, key::SETTINGS_PLUGINS),
            current,
            titles.len(),
            |i| CHOICE_HEIGHT * i as f32,
            move |i, _| keys[i].id.clone().into(),
            move |i, _, cx| {
                let (view, id) = (view.clone(), titles[i].id.clone());
                choice(("settings-extra", i), titles[i].title.clone(), Some(EXTRA_ICON), current == Some(i), cx)
                    .on_activate(move |_, window, cx| _ = view.update(cx, |view, cx| view.open_extra(&id, window, cx)))
            },
        );
        v_flex().id("settings-rail").flex_1().min_h_0().overflow_y_scroll().child(native.flex_none()).child(list).into_any_element()
    }

    fn rail(&self, cx: &Context<Self>) -> Div {
        let pages = if self.searching(cx) { self.finds_list(cx) } else { self.tab_list(cx) };
        rail(226., cx).child(self.search_field(cx)).child(pages)
    }
}

impl Render for SettingsView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let body = match self.tabs.pages.get(self.at) {
            Some(Body::Slice(page)) => page.view.clone().into_any_element(),
            Some(Body::Appearance) => self.appearance(window, cx).into_any_element(),
            Some(Body::Sources) => self.sources.clone().into_any_element(),
            Some(Body::App) => self.app(cx).into_any_element(),
            None => self.extras.as_ref().expect("active contribution").views[self.at - Tab::ALL.len()].clone().into_any_element(),
        };
        let tk = tokens(cx);
        let block = || v_flex().flex_none().w_full().max_w(px(PAGE));
        let view = cx.weak_entity();
        let strip = match self.tabs.pages.get(self.at) {
            Some(Body::Slice(page)) => page.strip.as_ref().map(|strip| strip(cx)),
            Some(Body::Sources) => {
                let strip = self.sources.read(cx).strip(move |at, _, cx| _ = view.update(cx, |view, cx| view.show_source(at, cx)), cx);
                Some(strip.into_any_element())
            }
            _ => None,
        }
        .map(|strip| v_flex().flex_none().items_center().px(tk.u(8.)).pt(tk.u(1.)).child(block().child(strip)));
        let page = v_flex()
            .id("settings-page")
            .flex_1()
            .min_h_0()
            .w_full()
            .items_center()
            .px(tk.u(8.))
            .pt(tk.u(3.))
            .pb(tk.u(7.))
            .overflow_y_scroll()
            .track_scroll(&self.tabs.scroll)
            .child(block().when(self.at >= Tab::ALL.len(), |block| block.h_full()).child(body));
        let page = v_flex().size_full().children(strip).child(page);
        beside(self.rail(cx), "settings-pages", self.at, page, &self.tabs.scroll)
    }
}
