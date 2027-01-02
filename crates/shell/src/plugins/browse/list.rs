use std::{cell::OnceCell, ops::Range};

use blocking::unblock;
use client::plugins::{Entry, Repository, Standing};
use gpui_kit::{
    App, Context, Div, ImageSource, IntoElement, SharedString,
    component::{h_flex, v_flex},
    div,
    prelude::*,
    size,
};
use i18n::{Arg, Key};
use model::market::{Kind, Listed, System};
use tweak_ui::{
    Role, Text, tokens,
    widgets::{
        Dropdown, MenuEvent, Picture, PictureTile, Press, Size, TextField, Tiles, Variant, badge, button, chip, chip_row, empty, eyebrow,
        hint, icon, long_list, media_row, media_row_skeleton, picture, picture_tile, progress_ring, quiet_select, styled,
    },
};

use super::{super::adds::kind, Browse, Menu};
use crate::ui::{
    assets::Icon,
    dialog::Kept,
    input::{clear_filter, field, slash},
    key::*,
    select::select_face,
    text::{lately_said, t, tf, unfolded},
};

pub(super) fn count(key: Key, n: usize, cx: &App) -> SharedString {
    tf(cx, key, &[("count", Arg::Num(n as f64))])
}

pub(super) type Matches = [Option<Range<usize>>; 3];

fn matched(line: &str, query: &str) -> Option<Range<usize>> {
    let lower = line.to_lowercase();
    let folded = query.split_whitespace().find_map(|term| lower.find(term).map(|at| at..at + term.len()))?;
    unfolded(line, folded)
}

pub(super) struct Summary {
    covers: Vec<OnceCell<ImageSource>>,
    name: SharedString,
    spoken: SharedString,
    description: SharedString,
    meta: SharedString,
    status: Option<(SharedString, Role)>,
}
impl Summary {
    pub fn new(entry: &Entry, cx: &App) -> Self {
        let listed = entry.listed();
        let mut meta = Vec::new();
        meta.push(listed.about.author.clone().map(SharedString::from).unwrap_or_else(|| t(cx, PLUGINS_NO_AUTHOR)));
        if let Some(k) = entry.kinds.first() {
            meta.push(t(cx, kind(*k)));
        }
        let status = match &entry.standing {
            Standing::New => None,
            Standing::Installed => Some((t(cx, PLUGINS_TAB_INSTALLED), Role::Neutral)),
            Standing::Off => Some((t(cx, OFF), Role::Neutral)),
            Standing::Update(_) => Some((t(cx, PLUGINS_UPDATE), Role::Accent)),
            Standing::NeedsNewer { needs, .. } => {
                Some((tf(cx, PLUGINS_NEEDS, &[("version", Arg::Str(&needs.to_string()))]), Role::Warning))
            }
            Standing::NotHere(systems) => {
                Some((t(cx, if systems.contains(&System::Windows) { PLUGINS_NOT_LINUX } else { PLUGINS_NOT_WINDOWS }), Role::Neutral))
            }
            Standing::Withdrawn(_) => Some((t(cx, PLUGINS_WITHDRAWN_LABEL), Role::Danger)),
        };
        let description = listed.about.description.clone().map(SharedString::from).unwrap_or_else(|| t(cx, PLUGINS_NO_DESCRIPTION));
        let meta: SharedString = meta.iter().map(|s| s.as_ref()).collect::<Vec<&str>>().join(" · ").into();
        let spoken = [Some(description.as_ref()), Some(meta.as_ref()), status.as_ref().map(|(s, _)| s.as_ref())]
            .into_iter()
            .flatten()
            .collect::<Vec<_>>()
            .join(". ")
            .into();
        Self {
            covers: (0..listed.looks.len()).map(|_| Default::default()).collect(),
            name: listed.name.clone().into(),
            description,
            meta,
            spoken,
            status,
        }
    }

