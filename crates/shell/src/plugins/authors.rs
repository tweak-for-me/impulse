use std::rc::Rc;

use blocking::unblock;
use client::plugins::{
    Problem,
    draft::{Ended, Watched},
};
use gpui_kit::{
    App, ClipboardItem, Context, Div, SharedString, Window,
    component::{h_flex, v_flex},
    prelude::*,
    uniform_list,
};
use i18n::Arg;
use model::{Mistake, extensions::Level};
use tweak_ui::{
    Role, Text, tokens,
    widgets::{
        Press, Size, Variant, badge, button, button_with_icon, callout, clipped, dialog, dot, eyebrow, frame, hint, icon, name, picture,
        segmented, stat, text,
    },
};

use super::{Origin, PluginsView, access, adds, opened::time, problem, view::Section};
use crate::{
    about::Link,
    settings::{row, row_in_full},
    ui::{
        assets::Icon,
        dialog::card,
        input::choose_folder,
        key::*,
        text::{sized, t, tf},
    },
};

#[derive(Default)]
pub(super) struct DraftView {
    watched: Option<Watched>,
    level: usize,
    lines: Rc<[(SharedString, Role)]>,
}

impl DraftView {
    fn filter(&mut self, cx: &App) {
        let Some(draft) = &self.watched else { return };
        let levels = [PLUGINS_LEVEL_INFO, PLUGINS_LEVEL_WARN, PLUGINS_LEVEL_ERROR].map(|key| t(cx, key));
        self.lines = draft
            .log
            .iter()
            .filter_map(|line| {
                let (at, role) = match line.level {
                    Level::Info => (0, Role::Neutral),
                    Level::Warn => (1, Role::Warning),
                    Level::Error => (2, Role::Danger),
                };
                if self.level != 0 && self.level != at {
                    return None;
                }
                let stamp = format!("{}.{:03}", time(line.at), line.at % 1000);
                Some((format!("{stamp}   {}   {}", levels[at], line.text).into(), role))
            })
            .collect();
    }
}

fn mistakes<'a>(id: &'static str, notes: impl Iterator<Item = &'a Mistake>, folder: &std::path::Path, cx: &App) -> Div {
    let tk = tokens(cx);
    v_flex().gap(tk.u(2.)).children(notes.enumerate().map(|(i, m)| {
        let (location, message) = problem::diagnosis(m, cx);
        let path = folder.to_owned();
        // Never launch a script or follow a filename supplied by a plugin.
        let open = button("open", t(cx, PLUGINS_OPEN_FOLDER), Variant::Ghost, Role::Neutral, Size::Sm, cx)
            .on_press(move |_, _, cx| cx.open_with_system(&path));
        let copy = (!m.stack.is_empty() || !m.around.is_empty()).then(|| {
            let issue = m.clone();
            button_with_icon("copy", t(cx, PLUGINS_COPY), Icon::Copy.path(), Variant::Ghost, Role::Neutral, Size::Sm, cx).on_press(
                move |_, _, cx| {
                    let mut lines = vec![problem::mistake(&issue, cx).to_string()];
                    lines.extend(issue.around.iter().map(|(n, source)| format!("{n}   {source}")));
                    lines.extend(issue.stack.iter().cloned());
                    cx.write_to_clipboard(ClipboardItem::new_string(lines.join("\n")));
                },
            )
        });
        let head = h_flex().gap(tk.u(2.)).child(text(Text::Code, location, cx).flex_1().min_w_0()).children(copy).child(open);
        let mut item = v_flex().gap(tk.u(1.)).child(head).child(text(Text::Hint, message, cx));
        for (n, source) in &m.around {
            let focus = m.at.is_some_and(|(line, _)| line == *n);
            item = item.child(
                text(Text::Code, format!("{n}   {source}"), cx).when(focus, |line| line.text_color(tk.color.tone(Role::Danger).ink)),
            );
        }
        frame(cx).id((id, i)).px(tk.u(3.5)).py(tk.u(3.)).child(item.children(m.stack.iter().map(|s| hint(s.clone(), cx))))
    }))
}

impl PluginsView {
    pub(super) fn read_draft(&mut self, cx: &mut Context<Self>) {
        if !matches!(self.section, Section::Authors) {
            self.draft = DraftView::default();
            return;
        }
        self.draft.watched = self.plugins.read(cx).client().watched();
        self.draft.filter(cx);
        cx.notify();
    }

