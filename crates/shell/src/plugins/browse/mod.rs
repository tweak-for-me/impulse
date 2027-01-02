mod list;
mod notice;
mod page;
mod readme;
mod transfer;

use std::sync::Arc;

use blocking::unblock;
use client::plugins::{Catalog, Changes, Entry, Found, Overview, Problem, Search};
use gpui_kit::{
    Axis, Context, Entity, FocusHandle, IntoElement, Render, ScrollHandle, Task, UniformListScrollHandle, Window,
    component::{h_flex, input::InputState, v_flex},
    prelude::*,
};
use model::{SourceId, market::Kind};
use tweak_ui::{
    tokens,
    widgets::{DialogHandle, Dismiss, dialog, pages},
};

use super::{Plugins, approval::Install, navigation::Changed};
use crate::ui::{
    dialog::{Kept, headed},
    input::form_input,
    key::*,
    text::{Texts, t},
};

#[derive(Default)]
struct Documents {
    readme: Option<readme::Article>,
    changes: Vec<Changes>,
    failed: Option<model::Failure>,
}

#[derive(Clone, Copy, PartialEq)]
enum Menu {
    Sort,
    Repository,
}

struct Browse {
    plugins: Entity<Plugins>,
    dialog: Option<DialogHandle>,
    overview: Arc<Overview>,
    direct: Option<client::plugins::Address>,
    input: Entity<InputState>,
    menu: Option<Menu>,
    search: Search,
    catalog: Option<Arc<Catalog>>,
    rows: Vec<std::cell::OnceCell<list::Summary>>,
    found: Found,
    query: String,
    matches: Vec<std::cell::OnceCell<list::Matches>>,
    back: FocusHandle,
    primary: FocusHandle,
    next: FocusHandle,
    focus_step: bool,
    page_scroll: ScrollHandle,
    missing: bool,
    selected: Option<SourceId>,
    at: Option<usize>,
    scroll: UniformListScrollHandle,
    tile_open: bool,
    tab: usize,
    shot: usize,
    documents: Documents,
    loading: bool,
    copying: Option<Task<()>>,
    reading: Option<Task<()>>,
    transfer: Option<transfer::Download>,
    problem: Option<(SourceId, Problem)>,
}

impl Plugins {
    pub fn open_browser(&mut self, kind: Option<Kind>, selected: Option<SourceId>, window: &mut Window, cx: &mut Context<Self>) {
        let direct = selected.as_ref().and_then(|id| self.overview.row(id)?.from.as_ref()).filter(|f| f.own).map(|f| f.address.clone());
        self.show_catalog(kind, selected, direct, String::new(), window, cx);
    }
    pub(super) fn show_catalog(
        &mut self,
        kind: Option<Kind>,
        selected: Option<SourceId>,
        direct: Option<client::plugins::Address>,
        query: String,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.browser.close(window, cx);
        let plugins = cx.entity();
        let overview = self.overview.clone();
        let view = cx.new(|cx: &mut Context<Browse>| {
            let (input, relabel) = form_input(PLUGINS_SEARCH, Browse::enter, window, cx);
            relabel.detach();
            if !query.is_empty() {
                input.update(cx, |field, cx| field.set_value(query.clone(), window, cx));
            }
            cx.observe(&input, |view, input, cx| {
                let query = input.read(cx).value();
                if query.as_ref() != view.search.text {
                    view.search.text = query.to_string();
                    view.filter(cx);
                }
            })
            .detach();
            let language = cx.global::<Texts>().language();
            cx.observe_global_in::<Texts>(window, move |view, window, cx| {
                if language != cx.global::<Texts>().language() {
                    view.dialog.close(window, cx);
                }
            })
            .detach();
            cx.subscribe(&plugins, |view, owner, _: &Changed, cx| {
                view.overview = owner.read(cx).overview.clone();
                view.load(false, cx);
            })
            .detach();
            cx.subscribe(&plugins, |view, _, installed: &Install, cx| {
                if let Some(catalog) = &view.catalog
                    && let Some(at) = view.found.rows.iter().position(|&i| catalog.entries()[i].id == installed.id)
                {
                    view.tile_open = view.grid();
                    view.select(at, cx);
                    view.page_scroll.set_offset(Default::default());
                    view.focus_step = true;
                    view.scroll.scroll_to_item(at, gpui_kit::ScrollStrategy::Nearest);
                }
                cx.notify();
            })
            .detach();
            cx.observe(&plugins, |_, _, cx| cx.notify()).detach();
            Browse {
                plugins,
                dialog: None,
                overview,
                direct,
                input,
                menu: None,
                search: Search { text: query, kind, works: selected.is_none(), ..Search::default() },
                catalog: None,
                rows: Vec::new(),
                found: Found::default(),
                query: String::new(),
                matches: Vec::new(),
                back: cx.focus_handle(),
                primary: cx.focus_handle(),
                next: cx.focus_handle(),
                focus_step: false,
                page_scroll: ScrollHandle::new(),
                missing: false,
                selected,
                at: None,
                scroll: UniformListScrollHandle::new(),
                tile_open: false,
                tab: 0,
                shot: 0,
                documents: Documents::default(),
                loading: true,
                copying: None,
                reading: None,
                transfer: None,
                problem: None,
            }
        });
        let body = view.clone();
        let modal = dialog(t(cx, PLUGINS_BROWSE), move |handle, _, cx| {
            headed(
                t(cx, PLUGINS_BROWSE),
                1032.,
                Some(handle),
                body.clone().cached(gpui_kit::StyleRefinement::default().flex_1().min_h_0()),
                cx,
            )
            .h(tokens(cx).px(680.))
            .max_h_full()
        });
        self.browser = crate::ui::dialog::show(modal, window, cx);
        if view.read(cx).direct.is_none() {
            let input = view.read(cx).input.clone();
            input.update(cx, |field, cx| field.focus(window, cx));
        }
        let client = self.plugins.clone();
        let dialog = self.browser.clone();
        cx.defer(move |cx| {
            view.update(cx, |view, cx| {
                view.dialog = dialog;
                view.load(true, cx);
            })
        });
        if client.overview().is_none() {
            self.refresh(cx);
        }
    }
}

