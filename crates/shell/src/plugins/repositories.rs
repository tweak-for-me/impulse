use blocking::unblock;
use client::plugins::{Address, Repository};
use gpui_kit::{
    App, ClipboardItem, Context, Div, SharedString, Window,
    component::{h_flex, v_flex},
    prelude::*,
    uniform_list,
};
use i18n::Arg;
use tweak_ui::{
    Role, Text, tokens,
    widgets::{
        Item, MeasuredRows, Menu, Press, Size, Variant, button, button_with_icon, callout, clipped, dialog, eyebrow, hint, icon,
        icon_button, name, picture, rows, switch_pair, text,
    },
};

use super::{
    PluginsView,
    view::{Section, numbered},
};
use crate::ui::{
    assets::Icon,
    dialog::card,
    key::*,
    text::{day, lately_said, t, tf},
};

impl PluginsView {
    fn forget(&mut self, address: &Address, window: &mut Window, cx: &mut Context<Self>) {
        let owner = self.plugins.clone();
        let Some(repo) = owner.read(cx).overview.repositories.iter().find(|r| r.address == *address && !r.official) else { return };
        let address = address.clone();
        let title = tf(cx, PLUGINS_REPO_REMOVE, &[("name", Arg::Str(repo.name.as_deref().unwrap_or(address.host())))]);
        let overview = owner.read(cx).overview.clone();
        let installed = overview.installed_from(&address);
        let body = tf(cx, PLUGINS_REPO_REMOVE_BODY, &[("count", Arg::Num(installed.len() as f64))]);
        let installed = std::rc::Rc::new(installed);
        let prompt = dialog(title.clone(), move |handle, _, cx| {
            let (cancel, yes, owner, address) = (handle.clone(), handle.clone(), owner.clone(), address.clone());
            let no = button("cancel", t(cx, CANCEL), Variant::Outline, Role::Neutral, Size::Md, cx)
                .on_press(move |_, w, cx| cancel.close(w, cx));
            let pictures = owner.clone();
            let remove = button("remove", t(cx, PLUGINS_REMOVE), Variant::Solid, Role::Danger, Size::Md, cx).on_press_unless(
                owner.read(cx).busy,
                move |_, w, cx| {
                    if !yes.is_top(cx) {
                        return;
                    }
                    yes.close(w, cx);
                    owner.update(cx, |p, cx| {
                        let address = address.clone();
                        p.run(
                            move |client| {
                                client.remove_repository(&address);
                                Ok(())
                            },
                            cx,
                        );
                    });
                },
            );
            let n = installed.len();
            let (data, indices) = (overview.clone(), installed.clone());
            let affected = uniform_list("affected", n, move |range, _, cx| {
                let tk = tokens(cx);
                range
                    .map(|i| {
                        let p = &data.plugins[indices[i]].plugin;
                        h_flex()
                            .gap(tk.u(2.))
                            .h(tk.px(32.))
                            .child(picture(p.name.clone(), pictures.read(cx).icon(p)).size(20.).decoration())
                            .child(clipped(("installed", i), Text::Body, p.name.clone()).flex_1().min_w_0())
                    })
                    .collect()
            })
            .h(tokens(cx).px(32. * n.min(6) as f32));
            card(title.clone(), None, text(Text::Body, body.clone(), cx), cx)
                .w(tokens(cx).px(480.))
                .when(n > 0, |card| card.child(affected))
                .actions([no, remove])
        });
        self.dialog = crate::ui::dialog::open(prompt, window, cx);
    }

    fn skipped(&mut self, address: &Address, window: &mut Window, cx: &mut Context<Self>) {
        let data = self.plugins.read(cx).overview.clone();
        let Some(index) = data.repositories.iter().position(|r| r.address == *address) else { return };
        let title = t(cx, PLUGINS_SEE_WHY);
        let prompt = dialog(title.clone(), move |handle, _, cx| {
            let data = data.clone();
            let n = data.repositories[index].skipped.len();
            let rows = uniform_list("skipped", n, move |range, _, cx| {
                let skipped = &data.repositories[index].skipped;
                range
                    .map(|i| {
                        let bad = &skipped[i];
                        let msg = tf(
                            cx,
                            PLUGINS_REPO_PROBLEM,
                            &[("entry", Arg::Str(&bad.entry)), ("line", Arg::Num(bad.line.into())), ("why", Arg::Str(&bad.why))],
                        );
                        h_flex().h(tokens(cx).px(32.)).child(clipped(("issue", i), Text::Body, msg).w_full())
                    })
                    .collect()
            })
            .h(tokens(cx).px(32. * n.min(10) as f32));
            card(title.clone(), Some(handle), rows, cx).w(tokens(cx).px(640.))
        });
        self.dialog = crate::ui::dialog::show(prompt, window, cx);
    }

