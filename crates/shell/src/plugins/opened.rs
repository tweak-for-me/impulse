use client::plugins::Row;
use gpui_kit::{
    App, ClipboardItem, Context, Div, SharedString, Window,
    component::{h_flex, v_flex},
    prelude::*,
};
use i18n::Arg;
use model::{
    Installed, SourceId,
    extensions::{FAULTS, Slot},
    market::{About, Part},
};
use tweak_ui::{
    Role, Text, tokens,
    widgets::{
        Item, Menu, Press, Size, Variant, WithTip, badge, button, callout, checkbox, dialog, eyebrow, frame, hint, icon, icon_button,
        picture, text, tip,
    },
};

use super::{
    Plugins, PluginsView, Request, access, adds, fields,
    view::{Section, numbered},
};
use crate::{
    settings::{row, row_with},
    ui::{
        assets::Icon,
        dialog::{card, link},
        key::*,
        text::{day, lately_said, sized, t, tf},
    },
};

pub(super) const TARGET: tweak_ui::widgets::Anchor = tweak_ui::widgets::Anchor::new("plugin-target");
pub(super) const APPROVED: &str = "/access";

/// Who made it, which leads to their page when they have one.
pub(super) fn author(about: &About, cx: &App) -> gpui_kit::AnyElement {
    let (name, by) = match &about.author {
        Some(name) => (name.clone().into(), tf(cx, PLUGINS_BY, &[("author", Arg::Str(name))])),
        None => (t(cx, PLUGINS_NO_AUTHOR), t(cx, PLUGINS_NO_AUTHOR)),
    };
    let (Some(url), Some((before, after))) = (&about.author_url, by.split_once(name.as_str())) else {
        return hint(by, cx).into_any_element();
    };
    let around = |words: &str| Some(words.trim()).filter(|words| !words.is_empty()).map(|words| hint(words.to_owned(), cx));
    h_flex()
        .gap(tokens(cx).u(1.))
        .children(around(before))
        .child(link("author", name.clone(), Role::Accent, Size::Sm, url, cx))
        .children(around(after))
        .into_any_element()
}

/// Its repository, the day it was installed and when that repository last answered.
fn came_from(row: &Row, cx: &App) -> SharedString {
    let from = row.from.as_ref().map_or_else(|| t(cx, PLUGINS_LOCAL), |from| from.name.clone().into());
    let Some(installed) = day(cx, row.plugin.installed / 1000).filter(|_| row.plugin.installed > 0) else { return from };
    let read = row.from.as_ref().and_then(|from| lately_said(cx, from.contact.read? / 1000));
    let (from, installed) = (("from", Arg::Str(&from)), ("installed", Arg::Str(&installed)));
    match read {
        Some(read) => tf(cx, PLUGINS_FROM_CHECKED, &[from, installed, ("checked", Arg::Str(&read))]),
        None => tf(cx, PLUGINS_FROM_INSTALLED, &[from, installed]),
    }
}

fn marked(row: Div, at: bool) -> gpui_kit::AnyElement {
    if at { tweak_ui::widgets::anchor(TARGET, row).into_any_element() } else { row.into_any_element() }
}

pub(super) fn time(ms: u64) -> String {
    chrono::DateTime::from_timestamp_millis(ms as i64).map(|dt| journal::local(dt).format("%H:%M:%S").to_string()).unwrap_or_default()
}

