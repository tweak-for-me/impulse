use blocking::unblock;
use client::plugins::{Address, Look};
use gpui_kit::{
    Context, Div, Entity, ExternalPaths, IntoElement, Render, SharedString, Task, Window,
    component::{h_flex, input::InputState, v_flex},
    prelude::*,
};
use i18n::Arg;
use model::{SourceId, market::Kind};
use tweak_ui::{
    Role, tokens,
    widgets::{Press, Size, Variant, WithTip, button, button_with_icon, callout, eyebrow, frame, hint, picture, spinner, tip},
};

use super::{Origin, Plugins, Request, problem};
use crate::ui::{
    assets::Icon,
    dialog::{Kept, titled},
    input::{field, form_input},
    key::*,
    text::{t, tf},
};

struct Add {
    owner: Entity<Plugins>,
    input: Entity<InputState>,
    query: String,
    looking: Option<Task<()>>,
    found: Option<Look>,
}

impl Plugins {
    pub(super) fn add(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.adding.is_open(cx) {
            return;
        }
        let owner = cx.entity();
        let view = cx.new(|cx: &mut Context<Add>| {
            let (input, events) = form_input(PLUGINS_ADD_PLACEHOLDER, Add::look, window, cx);
            events.detach();
            cx.observe(&input, |v, input, cx| {
                let value = input.read(cx).value();
                if value.trim() != v.query {
                    v.query = value.trim().to_owned();
                    v.looking = None;
                    v.found = None;
                    cx.notify();
                }
            })
            .detach();
            Add { owner, input, query: String::new(), looking: None, found: None }
        });
        let input = view.read(cx).input.clone();
        self.adding = crate::ui::dialog::open(titled(PLUGINS_ADD_TITLE, Some(560.), view, cx), window, cx);
        if self.adding.is_some() {
            input.update(cx, |field, cx| field.focus(window, cx));
        }
    }
}

impl Add {
    fn look(&mut self, _: &mut Window, cx: &mut Context<Self>) {
        if self.looking.is_some() || self.query.is_empty() {
            return;
        }
        let client = self.owner.read(cx).client().clone();
        let typed = self.query.clone();
        self.found = None;
        self.looking = Some(cx.spawn(async move |view, cx| {
            let result = unblock(move || client.look(&typed)).await;
            _ = view.update(cx, |v, cx| {
                v.looking = None;
                v.found = Some(result);
                cx.notify();
            });
        }));
        cx.notify();
    }

    fn take(&self, window: &mut Window, cx: &mut Context<Self>) {
        self.owner.update(cx, |owner, cx| {
            if !owner.adding.as_ref().is_some_and(|h| h.is_top(cx)) {
                return;
            }
            owner.adding.close(window, cx);
            match self.found.as_ref() {
                Some(Look::Repository(seen)) => {
                    let address = seen.address.clone();
                    owner.run(move |client| client.add_repository(&address), cx);
                    owner.browser.close(window, cx);
                    cx.emit(Request::Repositories);
                }
                Some(Look::Plugin { address, listed, .. }) => {
                    owner.show_catalog(None, SourceId::plugin(&listed.id), Some(address.clone()), String::new(), window, cx)
                }
                Some(Look::NotAnAddress) => owner.show_catalog(None, None, None, self.query.clone(), window, cx),
                _ => {}
            }
        });
    }

    fn result(&self, cx: &Context<Self>) -> Div {
        let tk = tokens(cx);
        let body = v_flex().gap(tk.u(2.));
        if self.looking.is_some()
            && let Some(address) = Address::parse(&self.query)
        {
            return body.child(
                h_flex()
                    .gap(tk.u(2.))
                    .child(spinner(Icon::Loader.path(), 14., tk.color.text_2, cx))
                    .child(hint(tf(cx, PLUGINS_ADD_LOOKING, &[("host", Arg::Str(address.host()))]), cx)),
            );
        }
        match self.found.as_ref() {
            None => body.child(hint(t(cx, PLUGINS_ADD_HINT), cx)),
            Some(Look::NotAnAddress) => body.child(callout(Role::Danger, t(cx, PLUGINS_NOT_ADDRESS))),
            Some(Look::Known(address)) => body.child(callout(Role::Neutral, t(cx, PLUGINS_REPO_KNOWN)).description(address.to_string())),
            Some(Look::Nothing(_)) => {
                body.child(callout(Role::Danger, t(cx, PLUGINS_FOUND_NONE)).description(t(cx, PLUGINS_FOUND_NONE_HINT)))
            }
            Some(Look::Failed(_, issue)) => {
                let (title, detail) = problem::explain(issue, &self.owner.read(cx).client().here().version.to_string(), cx);
                body.child(callout(Role::Danger, title).description(detail))
            }
            Some(Look::Repository(seen)) => {
                let title = tf(cx, PLUGINS_FOUND_REPO, &[("name", Arg::Str(&seen.name))]);
                let count = tf(cx, PLUGINS_COUNT, &[("count", Arg::Num(seen.plugins as f64))]);
                let kinds = Kind::ALL
                    .into_iter()
                    .zip(seen.kinds)
                    .filter(|&(_, n)| n > 0)
                    .map(|(k, n)| format!("{n} {}", t(cx, super::adds::kind(k))));
                let detail = std::iter::once(count.to_string()).chain(kinds).collect::<Vec<_>>().join(", ");
                let art = seen.icon.clone().map(|url| SharedString::from(url).into());
                let head = h_flex()
                    .gap(tk.u(3.))
                    .child(picture(seen.name.clone(), art).size(32.).decoration())
                    .child(crate::settings::label(title, detail, cx).min_w_0().flex_1());
                let names = seen.sample.iter().map(|(name, _)| name.as_str()).collect::<Vec<_>>().join(", ");
                let sample = h_flex()
                    .gap(tk.u(2.))
                    .children(seen.sample.iter().map(|(name, icon)| {
                        let art = icon.clone().map(|url| SharedString::from(url).into());
                        picture(name.clone(), art).size(20.).decoration()
                    }))
                    .child(hint(names, cx).flex_1().min_w_0());
                body.child(
                    frame(cx).flex().flex_col().gap(tk.u(2.)).p(tk.u(3.)).child(head).when(!seen.sample.is_empty(), |v| v.child(sample)),
                )
                .when(!seen.skipped.is_empty(), |e| {
                    e.child(hint(tf(cx, PLUGINS_REPO_SKIPPED, &[("count", Arg::Num(seen.skipped.len() as f64))]), cx))
                })
                .child(hint(t(cx, PLUGINS_FOUND_TRUST), cx))
            }
            Some(Look::Plugin { address, listed, .. }) => {
                let art = listed.about.icon.as_deref().and_then(|url| self.owner.read(cx).client().picture(listed, url));
                let art = art.map(|url| SharedString::from(url).into());
                let about = listed.about.description.as_deref().unwrap_or(address.host()).to_owned();
                let words = crate::settings::label(listed.name.clone(), about, cx).flex_1().min_w_0();
                body.child(
                    frame(cx).p(tk.u(3.)).child(h_flex().gap(tk.u(3.)).child(picture(listed.name.clone(), art).decoration()).child(words)),
                )
                .child(hint(t(cx, PLUGINS_FOUND_ONE), cx))
            }
        }
    }
}