impl Browse {
    fn load(&mut self, first: bool, cx: &mut Context<Self>) {
        let client = self.plugins.read(cx).client().clone();
        let source = client.clone();
        let direct = self.direct.clone();
        let worker = cx.spawn(async move |view, cx| {
            let catalog = unblock(move || if let Some(address) = direct { source.catalog_at(&address) } else { source.catalog() }).await;
            _ = view.update(cx, |view, cx| {
                if let Some(id) = view.selected.as_ref()
                    && let Some(entry) = catalog.find(id)
                    && view.entry().is_some_and(|old| {
                        old.from() != entry.from()
                            || old.listed().readme != entry.listed().readme
                            || old.listed().changelog != entry.listed().changelog
                    })
                {
                    view.reading = None;
                }
                view.rows = (0..catalog.entries().len()).map(|_| Default::default()).collect();
                view.catalog = Some(catalog);
                if view.direct.is_some() {
                    view.loading = false;
                }
                view.filter(cx);
            });
        });
        self.copying = Some(worker);
        if first && self.direct.is_none() {
            cx.spawn(async move |view, cx| {
                unblock(move || client.check_due()).await;
                _ = view.update(cx, |view, cx| {
                    view.loading = false;
                    cx.notify();
                });
            })
            .detach();
        }
    }

    fn entry(&self) -> Option<&Entry> {
        let at = *self.found.rows.get(self.at?)?;
        self.catalog.as_ref()?.entries().get(at)
    }

    fn filter(&mut self, cx: &mut Context<Self>) {
        let Some(catalog) = &self.catalog else { return };
        self.found = catalog.search(&self.search);
        self.query = self.search.text.trim().to_lowercase();
        self.matches = if self.query.is_empty() { Vec::new() } else { vec![Default::default(); self.found.rows.len()] };
        let at = self.selected.as_ref().and_then(|id| self.found.rows.iter().position(|&at| catalog.entries()[at].id == *id));
        if at.is_none() && self.selected.is_some() && self.at.is_none() && self.search.text.is_empty() {
            self.missing = true;
            cx.notify();
            return;
        }
        self.select(at.unwrap_or(0), cx);
        if let Some(at) = self.at {
            self.scroll.scroll_to_item(at, gpui_kit::ScrollStrategy::Nearest);
        }
    }

