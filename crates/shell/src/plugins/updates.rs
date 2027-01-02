use std::time::Duration;

use blocking::unblock;
use client::plugins::{Row, Step, UpdateStep};
use futures::StreamExt;
use gpui_kit::{
    AnyElement, App, Context, Div, IntoElement, SharedString, Window,
    component::{h_flex, v_flex},
    prelude::*,
};
use i18n::{Arg, Key};
use model::{SourceId, market::Place};
use tweak_ui::{
    Role, tokens,
    widgets::{Press, Size, Variant, button, callout, dot, hint, icon, name, progress, spinner, toast},
};

use super::{Plugins, PluginsView, Request, TryLook, adds, approval::Picked, problem, view::Section};
use crate::ui::{
    assets::Icon,
    key::*,
    text::{lately_said, sized, t, tf},
};

fn count(key: Key, n: usize, cx: &App) -> SharedString {
    tf(cx, key, &[("count", Arg::Num(n as f64))])
}

impl PluginsView {
    pub(super) fn summary(&self, cx: &Context<Self>) -> Div {
        let tk = tokens(cx);
        let owner = self.plugins.read(cx);
        let client = owner.client();
        if let Some(suspended) = client.suspended() {
            let without = suspended.plugin.and_then(|id| owner.installed(&id));
            let args = [("name", Arg::Str(without.map_or("", |p| &p.name)))];
            let title = t(cx, PLUGINS_SAFE_TITLE);
            let detail = if without.is_some() { tf(cx, PLUGINS_SAFE_HINT, &args) } else { t(cx, PLUGINS_NO_START) };
            let warning = callout(Role::Warning, title).description(detail).glyph(Icon::Warn.path());
            let mut actions = Vec::new();
            if let Some(p) = without {
                let id = p.id.clone();
                actions.push(
                    button("safe-rest", tf(cx, PLUGINS_SAFE_REST, &args), Variant::Solid, Role::Accent, Size::Sm, cx).on_press_unless(
                        owner.busy,
                        cx.listener(move |v, _, _, cx| v.plugins.update(cx, |p, cx| p.resume(Some(id.clone()), cx))),
                    ),
                );
            }
            actions.push(
                button("safe-all", t(cx, PLUGINS_SAFE_ALL), Variant::Outline, Role::Neutral, Size::Sm, cx)
                    .on_press_unless(owner.busy, cx.listener(|v, _, _, cx| v.plugins.update(cx, |p, cx| p.resume(None, cx)))),
            );
            if let Some(p) = without {
                let id = p.id.clone();
                actions.push(
                    button("safe-report", t(cx, PLUGINS_REPORT), Variant::Ghost, Role::Neutral, Size::Sm, cx)
                        .on_press(cx.listener(move |v, _, _, cx| v.report(&id, cx))),
                );
            }
            return v_flex().py(tk.u(2.)).child(warning.actions(actions));
        }
        if client.safe_mode() {
            return v_flex().child(callout(Role::Warning, t(cx, PLUGINS_SAFE)));
        }
        let bar = h_flex().min_h(tk.px(48.)).gap(tk.u(2.)).border_b_1().border_color(tk.color.stroke_1);
        if self.updating.is_some() {
            let n = self.updates.values().filter(|x| matches!(x, UpdateStep::Waiting | UpdateStep::Downloading { .. })).count();
            let review = owner.overview.plugins.iter().find(|r| r.update.as_ref().is_some_and(|u| !u.quiet()));
            return bar
                .child(spinner(Icon::Loader.path(), 16., tk.color.text_2, cx))
                .child(name(count(PLUGINS_UPDATING, n, cx), cx))
                .child(h_flex().flex_1().min_w_0().when_some(review, |row, r| {
                    row.child(hint(tf(cx, PLUGINS_AWAITING_REVIEW, &[("name", Arg::Str(&r.plugin.name))]), cx))
                }))
                .child(button("cancel-update", t(cx, CANCEL), Variant::Outline, Role::Neutral, Size::Sm, cx).on_press(cx.listener(
                    |v, _, _, cx| {
                        v.updating = None;
                        v.updates.retain(|_, s| matches!(s, UpdateStep::Updated { .. } | UpdateStep::Review));
                        cx.notify();
                    },
                )));
        }
        let overview = &owner.overview;
        let total = owner.update_count();
        let quiet = owner.quiet.clone();
        let unreviewed = quiet.iter().filter(|id| !matches!(self.updates.get(*id), Some(UpdateStep::Review))).count();
        let done = self.updates.values().filter(|s| matches!(s, UpdateStep::Updated { .. })).count();
        let asks = total - unreviewed;
        let reading = overview.repositories.iter().any(|r| r.contact.reading);
        let offline =
            overview.repositories.iter().any(|r| r.on) && overview.repositories.iter().filter(|r| r.on).all(|r| r.contact.silent.is_some());
        let last = overview.checked.and_then(|ms| lately_said(cx, ms / 1000));
        let title = if offline {
            t(cx, PLUGINS_OFFLINE_LABEL)
        } else if reading {
            t(cx, UPDATE_STATE_CHECKING)
        } else if done != 0 {
            count(PLUGINS_UPDATED, done, cx)
        } else if total != 0 {
            count(PLUGINS_UPDATES, total, cx)
        } else if last.is_some() {
            t(cx, PLUGINS_NO_UPDATE)
        } else {
            t(cx, PLUGINS_CHECKED_NEVER)
        };
        let check = button(
            "check-plugins",
            t(cx, PLUGINS_CHECK),
            if offline { Variant::Outline } else { Variant::Ghost },
            Role::Neutral,
            Size::Sm,
            cx,
        )
        .on_press_unless(
            reading,
            cx.listener(|v, _, _, cx| {
                v.updates.retain(|_, step| matches!(step, UpdateStep::Review));
                let client = v.plugins.read(cx).client().clone();
                unblock(move || client.check()).detach();
                cx.notify();
            }),
        );
        let bar = if offline {
            bar.child(icon(Icon::CloudOff.path(), 16., tk.color.warning.ink))
        } else if reading {
            bar.child(spinner(Icon::Loader.path(), 16., tk.color.text_2, cx))
        } else if done != 0 || (total == 0 && last.is_some()) {
            bar.child(icon(Icon::Check.path(), 16., tk.color.tone(Role::Success).ink))
        } else if total > 0 {
            bar.child(dot(tk.color.tone(Role::Accent).ink, 6., cx))
        } else {
            bar
        };
        let checked = last.map(|when| tf(cx, if offline { PLUGINS_OFFLINE_HINT } else { PLUGINS_CHECKED }, &[("when", Arg::Str(&when))]));
        bar.child(name(title, cx))
            .when(asks > 0 && !offline, |bar| bar.child(hint(count(PLUGINS_UPDATES_ASK, asks, cx), cx)))
            .child(
                h_flex()
                    .flex_1()
                    .min_w_0()
                    .when(!offline, |cell| cell.justify_end())
                    .when_some(checked, |cell, label| cell.child(hint(label, cx))),
            )
            .child(check)
            .when(unreviewed > 0 && !offline, |bar| {
                bar.child(button("update-all", t(cx, PLUGINS_UPDATE_ALL), Variant::Outline, Role::Accent, Size::Sm, cx).on_press_unless(
                    offline || reading || owner.busy,
                    cx.listener(move |v, _, _, cx| {
                        v.update(quiet.iter().filter(|id| !matches!(v.updates.get(*id), Some(UpdateStep::Review))).cloned().collect(), cx)
                    }),
                ))
            })
    }

