use std::sync::Arc;

use client::discovery::{Listing, State};
use gpui_kit::{
    App, Context, Div, IntoElement, Render, SharedString, Window,
    component::{h_flex, v_flex},
    hash,
    prelude::*,
};
use i18n::Arg;
use tweak_ui::{
    Role, Text, tokens,
    widgets::{Press, Size, StatusCell, Variant, button, button_with_icon, callout, drives, icon, status_strip, text, tile},
};

use super::{Results, destination, now};
use crate::{
    library::import,
    ui::{
        assets::Icon,
        dialog::Kept,
        input::field,
        key, open_web,
        text::{t, tf},
    },
};

pub(super) fn refresh_in(seconds: u64) -> u64 {
    if seconds <= 60 { seconds.max(1) } else { (seconds - 1) % 60 + 1 }
}

pub(super) fn busy(until: u64, cx: &App) -> SharedString {
    let seconds = until.saturating_sub(now());
    if seconds >= 60 {
        return tf(cx, key::DISCOVERY_SITE_WAIT, &[("minutes", Arg::Num(seconds.div_ceil(60) as f64))]);
    }
    let time = journal::local(chrono::Utc::now() + chrono::Duration::seconds(seconds as i64)).format("%H:%M:%S").to_string();
    tf(cx, key::DISCOVERY_SITE_UNTIL, &[("time", Arg::Str(&time))])
}

pub(super) fn external(id: impl Into<gpui_kit::ElementId>, label: SharedString, url: &Arc<str>, cx: &App) -> gpui_kit::Stateful<Div> {
    let url = url.clone();
    button_with_icon(id, label, Icon::External.path(), Variant::Ghost, Role::Neutral, Size::Sm, cx)
        .on_press(move |_, _, cx| open_web(&url, cx))
}

fn status(view: &Results, list: &Listing, cx: &App) -> StatusCell {
    let submitted = view.submitted;
    let name = list.site.host.clone().unwrap_or_else(|| list.site.title.clone());
    let name = SharedString::from(name);
    let found = |key| tf(cx, key, &[("count", Arg::Num(list.count as f64))]);
    let (glyph, role, words) = match &list.state {
        State::Searching if list.more => (Icon::Minus, Role::Neutral, found(key::DISCOVERY_SITE_FOUND)),
        State::Found => (Icon::Check, Role::Success, found(key::DISCOVERY_SITE_FOUND)),
        State::Searching if submitted => {
            let words = if list.count > 0 { found(key::DISCOVERY_PENDING) } else { t(cx, key::DISCOVERY_SITE_SEARCHING) };
            return StatusCell::new(name, words);
        }
        State::Busy(until) => (Icon::Clock, Role::Warning, view.deadlines[until].clone()),
        State::Stopped => (Icon::Minus, Role::Neutral, t(cx, key::DISCOVERY_STOPPED)),
        State::Closed(page) => {
            return StatusCell::new(name, t(cx, key::DISCOVERY_SITE_CLOSED)).glyph(Icon::Lock.path(), Role::Warning).action(external(
                ("browser", hash(&list.site.id)),
                t(cx, key::DISCOVERY_SITE_OPEN),
                page,
                cx,
            ));
        }
        State::Unavailable => (Icon::Warn, Role::Warning, t(cx, key::DISCOVERY_SITE_UNAVAILABLE)),
        State::Empty if submitted => {
            (Icon::Minus, Role::Neutral, t(cx, if list.site.host.is_some() { key::DISCOVERY_SITE_NONE } else { key::DISCOVERY_NO_SITE }))
        }
        _ => (Icon::Minus, Role::Neutral, SharedString::default()),
    };
    StatusCell::new(name, words).glyph(glyph.path(), role)
}

fn shorter(query: &str) -> String {
    let words = query.split_whitespace().collect::<Vec<_>>();
    words[..words.len().min(2).min(words.len().saturating_sub(1))].join(" ")
}

impl Results {
    fn empty(&self, cx: &Context<Self>) -> Div {
        let tk = tokens(cx);
        let short = shorter(&self.query);
        let mut body = v_flex()
            .items_center()
            .justify_center()
            .flex_1()
            .gap(tk.u(3.))
            .child(tile(Role::Neutral, 44., cx).child(icon(Icon::Table.path(), 20., tk.color.text_2)))
            .child(text(Text::Lead, t(cx, key::DISCOVERY_EMPTY), cx).text_center().max_w(tk.px(460.)).text_color(tk.color.text_1));
        let mut actions = h_flex().flex_wrap().justify_center().gap(tk.u(2.));
        if !short.is_empty() {
            let name = [("name", Arg::Str(&short))];
            body = body.child(
                text(Text::Body, tf(cx, key::DISCOVERY_LONG, &name), cx).max_w(tk.px(420.)).text_center().text_color(tk.color.text_2),
            );
            actions =
                actions.child(button("shorter", tf(cx, key::DISCOVERY_SHORT, &name), Variant::Solid, Role::Accent, Size::Md, cx).on_press(
                    cx.listener(move |view, _, window, cx| {
                        view.query = short.clone();
                        view.field.update(cx, |field, cx| field.set_value(short.clone(), window, cx));
                        view.submit(window, cx);
                    }),
                ));
        }
        body.child(
            actions.child(
                button_with_icon(
                    "import",
                    t(cx, key::PAGE_TABLE_IMPORT),
                    Icon::FileImport.path(),
                    Variant::Outline,
                    Role::Neutral,
                    Size::Md,
                    cx,
                )
                .on_press(cx.listener(|view, _, window, cx| {
                    if let Some(source) = destination(view.library.read(cx).import_kinds()).cloned() {
                        view.dialog.close(window, cx);
                        import(&view.library, view.game.as_ref().map(|g| g.0.clone()), source, None, cx);
                    }
                })),
            ),
        )
    }