    fn check_folder(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        choose_folder(window, cx, |v, path, window, cx| {
            let client = v.plugins.read(cx).client().clone();
            cx.spawn_in(window, async move |view, cx| {
                let current = client.here().version.to_string();
                let (result, path) = unblock(move || (client.inspect(&path), path)).await;
                _ = view.update_in(cx, |view, window, cx| {
                    if !matches!(view.section, Section::Authors) {
                        return;
                    }
                    let title = t(cx, PLUGINS_CHECK_FOLDER);
                    let prompt = dialog(title.clone(), move |handle, _, cx| {
                        let body = match &result {
                            Ok(p) => {
                                let sites =
                                    |values: &[String]| if values.is_empty() { t(cx, PLUGINS_NO_HOSTS) } else { values.join(", ").into() };
                                let scope = access::Scope::alone(&p.access, &p.parts, cx);
                                let status = if p.notes.is_empty() {
                                    v_flex().child(callout(Role::Success, t(cx, PLUGINS_OK)).description(p.name.clone()))
                                } else {
                                    mistakes("notes", p.notes.iter(), &path, cx)
                                };
                                status
                                    .gap(tokens(cx).u(2.))
                                    .child(access::grouped(t(cx, PLUGINS_ITEMS), cx).children(adds::parts(&p.parts, cx)))
                                    .child(access::grouped(t(cx, PLUGINS_ACCESS), cx).child(scope.lines(cx)))
                                    .child(row(t(cx, PLUGINS_HOSTS), sites(&p.access.hosts), cx))
                                    .child(row(t(cx, PLUGINS_LINKS), sites(&p.access.links), cx))
                                    .when(scope.sends(), |v| v.child(hint(t(cx, PLUGINS_SANDBOX), cx)))
                            }
                            Err(Problem::Refused(r)) if !r.mistakes.is_empty() => mistakes("errors", r.mistakes.iter(), &path, cx),
                            Err(err) => {
                                let (title, detail) = problem::explain(err, &current, cx);
                                v_flex().child(callout(Role::Danger, title).description(detail))
                            }
                        };
                        card(title.clone(), Some(handle), body, cx).w(tokens(cx).px(560.))
                    });
                    view.dialog = crate::ui::dialog::show(prompt, window, cx);
                });
            })
            .detach();
        });
    }

    fn log(&self, cx: &Context<Self>) -> Div {
        let tk = tokens(cx);
        let lines = self.draft.lines.clone();
        let filter = segmented(
            "log-filter",
            t(cx, PLUGINS_LOG),
            [PLUGINS_LOG_ALL, PLUGINS_LOG_WARNINGS, PLUGINS_LOG_ERRORS].map(|k| t(cx, k)),
            self.draft.level,
            cx.processor(|v, level, _, cx| {
                v.draft.level = level;
                v.draft.filter(cx);
                cx.notify();
            }),
        )
        .size(Size::Sm);
        let copy = button_with_icon("copy-log", t(cx, PLUGINS_COPY), Icon::Copy.path(), Variant::Ghost, Role::Neutral, Size::Sm, cx)
            .on_press_unless(
                lines.is_empty(),
                cx.listener(|v, _, _, cx| {
                    let text = v.draft.lines.iter().map(|(line, _)| line.as_ref()).collect::<Vec<&str>>().join("\n");
                    cx.write_to_clipboard(ClipboardItem::new_string(text));
                }),
            );
        let clear = button("clear-log", t(cx, PLUGINS_LOG_CLEAR), Variant::Ghost, Role::Neutral, Size::Sm, cx)
            .on_press(cx.listener(|v, _, _, cx| v.plugins.read(cx).client().clear_watched_log()));
        let bar = h_flex().flex_wrap().gap(tk.u(2.)).child(eyebrow(t(cx, PLUGINS_LOG), cx).flex_1()).child(filter).child(copy).child(clear);
        let body = v_flex().gap(tk.u(2.)).child(bar);
        if lines.is_empty() {
            return body.child(hint(t(cx, PLUGINS_LOG_EMPTY), cx));
        }
        let height = tk.px(21. * lines.len().min(10) as f32);
        let rows = uniform_list("draft-log", lines.len(), move |range, _, cx| {
            let tk = tokens(cx);
            range
                .map(|i| {
                    let (line, role) = &lines[i];
                    h_flex().h(tk.px(21.)).child(
                        clipped(("line", i), Text::Code, line.clone())
                            .w_full()
                            .when(*role != Role::Neutral, |e| e.text_color(tk.color.tone(*role).ink)),
                    )
                })
                .collect()
        })
        .h(height);
        body.child(frame(cx).p(tk.u(3.)).child(rows))
    }

