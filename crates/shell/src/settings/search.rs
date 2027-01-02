//! Settings' search: a field over the rail; while it holds text the rail gives way to what it finds, by page. The same
//! finds are Settings' share of the search everywhere.

use std::{
    hash::{Hash, Hasher},
    iter,
    rc::Rc,
};

use client::search::rank;
use gpui_kit::{
    AnyElement, App, Context, Entity, IntoElement, Pixels, Role, ScrollStrategy, SharedString, Size, Subscription, WeakEntity, Window,
    component::{
        VirtualListScrollHandle,
        input::{InputEvent, InputState},
        scroll::ScrollableElement,
        v_flex, v_virtual_list,
    },
    div,
    prelude::*,
    px, size,
};
use i18n::Key;
use rustc_hash::FxHasher;
use tweak_ui::{
    Text, tokens,
    widgets::{Anchor, Press, drives, menu_head, text},
};

use super::{
    Setting,
    index::{Body, Tab},
    view::{Destination, EXTRA_ICON, ExtraTitle, SettingsView, Within},
};
use crate::{
    search::{Found, Item, Provider, Tier},
    ui::{
        Run,
        choices::{CHOICE_HEIGHT, choice},
        input::{field, input},
        key,
        text::{self as words, Texts, english, english_of, t},
    },
};

pub(super) struct Finder {
    field: Entity<InputState>,
    /// What the field finds, as it read then, grouped by page in the rail's order.
    found: Vec<Match>,
    sizes: Rc<Vec<Size<Pixels>>>,
    /// Into `found`: what Enter opens.
    selected: usize,
    scroll: VirtualListScrollHandle,
    _kept: [Subscription; 4],
}

impl Finder {
    pub(super) fn new(window: &mut Window, cx: &mut Context<SettingsView>) -> Self {
        let (field, relabel) = input(key::SETTINGS_FIND, window, cx);
        let typed = cx.subscribe_in(&field, window, |view, _, event: &InputEvent, window, cx| match event {
            InputEvent::Change => view.refind(cx),
            InputEvent::PressEnter { .. } => view.go(view.finder.selected, window, cx),
            _ => {}
        });
        let texts = cx.observe_global::<Texts>(|view, cx| view.refind(cx));
        let look = cx.observe_global::<crate::ui::Look>(|view, cx| {
            if view.searching(cx) {
                view.refind(cx);
            }
        });
        let (found, sizes, scroll) = (Vec::new(), Rc::default(), VirtualListScrollHandle::new());
        Self { field, found, sizes, selected: 0, scroll, _kept: [typed, relabel, texts, look] }
    }
}

/// `anchor` for the row of `id`, the same however the list around it changes: a kept find never lands on another row.
pub(super) fn row_of(anchor: Anchor, id: &impl Hash) -> Anchor {
    let mut hasher = FxHasher::default();
    id.hash(&mut hasher);
    anchor.item(hasher.finish() as usize)
}

/// A row named at run time (an engine, an account, a folder, a component): found by what it says now, and its English.
pub(super) struct Named {
    anchor: Anchor,
    name: SharedString,
    about: SharedString,
    english: String,
}

impl Named {
    pub(super) fn new(anchor: Anchor, name: &model::Text, about: &model::Text, cx: &App) -> Self {
        let english = [name, about].map(|text| english_of(cx, text)).into_iter().filter(|line| !line.is_empty()).collect::<Vec<_>>();
        Self { anchor, name: words::text(cx, name), about: words::text(cx, about), english: english.join("\n") }
    }
}

/// Where a find opens: its row's anchor and what of the page it sits in.
type Row = (Anchor, Option<Within>);

struct Match {
    link: Destination,
    name: SharedString,
    glyph: Option<&'static str>,
    head: Option<SharedString>,
}

/// A page or a row as the search finds it.
struct Hit {
    page: usize,
    link: Destination,
    name: SharedString,
    /// Lower case: its name, then its hint and its section, a line each.
    search: String,
    english: String,
}

impl Hit {
    fn new(tab: Tab, row: Option<Row>, name: SharedString, also: &[SharedString], english: String) -> Self {
        let search = iter::once(&name).chain(also).map(|line| line.to_lowercase()).collect::<Vec<_>>().join("\n");
        let link = match row {
            Some((anchor, within)) => Destination::Row(tab, anchor, within),
            None => Destination::Tab(tab),
        };
        Self { page: tab as usize, link, name, search, english }
    }

    /// One that reads as `title` and `also`, found by their English too.
    fn keyed(tab: Tab, row: Option<Row>, title: Key, also: &[Key], cx: &App) -> Self {
        let keys = iter::once(&title).chain(also);
        let english = keys.map(|&key| english(cx, key)).filter(|line| !line.is_empty()).collect::<Vec<_>>().join("\n");
        let also: Vec<_> = also.iter().map(|&key| t(cx, key)).collect();
        Self::new(tab, row, t(cx, title), &also, english)
    }