    fn update(&mut self, ids: Vec<SourceId>, cx: &mut Context<Self>) {
        if self.updating.is_some() {
            return;
        }
        for id in &ids {
            self.updates.insert(id.clone(), UpdateStep::Waiting);
        }
        let mut steps = self.plugins.read(cx).client().update(ids);
        self.updating = Some(cx.spawn(async move |view, cx| {
            while let Some((id, step)) = steps.next().await {
                if view
                    .update(cx, |v, cx| {
                        v.updates.insert(id, step);
                        cx.notify();
                    })
                    .is_err()
                {
                    return;
                }
            }
            _ = view.update(cx, |v, cx| {
                v.updating = None;
                cx.notify();
            });
        }));
        cx.notify();
    }

    pub(super) fn review(&mut self, id: SourceId, reinstall: bool, window: &mut Window, cx: &mut Context<Self>) {
        if self.updating.is_some() {
            return;
        }
        let owner = self.plugins.read(cx);
        let Some(row) = owner.overview.row(&id) else { return };
        let Some(from) = &row.from else { return };
        let version =
            if reinstall { model::market::version(&row.plugin.version) } else { row.update.as_ref().map(|u| u.release.version.clone()) };
        let Some(version) = version else { return };
        let repo = from.name.clone();
        let mut steps = owner.client().download(from.address.clone(), id.clone(), Some(version));
        self.updates.insert(id.clone(), UpdateStep::Waiting);
        self.updating = Some(cx.spawn_in(window, async move |view, cx| {
            while let Some(step) = steps.next().await {
                if view
                    .update_in(cx, |v, w, cx| {
                        match step {
                            Step::Downloading { done, total } => {
                                v.updates.insert(id.clone(), UpdateStep::Downloading { done, total });
                            }
                            Step::Failed(problem) => {
                                v.updates.insert(id.clone(), UpdateStep::Failed(problem));
                            }
                            Step::Ready(package) => {
                                v.updates.insert(id.clone(), UpdateStep::Review);
                                v.plugins.update(cx, |p, cx| p.review(Picked::Download(package, repo.clone()), w, cx));
                            }
                        }
                        cx.notify();
                    })
                    .is_err()
                {
                    return;
                }
            }
            _ = view.update_in(cx, |v, _, cx| {
                v.updating = None;
                cx.notify();
            });
        }));
        cx.notify();
    }