impl Plugins {
    pub(super) fn ask_remove(&mut self, id: &SourceId, window: &mut Window, cx: &mut Context<Self>) {
        let Some(p) = self.installed(id) else { return };
        let title = tf(cx, PLUGINS_REMOVE_TITLE, &[("name", Arg::Str(&p.name))]);
        let body = tf(cx, PLUGINS_REMOVE_BODY, &[("size", Arg::Str(&sized(cx, p.file_bytes)))]);
        let detail = tf(cx, PLUGINS_REMOVE_KEEP_HINT, &[("size", Arg::Str(&sized(cx, p.storage_bytes)))]);
        let owner = cx.entity();
        let id = id.clone();
        let digest = p.digest.clone();
        let keep = cx.new(|_| true);
        let prompt = dialog(title.clone(), move |handle, _, cx| {
            let (cancel, yes, owner, id) = (handle.clone(), handle.clone(), owner.clone(), id.clone());
            let keep = keep.clone();
            let value = *keep.read(cx);
            let save = checkbox("keep", t(cx, PLUGINS_REMOVE_KEEP), value, cx).labelled().on_press(move |_, _, cx| {
                keep.update(cx, |keep, cx| {
                    *keep = !*keep;
                    cx.notify();
                })
            });
            let offered = frame(cx).flex().flex_col().gap(tokens(cx).u(1.)).p(tokens(cx).u(3.)).child(save).child(hint(detail.clone(), cx));
            let disabled = owner.read(cx).busy || owner.read(cx).installed(&id).is_none_or(|p| p.digest != digest);
            let no = button("cancel-remove", t(cx, CANCEL), Variant::Outline, Role::Neutral, Size::Md, cx)
                .on_press(move |_, w, cx| cancel.close(w, cx));
            let remove = button("confirm-remove", t(cx, PLUGINS_REMOVE), Variant::Solid, Role::Danger, Size::Md, cx).on_press_unless(
                disabled,
                move |_, w, cx| {
                    if !yes.is_top(cx) {
                        return;
                    }
                    yes.close(w, cx);
                    owner.update(cx, |p, cx| p.remove(id.clone(), value, cx));
                },
            );
            card(title.clone(), None, text(Text::Body, body.clone(), cx), cx).w(tokens(cx).px(480.)).child(offered).actions([no, remove])
        });
        self.approval = crate::ui::dialog::open(prompt, window, cx);
    }
}

impl PluginsView {
    pub(super) fn report(&self, id: &SourceId, cx: &mut App) {
        let owner = self.plugins.read(cx);
        let Some(plugin) = owner.installed(id) else { return };
        let text = owner.client().report(plugin);
        cx.write_to_clipboard(ClipboardItem::new_string(text));
    }
    fn header(&self, row: &Row, cx: &Context<Self>) -> Div {
        let p = &row.plugin;
        let tk = tokens(cx);
        let (id, remove, report, folder) = (p.id.clone(), p.id.clone(), p.id.clone(), p.folder.clone());
        let view = cx.weak_entity();
        let menu = Menu::new(
            t(cx, PLUGINS_MORE_MENU),
            |_, cx| icon_button("plugin-more", t(cx, PLUGINS_MORE_MENU), icon(Icon::More.path(), 16., tokens(cx).color.text_2), 26., cx),
            move |cx| {
                [
                    Item::new(t(cx, PLUGINS_OPEN_FOLDER)).on_pick(move |_, cx| cx.open_with_system(&folder)),
                    Item::new(t(cx, PLUGINS_REPORT)).on_pick_in(&view, move |v, _, cx| v.report(&report, cx)),
                    Item::new(t(cx, PLUGINS_REMOVE))
                        .on_pick_in(&view, move |v, w, cx| v.plugins.update(cx, |p, cx| p.ask_remove(&remove, w, cx))),
                ]
            },
        );
        let page = button("its-page", t(cx, PLUGINS_PAGE), Variant::Ghost, Role::Neutral, Size::Sm, cx)
            .on_press(cx.listener(move |v, _, _, cx| v.plugins.update(cx, |_, cx| cx.emit(Request::Browse(None, Some(id.clone()))))));
        h_flex()
            .gap(tk.u(3.))
            .child(picture(p.name.clone(), self.plugins.read(cx).icon(p)).decoration())
            .child(
                v_flex()
                    .gap(tk.u(1.))
                    .flex_1()
                    .min_w_0()
                    .child(text(Text::Lead, p.name.clone(), cx))
                    .child(h_flex().gap(tk.u(1.5)).child(hint(p.version.clone(), cx)).child(author(&p.about, cx))),
            )
            .when(row.from.is_some() || !row.elsewhere.is_empty(), |head| head.child(page))
            .child(self.toggle(p, cx))
            .child(menu)
    }