    fn select(&mut self, at: usize, cx: &mut Context<Self>) {
        self.missing = false;
        self.at = self.found.rows.get(at).map(|_| at);
        let id = self.entry().map(|entry| entry.id.clone());
        if id != self.selected || self.reading.is_none() {
            self.selected = id;
            self.page_scroll = ScrollHandle::new();
            self.tab = 0;
            self.shot = 0;
            self.documents = Documents::default();
            self.reading = None;
            if !self.grid() || self.tile_open {
                self.read(cx);
            }
        }
        cx.notify();
    }

    fn read(&mut self, cx: &mut Context<Self>) {
        let Some(entry) = self.entry() else { return };
        let client = self.plugins.read(cx).client().clone();
        let (address, listed) = (entry.from().clone(), entry.listed().clone());
        let local = self.overview.row(&entry.id).map(|r| r.plugin.clone());
        self.reading = Some(cx.spawn(async move |view, cx| {
            let docs = unblock(move || {
                let client::plugins::Documents { readme, changes, failed } = client.documents(&address, &listed, local.as_ref());
                Documents { readme: readme.map(readme::Article::new), changes, failed }
            })
            .await;
            _ = view.update(cx, |view, cx| {
                view.documents = docs;
                cx.notify();
            });
        }));
    }

    fn enter(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.grid()
            && let Some(at) = self.at
        {
            self.show_theme(at, window, cx);
        } else if self.primary.is_rendered(window) {
            self.primary.focus(window, cx);
        }
    }

    fn show_theme(&mut self, at: usize, window: &mut Window, cx: &mut Context<Self>) {
        self.tile_open = true;
        self.select(at, cx);
        self.back.focus(window, cx);
    }

    fn back(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.tile_open = false;
        self.input.update(cx, |field, cx| field.focus(window, cx));
        cx.notify();
    }

    fn grid(&self) -> bool {
        self.search.kind == Some(Kind::Themes)
    }

    fn open(&mut self, id: &SourceId, part: Option<&str>, window: &mut Window, cx: &mut Context<Self>) {
        self.dialog.close(window, cx);
        self.plugins.update(cx, |plugins, cx| plugins.present(id, part, cx));
    }
}

impl Render for Browse {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        // The approval can close before its replacement buttons have mounted.
        if self.focus_step && !self.plugins.read(cx).busy {
            self.focus_step = false;
            cx.on_next_frame(window, |v, window, cx| {
                if v.dialog.as_ref().is_some_and(|d| d.is_top(cx)) {
                    let focus = if v.next.is_rendered(window) { &v.next } else { &v.primary };
                    focus.focus(window, cx);
                }
            });
        }
        let tk = tokens(cx);
        let grid = self.grid();
        if self.direct.is_some() {
            let page = self.entry().map(|entry| self.page(entry, window, cx));
            return v_flex().size_full().children(page).when(self.entry().is_none(), |b| b.child(self.empty(cx)));
        }
        let body = if grid && !self.tile_open {
            v_flex()
                .flex_1()
                .min_h_0()
                .px(tk.u(4.))
                .pt(tk.u(3.))
                .pb(tk.u(4.))
                .gap(tk.u(2.5))
                .child(h_flex().gap(tk.u(3.)).child(self.field(cx).w(tk.px(316.))).child(self.count(cx).flex_1()))
                .when_else(self.found.rows.is_empty(), |b| b.child(self.empty(cx)), |b| b.child(self.tiles(cx)))
        } else {
            h_flex()
                .flex_1()
                .min_h_0()
                .items_stretch()
                .when(!grid, |b| b.child(self.rail(cx)))
                .when_some(self.entry(), |b, entry| b.child(self.page(entry, window, cx)))
                .when(self.entry().is_none(), |b| b.child(self.empty(cx)))
        };
        let body = if grid {
            pages("theme-pages", usize::from(self.tile_open), Axis::Horizontal, body).by(tokens(cx).px(24.)).into_any_element()
        } else {
            body.into_any_element()
        };
        v_flex()
            .size_full()
            .image_cache(gpui_kit::retain_all("catalog-icons"))
            .child(self.filters(cx))
            .child(body)
            .when(grid && self.tile_open, |root| root.on_action(cx.listener(|v, _: &Dismiss, w, cx| v.back(w, cx))))
    }
}
