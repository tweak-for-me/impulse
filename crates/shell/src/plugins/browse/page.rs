use client::plugins::{Address, Entry, Standing};
use gpui_kit::{
    App, Context, Div, IntoElement, SharedString, Window,
    component::{h_flex, v_flex},
    prelude::*,
};
use i18n::Arg;
use model::market::{Day, later};
use tweak_ui::{
    Role, Text, tokens,
    widgets::{
        Press, Size, Variant, badge, button, button_with_icon, card, dialog, empty, frame, hint, icon, name, pager, stat, strict_markdown,
        tabs, text,
    },
};

use super::{
    super::{access, adds, fields},
    Browse,
    list::count,
};
use crate::ui::{
    assets::Icon,
    dialog::{Kept, headed, link},
    key::*,
    open_web,
    text::{day, sized, t, tf, why},
};

pub(super) fn date(day: Day, cx: &App) -> SharedString {
    tf(cx, DAY, &[("day", Arg::Num(day.day.into())), ("month", Arg::Num(day.month.into())), ("year", Arg::Str(&day.year.to_string()))])
}

impl Browse {
    pub(super) fn try_look(&self, id: &model::SourceId, window: &mut Window, cx: &mut Context<Self>) {
        self.dialog.close(window, cx);
        self.plugins.update(cx, |_, cx| cx.emit(crate::plugins::TryLook(id.clone(), self.shot)));
    }

    fn heading(&self, entry: &Entry, cx: &Context<Self>) -> Div {
        let tk = tokens(cx);
        let listed = entry.listed();
        let about = &listed.about;
        let client = self.plugins.read(cx).client();
        let release = entry.release(client.here());
        let installed = self.overview.row(&entry.id);
        let version = installed.map(|r| r.plugin.version.clone()).unwrap_or_else(|| release.version.to_string());
        let dot = || hint("\u{b7}", cx).text_color(tk.color.text_4);
        let meta = h_flex()
            .flex_wrap()
            .gap(tk.u(1.))
            .child(super::super::opened::author(about, cx))
            .child(dot())
            .child(hint(version, cx))
            .children(release.date.map(|d| h_flex().gap(tk.u(1.)).child(dot()).child(hint(date(d, cx), cx))));
        let heading = v_flex().flex_1().min_w_0().pt(tk.u(0.5)).gap(tk.u(1.)).child(text(Text::Title, listed.name.clone(), cx)).child(meta);
        let title =
            h_flex().items_start().gap(tk.u(4.)).child(self.art(listed, about.icon.as_deref(), cx).size(64.).decoration()).child(heading);
        if let Some(download) = self.transfer.as_ref().filter(|d| d.id == entry.id) {
            return title.child(download.bar(&self.primary, cx));
        }
        let (key, variant, role, off) = match &entry.standing {
            Standing::Installed if installed.is_some_and(|r| !r.plugin.looks.is_empty()) => {
                (PLUGINS_USE, Variant::Solid, Role::Accent, false)
            }
            Standing::Installed if self.offline() => (PLUGINS_OFF, Variant::Outline, Role::Neutral, false),
            Standing::Installed | Standing::Off => (PLUGINS_OPEN, Variant::Outline, Role::Neutral, false),
            Standing::Update(_) => (PLUGINS_UPDATE, Variant::Solid, Role::Accent, false),
            Standing::Withdrawn(_) if installed.is_some() => (PLUGINS_REMOVE, Variant::Outline, Role::Danger, false),
            Standing::New => (PLUGINS_INSTALL, Variant::Solid, Role::Accent, false),
            _ => (PLUGINS_INSTALL, Variant::Outline, Role::Neutral, true),
        };
        let (source, repo, id) = (entry.from().clone(), entry.repository().to_owned(), entry.id.clone());
        let version = match &entry.standing {
            Standing::Update(version) => version.to_string(),
            _ => release.version.to_string(),
        };
        let stale = self.overview.repositories.iter().any(|r| r.address == source && r.contact.silent.is_some());
        let disabled =
            off || self.transfer.is_some() || self.plugins.read(cx).busy || (stale && matches!(key, PLUGINS_INSTALL | PLUGINS_UPDATE));
        let action = if matches!(key, PLUGINS_INSTALL | PLUGINS_UPDATE) {
            button_with_icon("primary", t(cx, key), Icon::Download.path(), variant, role, Size::Lg, cx)
        } else {
            button("primary", t(cx, key), variant, role, Size::Lg, cx)
        };
        title.child(
            action.mt(tk.u(0.5)).aria_description(listed.name.clone()).when(!disabled, |b| b.track_focus(&self.primary)).on_press_unless(
                disabled,
                cx.listener(move |v, _, w, cx| {
                    if key == PLUGINS_USE {
                        v.try_look(&id, w, cx);
                    } else if key == PLUGINS_OFF {
                        v.plugins.update(cx, |p, cx| p.set_enabled(id.clone(), false, cx));
                    } else if key == PLUGINS_REMOVE {
                        v.plugins.update(cx, |p, cx| p.ask_remove(&id, w, cx));
                    } else if key == PLUGINS_OPEN {
                        v.open(&id, None, w, cx);
                    } else if v.selected.as_ref() == Some(&id) {
                        v.download(source.clone(), repo.clone(), Some(&version), w, cx);
                    }
                }),
            ),
        )
    }