    fn notices(&self, row: &Row, cx: &Context<Self>) -> Div {
        let p = &row.plugin;
        let tk = tokens(cx);
        let owner = self.plugins.read(cx);
        let health = owner.client().health(&p.id);
        let mut body = v_flex().gap(tk.u(2.));
        let id = p.id.clone();
        if !self.changed.is_empty() {
            let files = self.changed.join(", ");
            let files = if p.files.is_empty() {
                files
            } else {
                let detail = tf(
                    cx,
                    PLUGINS_CHANGED_DETAIL,
                    &[("count", Arg::Num(self.changed.len() as f64)), ("total", Arg::Num(p.files.len() as f64))],
                );
                format!("{detail} {files}")
            };
            let folder = p.folder.clone();
            let mut actions = vec![];
            let notice = callout(Role::Warning, t(cx, PLUGINS_CHANGED)).glyph(Icon::Warn.path()).description(files);
            if row.from.is_some() {
                actions.push(
                    button(
                        "reinstall",
                        tf(cx, PLUGINS_REINSTALL, &[("version", Arg::Str(&p.version))]),
                        Variant::Solid,
                        Role::Accent,
                        Size::Sm,
                        cx,
                    )
                    .on_press(cx.listener(move |v, _, w, cx| v.review(id.clone(), true, w, cx))),
                );
            }
            actions.push(
                button("changed-folder", t(cx, PLUGINS_OPEN_FOLDER), Variant::Outline, Role::Neutral, Size::Sm, cx)
                    .on_press(move |_, _, cx| cx.open_with_system(&folder)),
            );
            let id = p.id.clone();
            actions.push(button("draft", t(cx, PLUGINS_MY_DRAFT), Variant::Ghost, Role::Neutral, Size::Sm, cx).on_press(cx.listener(
                move |_, _, w, cx| {
                    let id = id.clone();
                    crate::ui::input::choose_folder(w, cx, move |v, path, _, cx| {
                        v.plugins.update(cx, |p, cx| {
                            if let Some(plugin) = p.installed(&id).cloned() {
                                p.run(move |client| client.copy_to_draft(&plugin, &path), cx);
                            }
                        })
                    });
                },
            )));
            body = body.child(notice.actions(actions));
        } else if owner.client().suspended().and_then(|s| s.plugin).as_ref() == Some(&p.id) {
            body = body.child(callout(Role::Warning, t(cx, PLUGINS_WAS_STARTING)).description(tf(
                cx,
                PLUGINS_SAFE_HINT,
                &[("name", Arg::Str(&p.name))],
            )));
        } else if health.stopped.is_some() {
            let report = id.clone();
            let title = tf(cx, PLUGINS_STOPPED_TITLE, &[("count", Arg::Num(FAULTS.into()))]);
            let restart = button("restart", t(cx, PLUGINS_TURN_ON_AGAIN), Variant::Solid, Role::Accent, Size::Sm, cx).on_press_unless(
                owner.busy,
                cx.listener(move |v, _, _, cx| v.plugins.update(cx, |owner, cx| owner.set_enabled(id.clone(), true, cx))),
            );
            let copy = button("report", t(cx, PLUGINS_REPORT), Variant::Outline, Role::Neutral, Size::Sm, cx)
                .on_press(cx.listener(move |v, _, _, cx| v.report(&report, cx)));
            body = body.child(callout(Role::Danger, title).glyph(Icon::Warn.path()).actions([restart, copy]));
            if let Some(url) = p.about.author_url.as_ref().or(p.about.source.as_ref()) {
                body = body.child(h_flex().child(link("author", t(cx, PLUGINS_WRITE_AUTHOR), Role::Accent, Size::Sm, url, cx)));
            }
        } else if let Some(issue) = &p.failure {
            let mut notice = callout(Role::Danger, super::problem::unopened(issue, !health.faults.is_empty(), cx));
            if issue.kind == model::FailureKind::Unsupported {
                let browse = button("upgrade", t(cx, PLUGINS_BROWSE), Variant::Solid, Role::Accent, Size::Sm, cx).on_press(
                    cx.listener(move |v, _, _, cx| v.plugins.update(cx, |_, cx| cx.emit(Request::Browse(None, Some(id.clone()))))),
                );
                notice = notice.description(t(cx, PLUGINS_UPGRADE_HINT)).actions([browse]);
            }
            body = body.child(notice);
        }
        if let Some(w) = &row.withdrawn {
            let detail = if row.turned_off.is_some() { super::problem::turned_off(&w.reason, cx) } else { w.reason.clone().into() };
            body = body.child(callout(Role::Danger, t(cx, PLUGINS_WITHDRAWN_LABEL)).description(detail));
        }
        if let Some(client::plugins::UpdateStep::Failed(reason)) = self.updates.get(&p.id) {
            let (title, detail) = super::problem::explain(reason, &owner.client().here().version.to_string(), cx);
            body = body.child(callout(Role::Danger, title).description(detail));
        }
        body
    }