    fn extra((at, tab): (usize, &ExtraTitle)) -> Self {
        Self {
            page: Tab::ALL.len() + at,
            link: Destination::Extra(tab.id.clone()),
            name: tab.title.clone(),
            search: tab.title.to_lowercase(),
            english: String::new(),
        }
    }

    fn is_page(&self) -> bool {
        !matches!(self.link, Destination::Row(..) | Destination::Plugin(..))
    }

    fn glyph(&self) -> &'static str {
        Tab::ALL.get(self.page).map_or(EXTRA_ICON, |&(_, _, glyph)| glyph)
    }

    fn heading(&self, title: impl Fn(Key) -> SharedString) -> SharedString {
        match Tab::ALL.get(self.page) {
            Some(&(_, key, _)) => title(key),
            None => self.name.clone(),
        }
    }
}

impl SettingsView {
    /// Opens Settings with the focus in its search, as Ctrl+F does while it is on top.
    pub fn find(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.open(window, cx);
        // An open list would stay over the page with no key to close it.
        self.close_lists(cx);
        self.fields_follow(window, cx);
        self.finder.field.update(cx, |field, cx| field.focus(window, cx));
    }

    /// Whether its dialog is the one on top.
    pub fn on_top(&self, cx: &App) -> bool {
        self.dialog.as_ref().is_some_and(|dialog| dialog.is_top(cx))
    }

    /// Settings' share of the search everywhere.
    pub fn finds(view: WeakEntity<Self>) -> Box<dyn Provider> {
        Box::new(Finds(view))
    }

    /// Each look starts with an empty search; emptied by code, the field says no change.
    pub(super) fn find_anew(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.finder.field.update(cx, |field, cx| field.set_value("", window, cx));
        self.refind(cx);
    }

    pub(super) fn searching(&self, cx: &App) -> bool {
        !self.finder.field.read(cx).value().trim().is_empty()
    }

    fn listed(&self, tab: Tab, cx: &App) -> Vec<Setting> {
        match &self.tabs.pages[tab as usize] {
            Body::Slice(page) => (page.listed)(),
            Body::Appearance => Self::appearance_listed(tweak_ui::look::knobs(cx)),
            Body::Sources => Vec::new(),
            Body::App => Self::app_listed(),
        }
    }

    /// `tab`'s rows named at run time.
    fn named(&self, tab: Tab, cx: &App) -> Vec<(usize, Named)> {
        if tab == Tab::Sources { self.sources.read(cx).named(cx) } else { Vec::new() }
    }

    /// Every page and its rows in the rail's order, as they read now.
    fn hits(&self, cx: &App) -> Vec<Hit> {
        Tab::all()
            .flat_map(|(tab, name, _)| {
                let settings = self.listed(tab, cx).into_iter().map(move |setting| {
                    let also: Vec<Key> = setting.hint.into_iter().chain(setting.section).collect();
                    Hit::keyed(tab, Some((setting.anchor(), setting.fold.map(Within::Fold))), setting.title, &also, cx)
                });
                let named = self.named(tab, cx).into_iter();
                let named = named.map(move |(at, named)| {
                    Hit::new(tab, Some((named.anchor, Some(Within::Source(at)))), named.name, &[named.about], named.english)
                });
                iter::once(Hit::keyed(tab, None, name, &[], cx)).chain(settings).chain(named)
            })
            .chain(iter::once(Hit { link: Destination::Browse, ..Hit::keyed(Tab::Plugins, None, key::PLUGINS_BROWSE, &[], cx) }))
            .chain(self.plugins.read(cx).settings().map(|(plugin, field)| {
                let label = words::text(cx, &field.label);
                Hit {
                    link: Destination::Plugin(plugin.id.clone(), field.id.clone()),
                    ..Hit::new(Tab::Plugins, None, label, &[plugin.name.clone().into()], english_of(cx, &field.label))
                }
            }))
            .chain(self.extra_titles().iter().enumerate().map(Hit::extra))
            .collect()
    }

    pub(super) fn refind(&mut self, cx: &mut Context<Self>) {
        let query = self.finder.field.read(cx).value().trim().to_lowercase();
        // Made as the user types, none for an empty field: engines, folders and components change.
        let hits = if query.is_empty() { Vec::new() } else { self.hits(cx) };
        let found = grouped(&hits, &query, |title| t(cx, title));
        let finder = &mut self.finder;
        finder.sizes = Rc::new(
            found
                .iter()
                .map(|hit| {
                    let head = if hit.head.is_some() { px(28.) } else { px(0.) };
                    size(px(0.), CHOICE_HEIGHT + head)
                })
                .collect(),
        );
        finder.found = found;
        finder.selected = 0;
        finder.scroll.scroll_to_item(0, ScrollStrategy::Top);
        cx.notify();
    }

    /// Opens find `row`'s page at it; the finds stay for the next.
    fn go(&mut self, row: usize, window: &mut Window, cx: &mut Context<Self>) {
        let Some(link) = self.finder.found.get(row).map(|hit| hit.link.clone()) else { return };
        self.finder.selected = row;
        self.open_at(link, window, cx);
    }