    pub(super) fn offer(
        &self,
        address: &Address,
        repo: &str,
        version: String,
        label: SharedString,
        cx: &Context<Self>,
    ) -> impl IntoElement + use<> {
        let stale = self.overview.repositories.iter().any(|r| r.address == *address && r.contact.silent.is_some());
        let (address, repo) = (address.clone(), repo.to_owned());
        button(SharedString::from(address.url().to_owned()), label, Variant::Outline, Role::Neutral, Size::Sm, cx).on_press_unless(
            self.transfer.is_some() || self.plugins.read(cx).busy || stale,
            cx.listener(move |v, _, w, cx| v.download(address.clone(), repo.clone(), Some(&version), w, cx)),
        )
    }

    fn enlarge(&self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(entry) = self.entry() else { return };
        let title = SharedString::from(entry.listed().name.clone());
        let view = cx.entity();
        let focus = cx.focus_handle();
        let first = focus.clone();
        let modal = dialog(title.clone(), move |handle, window, cx| {
            let v = view.read(cx);
            let tk = tokens(cx);
            let width = ((window.viewport_size().height - tk.px(124.)) * 1.6).min(tk.px(1280.));
            let mut body = v_flex().image_cache(gpui_kit::retain_all("full-picture"));
            if let Some(entry) = v.entry()
                && let Some(at) = v.at
            {
                let listed = entry.listed();
                let n = listed.looks.len() + listed.screenshots.len();
                if v.shot < n {
                    let art = v.cover(v.found.rows[at], v.shot, cx).ratio(1.6);
                    let change = view.clone();
                    body = body.child(
                        pager("large", t(cx, MEDIA_PICTURES), v.shot, n)
                            .track_focus(&focus)
                            .on_page(move |i, _, cx| {
                                change.update(cx, |v, cx| {
                                    v.shot = i;
                                    cx.notify();
                                })
                            })
                            .child(art),
                    );
                }
            }
            headed(title.clone(), 1280., Some(handle), body, cx).w(width)
        });
        crate::ui::dialog::open(modal, window, cx);
        first.focus(window, cx);
    }

    fn pictures(&self, entry: &Entry, cx: &Context<Self>) -> Option<Div> {
        let tk = tokens(cx);
        let listed = entry.listed();
        let shots = listed.looks.len() + listed.screenshots.len();
        if shots == 0 {
            return None;
        }
        let i = self.found.rows[self.at?];
        let shot = self.shot.min(shots - 1);
        let pages = pager("pictures", t(cx, MEDIA_PICTURES), shot, shots)
            .on_page(cx.processor(|v, at, _, cx| {
                v.shot = at;
                cx.notify();
            }))
            .child(
                card("enlarge", t(cx, MEDIA_PICTURES))
                    .p_0()
                    .w_full()
                    .child(self.cover(i, shot, cx).ratio(1.6).decoration())
                    .on_press(cx.listener(|view, _, w, cx| view.enlarge(w, cx))),
            );
        let mut row = h_flex().items_start().gap(tk.u(4.)).child(v_flex().flex_1().min_w_0().child(pages));
        if !listed.looks.is_empty() {
            let looks = listed
                .looks
                .iter()
                .enumerate()
                .map(|(at, look)| picture_tile_for_look(self.cover(i, at, cx), look.title.clone(), at, self.shot, cx));
            row = row.child(
                access::grouped(count(PLUGINS_LOOKS, listed.looks.len(), cx), cx)
                    .w(tk.px(if self.grid() { 238. } else { 188. }))
                    .children(looks),
            );
        }
        Some(row)
    }