    fn faults(&self, p: &Installed, cx: &Context<Self>) -> Option<Div> {
        let tk = tokens(cx);
        let faults = self.plugins.read(cx).client().health(&p.id).faults;
        let title = (!faults.is_empty()).then(|| eyebrow(numbered(&t(cx, PLUGINS_FAULTS), faults.len(), cx), cx))?;
        let rows = faults.into_iter().map(|fault| {
            h_flex()
                .min_h(tk.px(36.))
                .gap(tk.u(3.))
                .child(text(Text::Code, time(fault.at), cx))
                .child(hint(fault.message, cx).flex_1().min_w_0())
                .child(hint(fault.location, cx))
                .child(hint(fault.part, cx))
        });
        Some(v_flex().gap(tk.u(2.)).child(title).child(frame(cx).px(tk.u(3.)).children(rows)))
    }

    fn parts(&self, p: &Installed, target: Option<&str>, cx: &Context<Self>) -> Div {
        if p.parts.is_empty() {
            return v_flex();
        }
        let title = eyebrow(numbered(&t(cx, PLUGINS_ADDS), p.parts.len(), cx), cx).mb(tokens(cx).u(1.));
        let rows = p.parts.iter().enumerate();
        v_flex().child(title).children(rows.map(|(at, part)| marked(self.part(p, at, part, cx), target == Some(&part.id))))
    }

    /// What it is, its number among those of its place, and what can be done with it.
    fn part(&self, p: &Installed, at: usize, part: &Part, cx: &Context<Self>) -> Div {
        let (owner, tk) = (self.plugins.read(cx), tokens(cx));
        let client = owner.client();
        let slot = part.place.slot();
        let runs = p.enabled && p.failure.is_none();
        let on = runs && slot.is_some_and(|slot| client.chosen(&p.id, slot, &part.id));
        let lined = matches!(slot, Some(Slot::Panel | Slot::Info | Slot::Dock | Slot::Status));
        let position = slot.filter(|_| on && lined).and_then(|slot| {
            let list = super::places::placed(client, slot);
            let shown: Vec<_> = list.iter().filter(|placed| placed.on).collect();
            let here = |(id, other): &(SourceId, Part)| *id == p.id && other.id == part.id;
            shown.iter().position(|placed| placed.part.as_ref().is_some_and(here)).map(|at| (at + 1, shown.len()))
        });
        let about = match &part.description {
            _ if let Some((at, count)) = position => {
                let place = adds::what(part, cx);
                let args = [("place", Arg::Str(&place)), ("position", Arg::Num(at as f64)), ("count", Arg::Num(count as f64))];
                tf(cx, PLUGINS_PART_POSITION, &args)
            }
            Some(description) => description.clone().into(),
            None => adds::what(part, cx),
        };
        let glyph = icon(adds::glyph(&part.place).path(), 14., tk.color.text_3);
        let row = row_with(glyph, part.title.clone(), about, cx).min_h(tk.px(52.)).py(tk.u(2.));
        let Some(slot) = slot else { return row };
        if !runs {
            return row.child(badge(t(cx, PLUGINS_DISABLED), Role::Neutral));
        }
        if slot.replacement() {
            return frame(cx).px(tk.u(4.)).py(tk.u(2.)).child(row).child(self.replacements(slot, true, cx));
        }
        let key = model::extensions::qualified(&p.id, &part.id);
        let tabbed = on && matches!(slot, Slot::Settings | Slot::Tables);
        let order = tabbed.then(|| client.place(slot, &[]).into_iter().map(|placed| placed.id).collect::<Vec<_>>());
        let first = order.and_then(|mut order| {
            let at_now = order.iter().position(|id| *id == key).filter(|&at| at > 0)?;
            order[..=at_now].rotate_right(1);
            let front = cx.listener(move |v, _, _, cx| {
                let order = order.clone();
                v.plugins.update(cx, |p, cx| p.run(move |client| client.reorder(slot, order), cx));
            });
            let button = button(("first", at), t(cx, PLUGINS_FIRST), Variant::Outline, Role::Neutral, Size::Sm, cx);
            Some(button.on_press_unless(owner.busy, front))
        });
        let place = part.place.clone();
        let shown = (tabbed || position.is_some()).then(|| {
            button(("where", at), t(cx, PLUGINS_SHOW_WHERE), Variant::Ghost, Role::Neutral, Size::Sm, cx).on_press(cx.listener(
                move |v, _, _, cx| {
                    let request = super::next::destination(&place, key.clone());
                    v.plugins.update(cx, |_, cx| cx.emit(request));
                },
            ))
        });
        let order = position.is_some().then(|| {
            button(("order", at), t(cx, PLUGINS_ORDER), Variant::Outline, Role::Neutral, Size::Sm, cx)
                .on_press(cx.listener(|v, _, _, cx| v.show(Section::Places, cx)))
        });
        row.children(first).children(shown).children(order).child(self.part_switch(p, part, slot, cx))
    }