    fn watching(&self, draft: &Watched, cx: &Context<Self>) -> Div {
        let tk = tokens(cx);
        let owner = self.plugins.read(cx);
        let p = owner.installed(&draft.id);
        let last = draft.reloads.back();
        let ended = draft.ended.is_some();
        let folder = draft.folder.clone();
        let path = folder.to_string_lossy().replace(model::unseen, "");
        let path = if ended { SharedString::from(path) } else { tf(cx, PLUGINS_WATCHING, &[("folder", Arg::Str(&path))]) };
        let title = h_flex()
            .gap(tk.u(2.))
            .child(name(draft.name.clone(), cx))
            .child(hint(draft.version.clone(), cx))
            .child(badge(t(cx, PLUGINS_DRAFT), Role::Accent));
        let lead = v_flex().flex_1().min_w_0().child(title).child(clipped("path", Text::Hint, path).w_full());
        let (status, role) = if let Some((when, _)) = draft.ended.as_ref() {
            (tf(cx, PLUGINS_WATCH_ENDED, &[("time", Arg::Str(&time(*when)))]), Role::Warning)
        } else if let Some(failed) = &draft.failed {
            (tf(cx, PLUGINS_LOAD_FAILED_AT, &[("time", Arg::Str(&time(failed.at)))]), Role::Danger)
        } else if let Some(last) = last {
            (tf(cx, PLUGINS_RELOADED, &[("time", Arg::Str(&time(last.at))), ("ms", Arg::Num(last.took.as_millis() as f64))]), Role::Success)
        } else {
            (SharedString::default(), Role::Neutral)
        };
        let ink = tk.color.tone(role).ink;
        let status = h_flex()
            .gap(tk.u(2.))
            .when_else(
                role == Role::Success,
                |line| line.child(dot(ink, 6., cx)),
                |line| line.child(icon(if ended { Icon::Lock } else { Icon::Warn }.path(), 14., ink)),
            )
            .child(hint(status, cx).text_color(ink));
        let stop =
            button("stop-watch", t(cx, if ended { CLOSE } else { PLUGINS_WATCH_STOP }), Variant::Outline, Role::Neutral, Size::Sm, cx)
                .on_press(cx.listener(move |v, _, _, cx| {
                    v.plugins.update(cx, |p, cx| {
                        if ended {
                            p.plugins.close_watched();
                        } else {
                            p.stop(cx);
                        }
                    })
                }));
        let head = h_flex()
            .gap(tk.u(3.))
            .child(picture(draft.name.clone(), p.and_then(|p| owner.icon(p))).size(32.).decoration())
            .child(lead)
            .child(status)
            .child(stop);
        let mut body = v_flex().gap(tk.u(3.)).py(tk.u(3.)).child(head);
        let part_list = p.map_or(&[][..], |p| p.parts.as_slice());
        let scope = access::Scope::alone(&draft.access, part_list, cx);
        if let Some((_, Ended::Asks { access, parts })) = &draft.ended {
            let again = button("review-watch", t(cx, PLUGINS_RESUME), Variant::Solid, Role::Accent, Size::Md, cx).on_press_unless(
                owner.busy,
                cx.listener(move |v, _, w, cx| v.plugins.update(cx, |p, cx| p.inspect(Origin::Watch, folder.clone(), w, cx))),
            );
            let stay = button("stay", t(cx, PLUGINS_STAY), Variant::Outline, Role::Neutral, Size::Md, cx)
                .on_press(cx.listener(|v, _, _, cx| v.plugins.read(cx).client().close_watched()));
            let more = !access.new.is_empty() || !parts.new.is_empty();
            let stopped = callout(Role::Warning, t(cx, if more { PLUGINS_WATCH_REVIEW } else { PLUGINS_WATCH_CHANGED }))
                .glyph(Icon::Lock.path())
                .when_some(last, |callout, last| callout.description(tf(cx, PLUGINS_WATCH_KEPT, &[("time", Arg::Str(&time(last.at)))])));
            let diff = if more || !access.gone.is_empty() || !parts.gone.is_empty() {
                access::changes(access, parts, false, cx)
            } else {
                v_flex().child(hint(t(cx, PLUGINS_WATCH_ID), cx))
            };
            body = body
                .child(stopped)
                .child(frame(cx).px(tk.u(4.)).py(tk.u(3.)).child(diff))
                .child(h_flex().gap(tk.u(2.)).child(again).child(stay));
        } else if matches!(draft.ended, Some((_, Ended::Failing | Ended::Replaced))) {
            body = body.child(callout(Role::Warning, t(cx, PLUGINS_WATCH_STOPPED)));
        } else if let Some(failed) = &draft.failed {
            let (mut title, mut detail) = problem::explain(&failed.problem, &owner.client().here().version.to_string(), cx);
            if let Problem::Refused(r) = &failed.problem
                && !r.mistakes.is_empty()
            {
                title = tf(cx, PLUGINS_NOT_LOADED, &[("count", Arg::Num(r.mistakes.len() as f64))]);
                if let Some(last) = last {
                    detail = tf(cx, PLUGINS_NOT_LOADED_HINT, &[("time", Arg::Str(&time(last.at)))]);
                }
                body = body.child(callout(Role::Danger, title).glyph(Icon::Warn.path()).description(detail)).child(mistakes(
                    "errors",
                    r.mistakes.iter(),
                    &draft.folder,
                    cx,
                ));
            } else {
                body = body.child(callout(Role::Danger, title).description(detail));
            }
        } else if !ended {
            let slow = draft
                .slowest
                .as_ref()
                .map(|s| {
                    tf(
                        cx,
                        PLUGINS_SLOW,
                        &[
                            ("part", Arg::Str(&s.part)),
                            ("ms", Arg::Num(s.took.as_millis() as f64)),
                            ("max", Arg::Num(s.most.as_millis() as f64)),
                        ],
                    )
                })
                .unwrap_or_default();
            let problems = draft.notes.len() + usize::from(draft.fault.is_some());
            let stats = [
                (PLUGINS_RELOADS, SharedString::from(draft.count.to_string())),
                (PLUGINS_SLOWEST, slow),
                (PLUGINS_SAVED, sized(cx, p.map_or(0, |p| p.storage_bytes))),
                (PLUGINS_PROBLEMS, problems.to_string().into()),
            ];
            body = body.child(h_flex().children(stats.into_iter().map(|(key, value)| stat(t(cx, key), hint(value, cx)).flex_1())));
        }
        body = body.child(mistakes("notes", draft.fault.iter().chain(&draft.notes), &draft.folder, cx)).child(self.log(cx));
        body.when(!ended, |body| {
            body.child(
                h_flex().justify_between().child(eyebrow(t(cx, PLUGINS_WATCH_ACCESS), cx)).child(hint(t(cx, PLUGINS_WATCH_FOOT), cx)),
            )
            .child(scope.grid(cx))
        })
    }