    pub(super) fn status(&self, row: &Row, cx: &Context<Self>) -> (SharedString, Role, Option<AnyElement>) {
        let owner = self.plugins.read(cx);
        let p = &row.plugin;
        let client = owner.client();
        let id = p.id.clone();
        let step = self.updates.get(&id);
        if client.safe_mode() {
            if client.suspended().and_then(|s| s.plugin).as_ref() == Some(&id) {
                return (
                    t(cx, PLUGINS_WAS_STARTING),
                    Role::Warning,
                    Some(
                        button("crashed", t(cx, PLUGINS_SEE_WHY), Variant::Outline, Role::Neutral, Size::Sm, cx)
                            .on_press(cx.listener(move |v, _, _, cx| v.show(Section::Plugin(id.clone(), None), cx)))
                            .into_any_element(),
                    ),
                );
            }
            return (t(cx, PLUGINS_WAITS), Role::Neutral, None);
        }
        if let Some(UpdateStep::Downloading { done, total }) = step {
            let done_text = sized(cx, *done);
            let label = total
                .map(|n| tf(cx, PLUGINS_DOWNLOAD_PROGRESS, &[("done", Arg::Str(&done_text)), ("size", Arg::Str(&sized(cx, n)))]))
                .unwrap_or(done_text);
            let fraction = total.filter(|n| *n > 0).map(|n| *done as f32 / n as f32);
            let bar = progress("update", label.clone(), fraction.unwrap_or_default())
                .thin()
                .when(fraction.is_none(), |p| p.indeterminate())
                .w(tokens(cx).px(124.));
            return (label, Role::Accent, Some(bar.into_any_element()));
        }
        if matches!(step, Some(UpdateStep::Waiting)) {
            return (t(cx, PLUGINS_UPDATE_WAIT), Role::Neutral, None);
        }
        let standalone = |key: Key, role| button(key.0, t(cx, key), Variant::Outline, role, Size::Sm, cx);
        let health = client.health(&id);
        let stopped = health.stopped;
        if stopped.is_some() || p.failure.is_some() || row.withdrawn.is_some() {
            let why = if let Some(at) = stopped {
                tf(
                    cx,
                    PLUGINS_STOPPED,
                    &[("count", Arg::Num(model::extensions::FAULTS.into())), ("when", Arg::Str(&super::opened::time(at)))],
                )
            } else if let Some(f) = &p.failure {
                problem::unopened(f, !health.faults.is_empty(), cx)
            } else {
                t(cx, PLUGINS_WITHDRAWN_LABEL)
            };
            return (
                why,
                Role::Danger,
                Some(
                    standalone(PLUGINS_SEE_WHY, Role::Neutral)
                        .on_press(cx.listener(move |v, _, _, cx| v.show(Section::Plugin(id.clone(), None), cx)))
                        .into_any_element(),
                ),
            );
        }
        if let Some(update) = &row.update {
            let review = !update.quiet() || matches!(step, Some(UpdateStep::Review));
            let (label, role) = if let Some(UpdateStep::Failed(issue)) = step {
                (problem::explain(issue, &client.here().version.to_string(), cx).0, Role::Danger)
            } else {
                (
                    tf(
                        cx,
                        if review { PLUGINS_OUT_ASKS } else { PLUGINS_OUT },
                        &[("version", Arg::Str(&update.release.version.to_string()))],
                    ),
                    Role::Accent,
                )
            };
            let silent = row.from.as_ref().is_some_and(|from| from.contact.silent.is_some());
            let (label, role) = if silent && role != Role::Danger {
                (tf(cx, PLUGINS_WAITING_NETWORK, &[("version", Arg::Str(&update.release.version.to_string()))]), Role::Neutral)
            } else {
                (label, role)
            };
            let action = standalone(if review { PLUGINS_REVIEW } else { PLUGINS_UPDATE }, Role::Neutral).on_press_unless(
                silent || owner.busy || self.updating.is_some(),
                cx.listener(move |v, _, w, cx| if review { v.review(id.clone(), false, w, cx) } else { v.update(vec![id.clone()], cx) }),
            );
            return (label, role, Some(action.into_any_element()));
        }
        if let Some(UpdateStep::Updated { to, .. }) = step
            && *to == p.version
        {
            let caption = tf(cx, PLUGINS_UPDATED_ROW, &[("version", Arg::Str(to))]);
            return (
                caption,
                Role::Success,
                Some(
                    standalone(PLUGINS_WHATS_NEW, Role::Neutral)
                        .on_press(
                            cx.listener(move |v, _, _, cx| v.plugins.update(cx, |_, cx| cx.emit(Request::Browse(None, Some(id.clone()))))),
                        )
                        .into_any_element(),
                ),
            );
        }
        if p.enabled {
            for part in &p.parts {
                if let Place::Slot(slot) = part.place
                    && slot.replacement()
                    && !client.chosen(&id, slot, &part.id)
                {
                    let part_id = part.id.clone();
                    let place = adds::place(&part.place, cx);
                    let action = button("use", t(cx, PLUGINS_USE), Variant::Ghost, Role::Neutral, Size::Sm, cx).on_press(
                        cx.listener(move |v, _, _, cx| v.plugins.update(cx, |p, cx| p.choose(id.clone(), slot, part_id.clone(), true, cx))),
                    );
                    return (tf(cx, PLUGINS_ON_NOT_IN_PLACE, &[("place", Arg::Str(&place))]), Role::Info, Some(action.into_any_element()));
                }
            }
        }
        let trial = (p.enabled && !p.looks.is_empty()).then(|| {
            standalone(PLUGINS_USE, Role::Neutral)
                .on_press(cx.listener(move |v, _, _, cx| v.plugins.update(cx, |_, cx| cx.emit(TryLook(id.clone(), 0)))))
                .into_any_element()
        });
        (p.about.description.clone().map(Into::into).unwrap_or_else(|| t(cx, PLUGINS_NO_DESCRIPTION)), Role::Neutral, trial)
    }
}