    pub(super) fn opened(&self, row_: &Row, target: Option<&str>, window: &mut Window, cx: &mut Context<Self>) -> Div {
        let tk = tokens(cx);
        let p = &row_.plugin;
        let gap = tk.u(1.);
        let mut body = v_flex()
            .gap(tk.u(6.))
            .child(
                v_flex()
                    .gap(tk.u(2.))
                    .child(self.header(row_, cx))
                    .children(super::next::offer(&self.plugins, p, 0, &self.next, window, cx))
                    .child(self.notices(row_, cx)),
            )
            .children(self.faults(p, cx))
            .child(self.parts(p, target, cx).children(super::pins::samples(&self.plugins, &p.id, window, cx)));
        if !p.settings.is_empty() {
            let settings = fields::rows(&self.plugins, p, window, cx);
            let fields = settings.into_iter().zip(&p.settings).map(|(field, s)| marked(v_flex().child(field), target == Some(&s.id)));
            body = body.child(v_flex().child(eyebrow(t(cx, PLUGINS_SETTINGS), cx).mb(gap)).children(fields));
        }
        let approved = (p.approved > 0)
            .then(|| day(cx, p.approved / 1000))
            .flatten()
            .map(|date| hint(tf(cx, PLUGINS_APPROVED_ON, &[("date", Arg::Str(&date))]), cx));
        let access = h_flex().justify_between().child(eyebrow(t(cx, PLUGINS_CAN), cx)).children(approved);
        let scope = access::Scope::alone(&p.access, &p.parts, cx);
        let owner = self.plugins.read(cx);
        let id = p.id.clone();
        let clear = button("clear", t(cx, PLUGINS_CLEAR_STORAGE), Variant::Outline, Role::Neutral, Size::Sm, cx).on_press_unless(
            p.enabled || owner.busy || p.storage_bytes == 0,
            cx.listener(move |v, _, _, cx| v.plugins.update(cx, |p, cx| p.change(id.clone(), client::plugins::Plugins::clear_storage, cx))),
        );
        let storage = row(t(cx, PLUGINS_SAVED), sized(cx, p.storage_bytes), cx)
            .when(p.enabled, |r| {
                let info = tf(cx, PLUGINS_STORAGE, &[("size", Arg::Str(&sized(cx, p.storage_bytes)))]);
                r.child(hint(t(cx, PLUGINS_CLEAR_OFF), cx).id("storage-hint").tip(tip(info)))
            })
            .child(clear);
        let folder = p.folder.clone();
        let files = row(t(cx, PLUGINS_FILES), sized(cx, p.file_bytes), cx).child(
            button("folder", t(cx, PLUGINS_OPEN_FOLDER), Variant::Outline, Role::Neutral, Size::Sm, cx)
                .on_press(move |_, _, cx| cx.open_with_system(&folder)),
        );
        let from = came_from(row_, cx);
        let id = p.id.clone();
        let source =
            row(t(cx, PLUGINS_CAME_FROM), from, cx).when(!row_.elsewhere.is_empty(), |r| {
                r.child(button("others", t(cx, PLUGINS_OTHER_REPOS), Variant::Ghost, Role::Neutral, Size::Sm, cx).on_press(
                    cx.listener(move |v, _, _, cx| v.plugins.update(cx, |_, cx| cx.emit(Request::Browse(None, Some(id.clone()))))),
                ))
            });
        let id = p.id.clone();
        let remove = button("remove", t(cx, PLUGINS_REMOVE), Variant::Outline, Role::Danger, Size::Sm, cx)
            .on_press_unless(owner.busy, cx.listener(move |v, _, w, cx| v.plugins.update(cx, |p, cx| p.ask_remove(&id, w, cx))));
        body.child(v_flex().gap(gap).child(marked(access, target == Some(APPROVED))).child(scope.grid(cx)))
            .child(v_flex().child(eyebrow(t(cx, PLUGINS_ON_PC), cx).mb(gap)).child(storage).child(files).child(source))
            .child(h_flex().gap(tokens(cx).u(3.)).child(remove).child(hint(t(cx, PLUGINS_SAVE_FIRST), cx)))
    }
}