    pub(super) fn authors(&self, cx: &Context<Self>) -> Div {
        if let Some(draft) = &self.draft.watched {
            return self.watching(draft, cx);
        }
        let owner = self.plugins.read(cx);
        let action = |id, key, label, description| {
            let (label, description) = (t(cx, label), t(cx, description));
            let row = row_in_full(label.clone(), description.clone(), cx).min_h(tokens(cx).px(60.));
            let button = if key == PLUGINS_SHOW_HOW {
                button(id, t(cx, key), Variant::Ghost, Role::Neutral, Size::Sm, cx)
            } else {
                let glyph = if key == PLUGINS_FOLDER { Icon::Folder } else { Icon::External };
                button_with_icon(id, t(cx, key), glyph.path(), Variant::Outline, Role::Neutral, Size::Sm, cx)
            };
            (row, button.aria_label(label).aria_description(description))
        };
        let (watch, start) = action("watch", PLUGINS_FOLDER, PLUGINS_WATCH, PLUGINS_DRAFT_HINT);
        let (check, inspect) = action("check", PLUGINS_FOLDER, PLUGINS_CHECK_FOLDER, PLUGINS_CHECK_HINT);
        let (guide, open) = action("guide", PLUGINS_OPEN, PLUGINS_GUIDE, PLUGINS_GUIDE_HINT);
        let (publish, show) = action("publish", PLUGINS_SHOW_HOW, PLUGINS_PUBLISH, PLUGINS_PUBLISH_HINT);
        let start = start.on_press_unless(
            owner.busy || owner.client().safe_mode(),
            cx.listener(|v, _, w, cx| v.plugins.update(cx, |p, cx| p.pick(Origin::Watch, w, cx))),
        );
        v_flex()
            .child(watch.child(start))
            .child(check.child(inspect.on_press(cx.listener(|v, _, w, cx| v.check_folder(w, cx)))))
            .child(guide.child(open.on_press(|_, _, cx| Link::PluginGuide.open(cx))))
            .child(publish.child(show.on_press(|_, _, cx| Link::PluginIndex.open(cx))))
    }
}