impl Plugins {
    fn resume(&mut self, without: Option<SourceId>, cx: &mut Context<Self>) {
        if self.busy {
            return;
        }
        let client = self.plugins.clone();
        self.busy = true;
        cx.notify();
        cx.spawn(async move |owner, cx| {
            let result = unblock(move || client.resume(without.as_ref())).await;
            let (start, error) = match result {
                Ok(start) => (start, None),
                Err(f) => (None, Some(f)),
            };
            _ = owner.update(cx, |p, cx| {
                if error.is_none()
                    && let Some(warning) = p.warning.take()
                {
                    warning.dismiss(cx);
                }
                p.failure = error;
                p.snapshot(cx);
                p.next(cx);
            });
            if let Some(start) = start {
                cx.background_executor().timer(Duration::from_secs(10)).await;
                unblock(move || drop(start)).await;
            }
        })
        .detach();
    }

    pub fn notice(&self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(suspended) = self.client().suspended() else { return };
        let owner = cx.entity();
        let rest = owner.clone();
        let skip = suspended.plugin;
        let action = if skip.is_some() { PLUGINS_START_REST } else { PLUGINS_SAFE_ALL };
        let warning = toast(t(cx, PLUGINS_SAFE))
            .role(Role::Warning)
            .description(t(cx, PLUGINS_NO_START))
            .sticky()
            .action(t(cx, PLUGINS_SEE), move |_, cx| owner.update(cx, |_, cx| cx.emit(Request::Installed)))
            .action(t(cx, action), move |_, cx| rest.update(cx, |p, cx| p.resume(skip.clone(), cx)));
        let owner = cx.weak_entity();
        window.defer(cx, move |window, cx| {
            if let Some(host) = tweak_ui::widgets::Toasts::of(window, cx) {
                let handle = host.push(warning, cx);
                _ = owner.update(cx, |p, _| p.warning = Some(handle));
            }
        });
    }
}