    fn repository(&self, repo: &Repository, cx: &Context<Self>) -> Div {
        let tk = tokens(cx);
        let owner = self.plugins.read(cx);
        let contact = &repo.contact;
        let label = repo.name.as_deref().unwrap_or(repo.address.host());
        let disabled = contact.reading;
        let address = repo.address.clone();
        let on = repo.on;
        let toggle = switch_pair("follow", tf(cx, PLUGINS_ON_OFF, &[("name", Arg::Str(label))]), on, cx).disabled(disabled).on_press(
            cx.listener(move |v, _, _, cx| {
                let address = address.clone();
                v.plugins.update(cx, |p, cx| {
                    p.run(
                        move |client| {
                            client.turn_repository(&address, !on);
                            Ok(())
                        },
                        cx,
                    )
                });
            }),
        );
        let meta = v_flex()
            .flex_1()
            .min_w_0()
            .gap(tk.u(0.5))
            .child(name(label.to_owned(), cx))
            .child(clipped("address", Text::Hint, repo.address.to_string()).w_full().text_color(tk.color.text_3));
        let count = Arg::Num(repo.plugins as f64);
        let last = if contact.reading {
            t(cx, UPDATE_STATE_CHECKING)
        } else if let Some(date) = contact.silent.and_then(|ms| day(cx, ms / 1000)) {
            tf(cx, PLUGINS_REPO_SILENT, &[("date", Arg::Str(&date)), ("count", count)])
        } else if let Some(when) = contact.read.and_then(|ms| lately_said(cx, ms / 1000)) {
            tf(cx, PLUGINS_REPO_LINE, &[("when", Arg::Str(&when)), ("count", count)])
        } else {
            t(cx, PLUGINS_REPO_UNREAD)
        };
        let last = match repo.skipped.len() {
            0 => last,
            skipped => tf(cx, PLUGINS_REPO_LINE_SKIPPED, &[("line", Arg::Str(&last)), ("count", Arg::Num(skipped as f64))]),
        };
        let silent = contact.silent.is_some();
        let mut status = h_flex()
            .flex_wrap()
            .gap(tk.u(1.))
            .when(silent, |line| line.child(icon(Icon::Warn.path(), 12., tk.color.warning.ink)))
            .child(hint(last, cx).text_color(if silent { tk.color.warning.ink } else { tk.color.text_2 }));
        if !repo.skipped.is_empty() {
            let address = repo.address.clone();
            status = status.child(
                button("why", t(cx, PLUGINS_REPO_WHY), Variant::Link, Role::Accent, Size::Sm, cx)
                    .on_press(cx.listener(move |v, _, w, cx| v.skipped(&address, w, cx))),
            );
        }
        let client = owner.client().clone();
        let address = repo.address.clone();
        let retry = move || {
            let client = client.clone();
            let address = address.clone();
            unblock(move || client.check_one(&address)).detach();
        };
        let art = if repo.official { Some(super::brand()) } else { repo.icon.clone().map(|url| SharedString::from(url).into()) };
        let mut line = h_flex()
            .min_h(tk.px(46.))
            .gap(tk.u(3.))
            .child(picture(label.to_owned(), art).size(32.).dimmed(!on).decoration())
            .child(meta.child(status));
        if silent && on {
            let again = retry.clone();
            line = line.child(
                button("retry", t(cx, PLUGINS_TRY_AGAIN), Variant::Outline, Role::Neutral, Size::Sm, cx)
                    .on_press_unless(disabled, move |_, _, _| again()),
            );
        }
        line = line.child(toggle);
        if repo.official {
            line = line.pr(tk.px(38.));
        } else {
            let address = repo.address.clone();
            let copy = address.to_string();
            let view = cx.weak_entity();
            let menu = Menu::new(
                t(cx, PLUGINS_MORE_MENU),
                |_, cx| icon_button("more", t(cx, PLUGINS_MORE_MENU), icon(Icon::More.path(), 16., tokens(cx).color.text_2), 26., cx),
                move |cx| {
                    let mut items = vec![
                        Item::new(t(cx, PLUGINS_COPY)).on_pick(move |_, cx| cx.write_to_clipboard(ClipboardItem::new_string(copy.clone()))),
                    ];
                    if on && !disabled {
                        items.push(Item::new(t(cx, PLUGINS_REPO_REREAD)).on_pick(move |_, _| retry()));
                    }
                    items.push(Item::new(t(cx, PLUGINS_REMOVE)).on_pick_in(&view, move |v, w, cx| v.forget(&address, w, cx)));
                    items
                },
            );
            line = line.child(menu);
        }
        let mut row = v_flex().py(tk.u(2.)).border_b_1().border_color(tk.color.stroke_1).child(line);
        if let Some(new) = &contact.moved {
            let address = repo.address.clone();
            let title = tf(cx, PLUGINS_REPO_MOVED, &[("address", Arg::Str(new.url()))]);
            let follow = button("follow-move", t(cx, PLUGINS_REPO_MOVE), Variant::Outline, Role::Accent, Size::Sm, cx).on_press_unless(
                disabled,
                cx.listener(move |v, _, _, cx| {
                    let old = address.clone();
                    v.plugins.update(cx, |p, cx| p.run(move |client| Ok(client.follow_move(&old)?), cx));
                }),
            );
            row = row.child(callout(Role::Warning, title).action(follow));
        }
        row
    }