    /// The field over the rail, which drives the finds below it.
    pub(super) fn search_field(&self, cx: &Context<Self>) -> impl IntoElement + use<> {
        let finder = &self.finder;
        let (view, sizes) = (cx.weak_entity(), finder.sizes.clone());
        drives(field(&finder.field, t(cx, key::SETTINGS_FIND), cx), finder.found.len(), finder.selected, None, move |row, _, cx| {
            view.update(cx, |view, cx| {
                if !Rc::ptr_eq(&sizes, &view.finder.sizes) {
                    return;
                }
                view.finder.selected = row;
                view.finder.scroll.scroll_to_item(row, ScrollStrategy::Top);
                cx.notify();
            })
            .ok();
        })
    }

    /// What the field finds, in the rail's place.
    pub(super) fn finds_list(&self, cx: &Context<Self>) -> AnyElement {
        let (finder, tk) = (&self.finder, tokens(cx));
        if finder.found.is_empty() {
            return text(Text::Meta, t(cx, key::SETTINGS_FIND_NONE), cx).text_color(tk.color.text_3).px(tk.u(2.5)).into_any_element();
        }
        let list = v_virtual_list(cx.entity(), "settings-found", finder.sizes.clone(), |view, range, _, cx| {
            range
                .filter_map(|row| {
                    let hit = view.finder.found.get(row)?;
                    let selected = row == view.finder.selected;
                    let sizes = view.finder.sizes.clone();
                    let option = choice(("setting-found", row), hit.name.clone(), hit.glyph, selected, cx)
                        .aria_selected(selected)
                        .keeps_focus()
                        .on_activate(cx.listener(move |view, _, window, cx| {
                            if Rc::ptr_eq(&sizes, &view.finder.sizes) {
                                view.go(row, window, cx);
                            }
                        }));
                    Some(v_flex().when_some(hit.head.clone(), |row, title| row.child(menu_head(title, None, cx))).child(option))
                })
                .collect()
        })
        .track_scroll(&finder.scroll);
        div()
            .id("settings-results")
            .relative()
            .flex_1()
            .min_h_0()
            .role(Role::ListBox)
            .aria_label(t(cx, key::SETTINGS_FIND))
            .child(list)
            .vertical_scrollbar(&finder.scroll)
            .into_any_element()
    }
}

fn grouped(hits: &[Hit], query: &str, title: impl Fn(Key) -> SharedString) -> Vec<Match> {
    let mut ranked = rank(hits, query, hits.len(), |hit| (&hit.search, &hit.english, 0));
    ranked.sort_by_key(|&at| hits[at].page);
    let mut previous = None;
    ranked
        .into_iter()
        .map(|at| {
            let hit = &hits[at];
            let head = (previous.replace(hit.page) != Some(hit.page)).then(|| hit.heading(&title));
            Match { link: hit.link.clone(), name: hit.name.clone(), glyph: hit.is_page().then(|| hit.glyph()), head }
        })
        .collect()
}

/// Settings' share of the search everywhere: its pages, then every setting, each opening where it is.
struct Finds(WeakEntity<SettingsView>);

impl Provider for Finds {
    fn find(&self, cx: &App) -> Found {
        let Some(view) = self.0.upgrade() else { return Found::default() };
        let (hits, settings) = (view.read(cx).hits(cx), t(cx, key::SETTINGS));
        let pages = hits.iter().enumerate().filter(|(_, hit)| hit.is_page()).map(|(at, _)| at).collect();
        let item = |hit: Hit| {
            let glyph = hit.glyph();
            let tag = if hit.is_page() { settings.clone() } else { hit.heading(|key| t(cx, key)) };
            let (view, link) = (self.0.clone(), hit.link);
            let run: Run = Rc::new(move |window, cx| {
                view.update(cx, |view, cx| view.open_at(link.clone(), window, cx)).ok();
            });
            Item {
                name: hit.name,
                search: hit.search,
                english: hit.english,
                tag,
                meta: None,
                icon: Some(glyph),
                credit: None,
                tier: Tier::Settings,
                run,
            }
        };
        Found { items: hits.into_iter().map(item).collect(), groups: vec![(settings, pages)] }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn many_matches_keep_the_rail_order_and_rank_within_each_page() {
        let hits = (0..2000)
            .map(|i| {
                let tab = if i % 2 == 0 { Tab::Plugins } else { Tab::Appearance };
                let name = if i < 2 { format!("Other match {i}") } else { format!("Match {i}") };
                Hit::new(tab, None, name.into(), &[], String::new())
            })
            .collect::<Vec<_>>();
        let found = grouped(&hits, "match", |_| SharedString::default());
        assert_eq!(found.len(), 2000);
        assert_eq!(found.iter().filter(|row| row.head.is_some()).count(), 2);
        assert!(found[0].head.is_some() && found[1000].head.is_some());
        assert_eq!(found[0].name, "Match 3");
        assert_eq!(found[999].name, "Other match 1");
        assert!(matches!(found[1000].link, Destination::Tab(Tab::Plugins)));
        assert_eq!(found[1999].name, "Other match 0");
    }
}