impl Render for Add {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let tk = tokens(cx);
        let pending = self.looking.is_some();
        let key = if pending {
            CANCEL
        } else if matches!(self.found, Some(Look::Plugin { .. } | Look::Repository(_))) {
            PLUGINS_READ_AGAIN
        } else {
            PLUGINS_ADD_LOOK
        };
        let look = button("look", t(cx, key), Variant::Outline, Role::Neutral, Size::Md, cx).on_press_unless(
            self.query.is_empty(),
            cx.listener(|v, _, w, cx| if v.looking.take().is_some() { cx.notify() } else { v.look(w, cx) }),
        );
        let action = match self.found {
            Some(Look::Repository(_)) => Some(PLUGINS_ADD_REPO),
            Some(Look::Plugin { .. }) => Some(PLUGINS_SEE_PAGE),
            Some(Look::NotAnAddress) => Some(PLUGINS_BROWSE_SEARCH),
            _ => None,
        };
        let pick = |key, from| {
            button_with_icon(
                key,
                t(cx, if from == Origin::Zip { PLUGINS_ZIP } else { PLUGINS_FOLDER }),
                if from == Origin::Zip { Icon::File.path() } else { Icon::Folder.path() },
                Variant::Outline,
                Role::Neutral,
                Size::Sm,
                cx,
            )
            .tip(tip(t(cx, PLUGINS_INSTALL_HINT)))
            .on_press(cx.listener(move |v, _, w, cx| {
                v.owner.update(cx, |p, cx| {
                    p.adding.close(w, cx);
                    p.pick(from, w, cx);
                })
            }))
        };
        let controls = h_flex().gap(tk.u(2.)).child(field(&self.input, t(cx, PLUGINS_ADD_LINK), cx).flex_1().min_w_0()).child(look);
        let local = v_flex()
            .gap(tk.u(2.))
            .pt(tk.u(4.))
            .border_t_1()
            .border_color(tk.color.stroke_1)
            .child(eyebrow(t(cx, PLUGINS_ADD_LOCAL), cx))
            .child(
                h_flex()
                    .flex_wrap()
                    .gap(tk.u(2.))
                    .child(pick("zip", Origin::Zip))
                    .child(pick("folder", Origin::Folder))
                    .child(hint(t(cx, PLUGINS_DROP), cx)),
            );
        let actions = h_flex()
            .gap(tk.u(2.))
            .justify_end()
            .child(
                button("cancel", t(cx, CANCEL), Variant::Outline, Role::Neutral, Size::Md, cx)
                    .on_press(cx.listener(|v, _, w, cx| v.owner.read(cx).adding.clone().close(w, cx))),
            )
            .when_some(action, |e, key| {
                e.child(
                    button("accept", t(cx, key), Variant::Solid, Role::Accent, Size::Md, cx)
                        .on_press_unless(self.owner.read(cx).busy, cx.listener(|v, _, w, cx| v.take(w, cx))),
                )
            });
        v_flex()
            .image_cache(gpui_kit::retain_all("preview"))
            .on_drop(cx.listener(|v, paths: &ExternalPaths, w, cx| {
                let [path] = paths.paths() else { return };
                v.owner.update(cx, |p, cx| {
                    if !p.adding.as_ref().is_some_and(|dialog| dialog.is_top(cx)) || p.busy {
                        return;
                    }
                    p.adding.close(w, cx);
                    let zip = path.extension().is_some_and(|ext| ext.eq_ignore_ascii_case("zip"));
                    p.dropped(path.clone(), zip, w, cx);
                });
            }))
            .gap(tk.u(3.))
            .child(eyebrow(t(cx, PLUGINS_ADD_LINK), cx))
            .child(controls)
            .child(self.result(cx))
            .when(!pending && action.is_none(), |e| e.child(local))
            .child(actions)
    }
}