    fn about(&self, entry: &Entry, cx: &Context<Self>) -> Div {
        let (tk, client) = (tokens(cx), self.plugins.read(cx).client());
        let listed = entry.listed();
        let about = &listed.about;
        let release = entry.release(client.here());
        let installed = self.overview.row(&entry.id);
        let withdrawn = installed.filter(|_| matches!(entry.standing, Standing::Withdrawn(_)));
        let size = withdrawn.map(|row| row.plugin.file_bytes).or_else(|| release.package.as_ref().map(|archive| archive.size));
        let size = size.map_or_else(|| t(cx, PLUGINS_NOT_STATED), |size| sized(cx, size));
        let mut stats = h_flex()
            .flex_wrap()
            .pb(tk.u(3.))
            .border_b_1()
            .border_color(tk.color.stroke_1)
            .gap(tk.u(4.5))
            .justify_between()
            .items_start()
            .child(stat(t(cx, PLUGINS_SIZE), hint(size, cx)).small())
            .child(
                stat(
                    t(cx, PLUGINS_LICENSE),
                    hint(about.license.clone().map(SharedString::from).unwrap_or_else(|| t(cx, PLUGINS_NOT_STATED)), cx),
                )
                .small(),
            )
            .child(stat(t(cx, PLUGINS_CAME_FROM), hint(entry.repository().to_owned(), cx)).small());
        if let Some(row) = withdrawn {
            let dates =
                [(PLUGINS_TAB_INSTALLED, row.plugin.installed), (PLUGINS_TURNED_OFF, row.turned_off.as_ref().map_or(0, |off| off.at))];
            for (label, when) in dates {
                if when > 0
                    && let Some(date) = day(cx, when / 1000)
                {
                    stats = stats.child(stat(t(cx, label), hint(date, cx)).small());
                }
            }
        } else if let Some(url) = &about.source {
            let host = url.split('/').nth(2).unwrap_or(url);
            stats = stats.child(stat(t(cx, PLUGINS_SOURCE), outward("source", host.to_owned().into(), url, cx)).small());
        } else {
            stats = stats.child(stat(t(cx, PLUGINS_SOURCE), hint(t(cx, PLUGINS_NOT_STATED), cx)).small());
        }
        if let Some(url) = about.support.first() {
            stats = stats.child(stat(t(cx, PLUGINS_SUPPORT), outward("support", t(cx, PLUGINS_SUPPORT_LINK), url, cx)).small());
        }
        let card = || frame(cx).px(tk.u(3.5)).py(tk.u(3.)).min_w_0().flex_1();
        let current = installed.filter(|_| matches!(entry.standing, Standing::Installed | Standing::Off | Standing::Withdrawn(_)));
        let (approved, parts) = current.map_or((&release.access, &release.adds), |row| (&row.plugin.access, &row.plugin.parts));
        let scope = access::Scope::alone(approved, parts, cx);
        let moves = listed.looks.iter().any(|look| !look.changes.effects.is_empty());
        let adds = access::grouped(t(cx, PLUGINS_ADDS), cx).children(adds::parts(parts, cx)).children(moves.then(|| adds::moving(cx)));
        let grants = access::grouped(t(cx, PLUGINS_CAN), cx).child(scope.lines(cx));
        let panels = h_flex().gap(tk.u(3.)).items_stretch().child(card().child(adds)).child(card().child(grants));
        let mut body = v_flex().gap(tk.u(4.));
        if !entry.elsewhere.is_empty() {
            let source =
                |repo: &str, version: String| h_flex().min_w_0().gap(tk.u(2.)).child(name(repo.to_owned(), cx)).child(hint(version, cx));
            let own = installed.filter(|row| row.from.as_ref().is_some_and(|from| from.address == *entry.from()));
            let primary = own.map_or_else(|| release.version.to_string(), |row| row.plugin.version.clone());
            let here = h_flex()
                .justify_between()
                .child(source(entry.repository(), primary))
                .when(own.is_some_and(|row| row.from.as_ref().is_some_and(|f| f.followed)), |e| {
                    e.child(badge(t(cx, PLUGINS_FOLLOWED), Role::Accent))
                });
            let others = entry.elsewhere.iter().map(|other| {
                h_flex().justify_between().child(source(&other.repository, other.version.to_string())).child(self.offer(
                    &other.address,
                    &other.repository,
                    other.version.to_string(),
                    t(cx, PLUGINS_FOLLOW),
                    cx,
                ))
            });
            let heading = if entry.elsewhere.len() == 1 { PLUGINS_TWO_REPOS } else { PLUGINS_OTHER_REPOS };
            body = body.child(
                access::grouped(t(cx, heading), cx)
                    .child(frame(cx).flex().flex_col().p(tk.u(3.)).gap(tk.u(3.)).child(here).children(others))
                    .when(self.overview.row(&entry.id).is_some(), |e| e.child(hint(t(cx, PLUGINS_OTHER_HINT), cx))),
            );
        }
        body = body.child(stats).child(panels);
        if let Some(article) = &self.documents.readme {
            body = body.child(article.show(client.clone(), self.page_scroll.clone(), cx));
        } else if let Some(f) = &self.documents.failed {
            body = body.child(hint(why(cx, f), cx));
        } else if let Some(summary) = &about.description {
            body = body.child(text(Text::Body, summary.clone(), cx));
        } else {
            body = body.child(empty(Icon::File.path(), t(cx, PLUGINS_NO_README)).text(t(cx, PLUGINS_NO_README_HINT)).mt(tk.u(8.)));
        }
        body
    }