    fn badge(&self, standing: &Standing) -> Option<tweak_ui::widgets::Badge> {
        let (label, role) = self.status.as_ref()?;
        let mark = badge(label.clone(), *role);
        Some(match standing {
            Standing::Installed => mark.glyph(Icon::Check.path()),
            Standing::Update(_) => mark.glyph(Icon::Download.path()),
            Standing::NeedsNewer { .. } => mark.glyph(Icon::Lock.path()),
            Standing::Withdrawn(_) => mark.glyph(Icon::Warn.path()),
            _ => mark.outline(None),
        })
    }
}

pub(super) fn repository(repo: &Repository) -> SharedString {
    repo.name.as_deref().unwrap_or_else(|| repo.address.url()).to_owned().into()
}

impl Browse {
    pub(super) fn art(&self, listed: &Listed, url: Option<&str>, cx: &App) -> Picture {
        let source =
            url.and_then(|url| self.plugins.read(cx).client().picture(listed, url)).map(|s| ImageSource::from(SharedString::from(s)));
        picture(listed.name.clone(), source)
    }
    fn summary(&self, i: usize, cx: &App) -> &Summary {
        self.rows[i].get_or_init(|| Summary::new(&self.catalog.as_ref().unwrap().entries()[i], cx))
    }
    pub(super) fn cover(&self, i: usize, at: usize, cx: &App) -> Picture {
        let listed = self.catalog.as_ref().unwrap().entries()[i].listed();
        if let Some(look) = listed.looks.get(at) {
            if let Some(url) = look.picture.as_deref() {
                return self.art(listed, Some(url), cx);
            }
            let art = self.summary(i, cx).covers[at].get_or_init(|| super::super::miniature(&look.patch));
            return picture(look.title.clone(), Some(art.clone()));
        }
        self.art(listed, listed.screenshots.get(at - listed.looks.len()).map(String::as_str), cx)
    }
    pub(super) fn filters(&self, cx: &Context<Self>) -> Div {
        let tk = tokens(cx);
        let options = std::iter::once(None)
            .chain(Kind::ALL.into_iter().map(Some))
            .map(|k| (t(cx, k.map_or(PLUGINS_KIND_ALL, kind)), k == self.search.kind));
        let chips = chip_row(
            "types",
            t(cx, PLUGINS_BROWSE),
            options,
            |n, cx| count(PLUGINS_KIND_MORE, n, cx),
            cx.processor(|v, i: usize, _, cx| {
                v.search.kind = i.checked_sub(1).map(|j| Kind::ALL[j]);
                v.tile_open = false;
                v.filter(cx);
            }),
        )
        .flex_1()
        .min_w_0();
        let repos = self.overview.repositories.iter().filter(|r| r.on);
        let selected = repos.clone().position(|r| Some(&r.address) == self.search.repository.as_ref()).map_or(0, |at| at + 1);
        let labels = std::iter::once(t(cx, PLUGINS_REPO_ALL)).chain(repos.map(repository));
        let repo = Dropdown::new(
            |s| {
                styled(select_face("repository", s.clone(), cx), Text::Hint, tk)
                    .aria_description(s)
                    .max_w(tk.px(250.))
                    .h(tk.px(tk.character.controls[Size::Sm as usize].height))
            },
            t(cx, PLUGINS_TAB_REPOS),
            labels,
            selected,
            cx.processor(|v, event, _, cx| v.picked(Menu::Repository, event, cx)),
        )
        .open(self.menu == Some(Menu::Repository))
        .width(tk.px(250.));
        let works = chip("works", t(cx, PLUGINS_WORKS_HERE), self.search.works.then(|| Icon::Check.path()), self.search.works, cx)
            .on_press(cx.listener(|v, _, _, cx| {
                v.search.works = !v.search.works;
                v.tile_open = false;
                v.filter(cx);
            }));
        h_flex()
            .px(tk.u(3.))
            .py(tk.u(2.25))
            .gap(tk.u(1.5))
            .border_b_1()
            .border_color(tk.color.stroke_1)
            .flex_none()
            .child(chips)
            .child(repo)
            .child(works)
    }