    pub(super) fn repositories(&self, cx: &Context<Self>) -> Div {
        let owner = self.plugins.read(cx);
        let tk = tokens(cx);
        let mut body = v_flex().pt(tk.u(1.5));
        for repo in &owner.overview.repositories {
            body = body.child(gpui_kit::div().id(SharedString::from(repo.address.to_string())).child(self.repository(repo, cx)));
        }
        body = body.child(hint(t(cx, PLUGINS_REPO_INTRO), cx).py(tk.u(3.5)).max_w(tk.px(620.)));
        if owner.overview.repositories.len() == 1 {
            let add =
                button_with_icon("add-repo", t(cx, PLUGINS_REPO_ADD), Icon::Plus.path(), Variant::Outline, Role::Neutral, Size::Sm, cx)
                    .on_press(cx.listener(|v, _, w, cx| v.plugins.update(cx, |p, cx| p.add(w, cx))));
            body = body.child(h_flex().pt(tk.u(1.5)).gap(tk.u(3.)).child(add).child(hint(t(cx, PLUGINS_REPO_ADD_HINT), cx)));
        }
        if self.direct.is_empty() {
            return body;
        }
        let list = owner.overview.clone();
        let direct = self.direct.clone();
        let run = MeasuredRows {
            count: direct.len(),
            revision: owner.revision as u64,
            tabs: self.tabs.clone(),
            scroll: self.scroll.clone(),
            estimate: tk.px(58.),
            retain: vec![],
        };
        let key = move |at: usize, _: &App| SharedString::from(list.plugins[direct[at]].plugin.id.as_str().to_owned()).into();
        let direct = rows().flush().measured(
            "direct",
            run,
            key,
            cx.processor(|v, at: usize, _, cx| {
                let owner = v.plugins.read(cx);
                let row = &owner.overview.plugins[v.direct[at]];
                let p = &row.plugin;
                let id = p.id.clone();
                let from = row.from.as_ref().unwrap();
                let mut address = from.address.to_string();
                if let Some(when) = from.contact.read.and_then(|ms| lately_said(cx, ms / 1000)) {
                    let checked = tf(cx, PLUGINS_CHECKED, &[("when", Arg::Str(&when))]);
                    address = format!("{address}, {checked}");
                }
                let open = button("open", t(cx, PLUGINS_OPEN), Variant::Outline, Role::Neutral, Size::Sm, cx)
                    .on_press(cx.listener(move |v, _, _, cx| v.show(Section::Plugin(id.clone(), None), cx)));
                h_flex()
                    .gap(tokens(cx).u(3.))
                    .child(picture(p.name.clone(), owner.icon(p)).size(32.).decoration())
                    .child(crate::settings::label(p.name.clone(), address, cx).min_w_0().flex_1())
                    .child(open)
                    .into()
            }),
        );
        body.child(eyebrow(numbered(&t(cx, PLUGINS_DIRECT), self.direct.len(), cx), cx).pt(tk.u(3.))).child(direct)
    }
}