    pub(super) fn page(&self, entry: &Entry, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let pins = super::super::pins::samples(&self.plugins, &entry.id, window, cx);
        let installed = self.overview.row(&entry.id).map(|r| &r.plugin);
        let notice = self.notice(entry, installed, window, cx);
        let tk = tokens(cx);
        let settings = installed.filter(|p| p.enabled && !p.settings.is_empty());
        let mut labels = vec![t(cx, PLUGINS_ABOUT), count(PLUGINS_CHANGES, self.documents.changes.len(), cx)];
        if settings.is_some() {
            labels.push(t(cx, PLUGINS_SETTINGS));
        }
        let at = self.tab.min(labels.len() - 1);
        let tabs = tabs(
            "details",
            entry.listed().name.clone(),
            labels,
            at,
            cx.processor(|v, i, _, cx| {
                v.tab = i;
                cx.notify();
            }),
        );
        let mut body = v_flex()
            .image_cache(gpui_kit::retain_all(("page-pictures", self.found.rows[self.at.unwrap()])))
            .id(("plugin-page", self.found.rows[self.at.unwrap()]))
            .flex_1()
            .min_w_0()
            .min_h_0()
            .overflow_y_scroll()
            .track_scroll(&self.page_scroll)
            .on_key_down(cx.listener(|v, event: &gpui_kit::KeyDownEvent, _, cx| {
                let scroll = &v.page_scroll;
                let step = scroll.bounds().size.height * 0.9;
                let mut offset = scroll.offset();
                match event.keystroke.key.as_str() {
                    "pageup" => offset.y += step,
                    "pagedown" => offset.y -= step,
                    _ => return,
                }
                scroll.set_offset(offset);
                cx.stop_propagation();
                cx.notify();
            }))
            .px(tk.u(if self.grid() { 34.5 } else { 7. }))
            .py(tk.u(5.))
            .gap(tk.u(4.));
        if self.grid() {
            body = body.child(
                h_flex().child(
                    button_with_icon(
                        "themes-back",
                        t(cx, PLUGINS_GRID_BACK),
                        Icon::ChevronLeft.path(),
                        Variant::Ghost,
                        Role::Neutral,
                        Size::Sm,
                        cx,
                    )
                    .track_focus(&self.back)
                    .on_press(cx.listener(|v, _, w, cx| v.back(w, cx))),
                ),
            );
        }
        let body = body.child(self.heading(entry, cx)).children(notice).children(self.pictures(entry, cx)).children(pins).child(tabs);
        match at {
            1 => body.children(self.documents.changes.iter().enumerate().map(|(i, c)| {
                let own = installed.map(|p| later(&c.version, &p.version));
                let title = h_flex()
                    .gap(tk.u(2.))
                    .child(name(c.version.clone(), cx))
                    .when(own == Some(std::cmp::Ordering::Equal), |r| r.child(badge(t(cx, PLUGINS_YOURS), Role::Neutral)))
                    .when(own == Some(std::cmp::Ordering::Greater), |r| r.child(badge(t(cx, PLUGINS_NEW), Role::Accent)))
                    .children(c.date.map(|d| hint(date(d, cx), cx)));
                v_flex().child(title).child(strict_markdown(("changes", i), c.text.clone(), |_| None, cx).on_link_click(|url, _, _, cx| {
                    if url.starts_with("https://") {
                        open_web(url, cx)
                    }
                }))
            })),
            2 if let Some(plugin) = settings => body
                .children(fields::rows(&self.plugins, plugin, window, cx))
                .child(hint(tf(cx, PLUGINS_NOTES, &[("name", Arg::Str(&plugin.name))]), cx)),
            _ => body.child(self.about(entry, cx)),
        }
    }
}

fn outward(id: &'static str, label: SharedString, url: &str, cx: &App) -> Div {
    let mark = icon(Icon::External.path(), 12., tokens(cx).color.accent.ink);
    h_flex().gap(tokens(cx).u(1.)).child(link(id, label, Role::Accent, Size::Sm, url, cx)).child(mark)
}

fn picture_tile_for_look(
    art: tweak_ui::widgets::Picture,
    title: String,
    at: usize,
    current: usize,
    cx: &Context<Browse>,
) -> impl IntoElement + use<> {
    tweak_ui::widgets::card(("look", at), title.clone())
        .selected(at == current)
        .p(tokens(cx).u(1.))
        .child(h_flex().gap(tokens(cx).u(3.)).child(art.ratio(1.6).w(tokens(cx).px(96.)).decoration()).child(name(title, cx)))
        .on_press(cx.listener(move |v, _, _, cx| {
            v.shot = at;
            cx.notify();
        }))
}