    fn picked(&mut self, menu: Menu, event: MenuEvent, cx: &mut Context<Self>) {
        self.menu = matches!(event, MenuEvent::Open(true)).then_some(menu);
        if let MenuEvent::Pick(at) = event {
            match menu {
                Menu::Repository => {
                    self.search.repository =
                        at.checked_sub(1).and_then(|i| self.overview.repositories.iter().filter(|r| r.on).nth(i)).map(|r| r.address.clone())
                }
                Menu::Sort => self.search.newest = at == 1,
            }
            self.tile_open = false;
            self.filter(cx);
        }
        cx.notify();
    }
    pub(super) fn field(&self, cx: &Context<Self>) -> TextField {
        let field = field(&self.input, t(cx, PLUGINS_SEARCH), cx)
            .leading(slash(cx))
            .when(!self.search.text.is_empty(), |f| f.trailing(clear_filter("clear", &self.input, cx)));
        tweak_ui::widgets::drives(
            field,
            self.found.rows.len(),
            self.at.unwrap_or_default(),
            None,
            cx.processor(|v, at, _, cx| {
                v.select(at, cx);
                v.scroll.scroll_to_item(at, gpui_kit::ScrollStrategy::Nearest);
            }),
        )
    }
    pub(super) fn count(&self, cx: &Context<Self>) -> Div {
        let n = self.found.rows.len();
        let caption = if self.loading && self.rows.is_empty() {
            tf(cx, PLUGINS_READING, &[("name", Arg::Str(&t(cx, PLUGINS_OWN)))])
        } else if !self.search.text.is_empty() {
            tf(cx, PLUGINS_COUNT_OF, &[("shown", Arg::Num(n as f64)), ("count", Arg::Num(self.found.total as f64))])
        } else {
            count(if self.grid() { PLUGINS_COUNT_THEMES } else { PLUGINS_COUNT }, n, cx)
        };
        let labels = [t(cx, PLUGINS_SORT_NAME), t(cx, PLUGINS_SORT_NEW)];
        let sort = Dropdown::new(
            |s| quiet_select("sort", s.clone(), cx).aria_description(s),
            labels[usize::from(self.search.newest)].clone(),
            labels,
            usize::from(self.search.newest),
            cx.processor(|v, event, _, cx| v.picked(Menu::Sort, event, cx)),
        )
        .open(self.menu == Some(Menu::Sort));
        h_flex().justify_between().child(eyebrow(caption, cx)).child(sort)
    }
    pub(super) fn retry(&self, cx: &Context<Self>) -> impl IntoElement + use<> {
        let client = self.plugins.read(cx).client().clone();
        button("retry-repos", t(cx, PLUGINS_TRY_AGAIN), Variant::Link, Role::Accent, Size::Sm, cx).on_press(move |_, _, _| {
            let client = client.clone();
            unblock(move || client.check()).detach();
        })
    }
    pub(super) fn offline(&self) -> bool {
        if self.direct.is_some() {
            return false;
        }
        let mut repos = self.overview.repositories.iter().filter(|r| r.on).peekable();
        repos.peek().is_some() && repos.all(|r| r.contact.silent.is_some())
    }
    fn status(&self, cx: &Context<Self>) -> Option<Div> {
        let mut repos = self.overview.repositories.iter().filter(|r| r.on);
        let skipped: usize = repos.clone().map(|r| r.skipped.len()).sum();
        let silent = repos.find(|r| r.contact.silent.is_some());
        if skipped == 0 && silent.is_none() {
            return None;
        }
        let offline = self.offline();
        let mut labels = v_flex().flex_1().min_w_0();
        if let Some(repo) = silent {
            let when = repo.contact.read.and_then(|at| lately_said(cx, at / 1000));
            let label = match (when, offline) {
                (Some(when), true) => tf(cx, PLUGINS_OFFLINE_COPY, &[("when", Arg::Str(&when))]),
                (Some(when), false) => tf(cx, PLUGINS_REPO_STALE, &[("when", Arg::Str(&when)), ("name", Arg::Str(&repository(repo)))]),
                (None, _) => tf(cx, PLUGINS_AWAY, &[("host", Arg::Str(repo.address.host()))]),
            };
            labels = labels.child(hint(label, cx));
        }
        if skipped > 0 {
            labels = labels.child(hint(count(PLUGINS_REPO_SKIPPED, skipped, cx), cx));
        }
        let tk = tokens(cx);
        let glyph = if offline { Icon::CloudOff } else { Icon::Warn };
        let status = h_flex().gap(tk.u(2.)).child(icon(glyph.path(), 14., tk.color.warning.ink)).child(labels);
        if offline && skipped == 0 {
            return Some(status.child(self.retry(cx)));
        }
        let details = button("repo-details", t(cx, PLUGINS_DETAILS), Variant::Link, Role::Accent, Size::Sm, cx).on_press(cx.listener(
            |v, _, w, cx| {
                v.dialog.close(w, cx);
                v.plugins.update(cx, |_, cx| cx.emit(super::super::Request::Repositories));
            },
        ));
        Some(status.child(details).when(offline, |row| row.child(self.retry(cx))))
    }
    pub(super) fn rail(&self, cx: &Context<Self>) -> Div {
        let tk = tokens(cx);
        let mut rail = v_flex().w(tk.px(340.)).flex_none().min_h_0().border_r_1().border_color(tk.color.stroke_1).child(
            v_flex()
                .px(tk.u(3.))
                .pt(tk.u(3.))
                .pb(tk.u(1.5))
                .gap(tk.u(1.5))
                .child(self.field(cx))
                .child(self.count(cx))
                .children(self.status(cx)),
        );
        if self.loading && self.rows.is_empty() {
            return rail.overflow_hidden().children((0..9).map(|i| media_row_skeleton(i, cx)));
        }
        let list = long_list(
            div().id("catalog").flex_1().min_h_0().mx(tk.u(1.5)),
            t(cx, PLUGINS_BROWSE),
            self.found.rows.len(),
            self.at,
            &self.scroll,
            cx.processor(|v, range: std::ops::Range<usize>, _, cx| {
                range
                    .filter_map(|at| {
                        let &i = v.found.rows.get(at)?;
                        let entry = &v.catalog.as_ref()?.entries()[i];
                        let listed = entry.listed();
                        let data = v.summary(i, cx);
                        let mark = v.art(listed, listed.about.icon.as_deref(), cx).dimmed(matches!(entry.standing, Standing::Withdrawn(_)));
                        let mut row = media_row(("plugin", i), mark, data.name.clone(), data.description.clone(), data.meta.clone())
                            .aria_description(data.spoken.clone())
                            .selected(v.at == Some(at));
                        if !v.query.is_empty() {
                            let hits = v.matches[at]
                                .get_or_init(|| [&data.name, &data.description, &data.meta].map(|line| matched(line, &v.query)));
                            row = row.highlights(hits.clone());
                        }
                        if let Some(d) = v.transfer.as_ref().filter(|d| d.id == entry.id) {
                            let label = d.label(cx);
                            let meter = progress_ring(("progress", i), label.clone(), d.fraction().unwrap_or_default(), 14., cx);
                            row = row.trailing(h_flex().gap(tokens(cx).u(1.)).child(meter).child(hint(label, cx)));
                        } else if let Some(mark) = data.badge(&entry.standing) {
                            row = row.trailing(mark);
                        }
                        Some(row)
                    })
                    .collect()
            }),
        )
        .on_pick(cx.processor(|v, at, _, cx| v.select(at, cx)));
        rail = rail.child(list);
        rail
    }
    pub(super) fn tiles(&self, cx: &Context<Self>) -> Tiles {
        let tk = tokens(cx);

        Tiles::grid(
            "themes",
            size(tk.px(265.), tk.px(165.625)),
            tk.u(3.),
            self.found.rows.len(),
            cx.processor(move |v, at: usize, _, cx| {
                let i = v.found.rows[at];
                let entry = &v.catalog.as_ref().unwrap().entries()[i];
                let listed = entry.listed();
                let mark = v.cover(i, 0, cx).ratio(1.6);
                let id = entry.id.clone();
                picture_tile(("theme", i), mark, v.summary(i, cx).name.clone())
                    .aria_description(v.summary(i, cx).spoken.clone())
                    .selected(v.at == Some(at) && !v.search.text.is_empty())
                    .when_some(listed.about.author.as_ref(), |tile, author| tile.aside(author.clone()))
                    .when_some(
                        v.summary(i, cx).badge(&entry.standing).or_else(|| {
                            (listed.looks.len() > 1).then(|| badge(count(PLUGINS_LOOKS_SHORT, listed.looks.len(), cx), Role::Neutral))
                        }),
                        |tile, mark| tile.trailing(mark),
                    )
                    .on_press(cx.listener(move |v, _, w, cx| {
                        if let Some(at) = v.found.rows.iter().position(|&i| v.catalog.as_ref().is_some_and(|cat| cat.entries()[i].id == id))
                        {
                            v.show_theme(at, w, cx);
                        }
                    }))
            }),
        )
        .foot(PictureTile::foot(false, cx))
        .current(self.at)
        .flex_1()
        .min_h_0()
    }
    pub(super) fn empty(&self, cx: &Context<Self>) -> Div {
        let wrap = v_flex().flex_1().items_center().justify_center().min_w_0().p(tokens(cx).u(5.));
        let body = if self.missing {
            empty(Icon::File.path(), t(cx, PLUGINS_PAGE_MISSING))
        } else if self.loading && self.rows.is_empty() {
            let dialog = self.dialog.clone();
            empty(Icon::Download.path(), t(cx, PLUGINS_LOOKING))
                .text(tf(cx, PLUGINS_LOOKING_HINT, &[("host", Arg::Str(client::plugins::Address::official().host()))]))
                .action(
                    button("cancel", t(cx, CANCEL), Variant::Outline, Role::Neutral, Size::Sm, cx)
                        .on_press(move |_, w, cx| dialog.close(w, cx)),
                )
        } else if self.rows.is_empty() {
            empty(Icon::CloudOff.path(), t(cx, if self.offline() { PLUGINS_NOTHING_READ } else { PLUGINS_EMPTY_CATALOG }))
                .action(self.retry(cx))
        } else {
            let title = if self.search.text.is_empty() {
                t(cx, PLUGINS_NONE_HERE)
            } else {
                tf(cx, PLUGINS_NONE_MATCH, &[("query", Arg::Str(&self.search.text))])
            };
            empty(Icon::Filter.path(), title)
                .text(count(PLUGINS_NONE_MATCH_HINT, self.catalog.as_ref().map_or(0, |c| c.repositories), cx))
                .action(button("clear-all", t(cx, PLUGINS_CLEAR_SEARCH), Variant::Solid, Role::Accent, Size::Md, cx).on_press(cx.listener(
                    |v, _, window, cx| {
                        v.search = Default::default();
                        v.input.update(cx, |f, cx| {
                            f.set_value("", window, cx);
                            f.focus(window, cx);
                        });
                        v.filter(cx);
                    },
                )))
        };
        wrap.child(body.when(!self.loading, |e| {
            e.action(
                button("add-link", t(cx, PLUGINS_BY_LINK), Variant::Outline, Role::Neutral, Size::Md, cx)
                    .on_press(cx.listener(|v, _, w, cx| v.plugins.update(cx, |p, cx| p.add(w, cx)))),
            )
        }))
    }
}

#[cfg(test)]
mod tests {
    use super::matched;

    #[test]
    fn matches_use_the_displayed_bytes_even_after_expanding_case_changes() {
        for (line, terms, expect) in [
            ("Boss timers", "boss timers", "Boss"),
            ("İstanbul timer", "fast timer", "timer"),
            ("İstanbul", "i", "İ"),
            ("枚数", "数", "数"),
        ] {
            assert_eq!(&line[matched(line, terms).unwrap()], expect);
        }
        assert_eq!(matched("Boss timers", "  "), None);
    }
}