    fn added(&self, file: &str, cx: &Context<Self>) -> impl IntoElement + use<> {
        let title = tf(cx, key::DISCOVERY_IN_LIBRARY, &[("file", Arg::Str(file))]);
        let note = callout(Role::Accent, title.clone()).glyph(Icon::Check.path()).description(t(cx, key::DISCOVERY_RUNS));
        let use_it = self.game.as_ref().map(|(_, name)| {
            let label = tf(cx, key::DISCOVERY_USE, &[("game", Arg::Str(name))]);
            button("use-added", label, Variant::Solid, Role::Accent, Size::Md, cx)
                .on_press(cx.listener(|view, _, window, cx| view.use_added(window, cx)))
        });
        let keep = button("keep", t(cx, key::DISCOVERY_KEEP), Variant::Ghost, Role::Neutral, Size::Md, cx).on_press(cx.listener(
            |view, _, _, cx| {
                view.receipt = None;
                cx.notify();
            },
        ));
        v_flex()
            .id("finder-receipt")
            .role(gpui_kit::Role::Status)
            .aria_label(title)
            .aria_live(gpui_kit::accesskit::Live::Polite)
            .child(note.actions(use_it.into_iter().chain([keep])))
    }
}

pub(super) fn hint(sites: &[Listing], cx: &App) -> SharedString {
    let mut names = Vec::new();
    let mut count = 0;
    for list in sites.iter().filter(|list| list.site.host.is_some()) {
        count += 1;
        if !names.contains(&list.site.plugin.as_ref()) {
            names.push(list.site.plugin.as_ref());
        }
    }
    tf(cx, key::DISCOVERY_HINT, &[("count", Arg::Num(count as f64)), ("plugin", Arg::Str(&names.join(", ")))])
}

impl Render for Results {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let tk = tokens(cx);
        let sites = self.results.sites();
        let searching = self.busy();
        let len = self.results.rows().len();
        let active = self.focus.as_ref().and_then(|id| self.results.position(id)).unwrap_or(len.saturating_sub(1));
        let weak = cx.weak_entity();
        let query = drives(
            field(&self.field, t(cx, key::DISCOVERY_QUERY), cx).flex_1().h(gpui_kit::px(tk.character.controls[Size::Lg as usize].height)),
            len,
            active,
            None,
            move |at, _, cx| {
                _ = weak.update(cx, |view, cx| {
                    view.focus = view.results.rows().get(at).map(|item| item.id.clone());
                    if let Some(&(line, _)) = view.starts.get(at) {
                        view.scroll.scroll_to_item(line, gpui_kit::ScrollStrategy::Nearest);
                    }
                    cx.notify();
                });
            },
        );
        let search = button(
            "search",
            t(cx, if searching { key::RUN_STOP } else { key::DISCOVERY_SEARCH }),
            Variant::Solid,
            Role::Accent,
            Size::Lg,
            cx,
        )
        .on_press_unless(self.query.trim().is_empty(), cx.listener(|view, _, window, cx| view.submit(window, cx)));
        let body = v_flex()
            .id("finder-drop")
            .on_drop(cx.listener(|view, paths: &gpui_kit::ExternalPaths, window, cx| {
                let Some(source) = crate::drop::table_source(paths.paths(), view.library.read(cx).import_kinds()) else { return };
                view.dialog.close(window, cx);
                view.library
                    .update(cx, |lib, cx| lib.import_files(source, paths.paths().to_vec(), client::library::ImportInto::NoGroup, cx));
                cx.stop_propagation();
            }))
            .min_h_0()
            .flex_1()
            .px(tk.u(5.5))
            .pt(tk.u(4.))
            .gap(tk.u(3.))
            .child(
                v_flex()
                    .gap(tk.u(1.))
                    .child(h_flex().gap(tk.u(2.)).child(query).child(search))
                    .child(text(Text::Hint, self.hint.clone(), cx).text_color(tk.color.text_3)),
            )
            .child(status_strip("sites", t(cx, key::DISCOVERY_COL_SITE), sites.iter().map(|list| status(self, list, cx))))
            .when_some(self.receipt.as_ref(), |body, (file, _)| body.child(self.added(file, cx)))
            .when_some(self.progress.clone(), |body, label| body.child(text(Text::Body, label, cx)))
            .when_some(self.error.clone(), |body, error| body.child(text(Text::Body, error, cx).text_color(tk.color.danger.ink)));
        if self.submitted && self.lines.is_empty() && sites.iter().all(|s| s.state == State::Empty) {
            return body.child(self.empty(cx));
        }
        body.when(!self.lines.is_empty(), |body| body.child(self.list(cx))).when(
            sites.iter().any(|s| matches!(s.state, State::Closed(_))),
            |body| {
                body.child(
                    h_flex()
                        .flex_none()
                        .gap(tk.u(3.))
                        .px(tk.u(3.))
                        .py(tk.u(1.5))
                        .child(icon(Icon::Info.path(), 14., tk.color.text_3))
                        .child(text(Text::Hint, t(cx, key::DISCOVERY_DROPPED), cx).text_color(tk.color.text_2)),
                )
            },
        )
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn a_busy_site_refreshes_when_its_minutes_change_and_at_the_deadline() {
        assert_eq!([300, 245, 61, 60, 12, 0].map(super::refresh_in), [60, 5, 1, 60, 12, 1]);
    }

    #[test]
    fn a_shorter_search_never_sends_a_new_word() {
        assert_eq!(super::shorter("Alan Wake 2 Deluxe Edition"), "Alan Wake");
        assert_eq!(super::shorter("Hades"), "");
    }
}
