use client::plugins::{Entry, Problem, Standing};
use gpui_kit::{AnyElement, ClipboardItem, Context, IntoElement, Window};
use i18n::Arg;
use model::Installed;
use tweak_ui::{
    Role,
    widgets::{Press, Size, Variant, button, callout},
};

use super::{
    super::{Request, next, problem},
    Browse,
    page::date,
};
use crate::ui::{
    assets::Icon,
    dialog::Kept,
    key::*,
    text::{lately_said, t, tf, why},
};

impl Browse {
    pub(super) fn notice(
        &self,
        entry: &Entry,
        installed: Option<&Installed>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        let client = self.plugins.read(cx).client();
        let id = entry.id.clone();
        let problem = match &entry.standing {
            Standing::Withdrawn(w) => Some(Problem::Withdrawn(w.clone())),
            _ if let Some(failure) = self.failure(&id) => Some(failure.clone()),
            Standing::NeedsNewer { needs, older } => Some(Problem::NeedsNewer { needs: needs.clone(), older: older.clone() }),
            _ => None,
        };
        if let Some(issue) = problem {
            let (mut title, mut detail) = problem::explain(&issue, &client.here().version.to_string(), cx);
            if let Standing::Withdrawn(w) = &entry.standing
                && let Some(plugin) = installed
            {
                let day = w.date.map(|d| date(d, cx)).unwrap_or_else(|| t(cx, PLUGINS_NO_DATE));
                title = tf(
                    cx,
                    PLUGINS_WITHDRAWN,
                    &[("repo", Arg::Str(entry.repository())), ("version", Arg::Str(&plugin.version)), ("date", Arg::Str(&day))],
                );
                if self.overview.row(&id).is_some_and(|r| r.turned_off.is_some()) {
                    detail = problem::turned_off(&w.reason, cx);
                }
            }
            if installed.is_some() && matches!(issue, Problem::Broken { .. } | Problem::Offline { .. }) {
                title = tf(cx, PLUGINS_FAILED_UPDATE, &[("version", Arg::Str(&entry.release(client.here()).version.to_string()))]);
            }
            let warning = matches!(issue, Problem::NeedsNewer { .. });
            let mut box_ = callout(if warning { Role::Warning } else { Role::Danger }, title).description(detail).glyph(Icon::Warn.path());
            let version = entry.release(client.here()).version.to_string();
            let mut actions = Vec::new();
            let retry = || self.offer(entry.from(), entry.repository(), version.clone(), t(cx, PLUGINS_TRY_AGAIN), cx).into_any_element();
            if matches!(entry.standing, Standing::Withdrawn(_)) && installed.is_some() {
                let plugin = id.clone();
                actions.push(
                    button("approved", t(cx, PLUGINS_SEE_APPROVED), Variant::Outline, Role::Neutral, Size::Sm, cx)
                        .on_press(cx.listener(move |v, _, w, cx| v.open(&plugin, Some(super::super::opened::APPROVED), w, cx)))
                        .into_any_element(),
                );
            }
            if matches!(issue, Problem::Withdrawn(_) | Problem::Refused(_) | Problem::Differs { .. }) {
                let (why, file) = match &issue {
                    Problem::Refused(r) => ("refused", r.mistakes.first().map(client::plugins::fault_location)),
                    Problem::Differs { .. } => ("digest", None),
                    _ => ("withdrawn", None),
                };
                let location = file.map(|at| format!("{at}: ")).unwrap_or_default();
                let reported = installed.filter(|_| matches!(entry.standing, Standing::Withdrawn(_))).map_or(&version, |p| &p.version);
                let report = format!("{location}{} {reported}: {why}", entry.id.plugin_id().unwrap_or_default());
                let plugin = installed.map(|p| p.id.clone());
                actions.push(
                    button("copy", t(cx, PLUGINS_REPORT), Variant::Ghost, Role::Neutral, Size::Sm, cx)
                        .on_press(cx.listener(move |v, _, _, cx| {
                            let owner = v.plugins.read(cx);
                            let mut report = report.clone();
                            if let Some(p) = plugin.as_ref().and_then(|id| owner.installed(id)) {
                                report.push('\n');
                                report.push_str(&owner.client().report(p));
                            }
                            cx.write_to_clipboard(ClipboardItem::new_string(report));
                        }))
                        .into_any_element(),
                );
            }
            match issue {
                Problem::NeedsNewer { older, .. } => {
                    actions.push(
                        button("app", t(cx, PLUGINS_CHECK_APP), Variant::Solid, Role::Accent, Size::Sm, cx)
                            .on_press(cx.listener(|v, _, _, cx| v.plugins.update(cx, |_, cx| cx.emit(Request::CheckApp))))
                            .into_any_element(),
                    );
                    if let Some(version) = older {
                        let label = tf(cx, PLUGINS_OLDER, &[("version", Arg::Str(&version.to_string()))]);
                        actions.push(self.offer(entry.from(), entry.repository(), version.to_string(), label, cx).into_any_element());
                    }
                }
                Problem::Withdrawn(_) | Problem::NotHere { .. } | Problem::Refused(_) => {}
                Problem::Differs { .. } => {
                    let address = entry.from().clone();
                    let client = client.clone();
                    actions.insert(
                        0,
                        button("reread", t(cx, PLUGINS_AGAIN), Variant::Solid, Role::Accent, Size::Sm, cx)
                            .on_press(cx.listener(move |v, _, _, cx| {
                                let (client, address) = (client.clone(), address.clone());
                                v.problem = None;
                                cx.notify();
                                blocking::unblock(move || client.check_one(&address)).detach();
                            }))
                            .into_any_element(),
                    );
                }
                Problem::NoSpace { .. } => {
                    actions.push(
                        button("storage", t(cx, PLUGINS_SEE_SPACE), Variant::Outline, Role::Accent, Size::Sm, cx)
                            .on_press(cx.listener(|v, _, w, cx| {
                                v.dialog.close(w, cx);
                                v.plugins.update(cx, |_, cx| cx.emit(Request::Resources));
                            }))
                            .into_any_element(),
                    );
                    actions.push(retry());
                }
                _ => actions.push(retry()),
            }
            box_ = box_.actions(actions);
            return Some(box_.into_any_element());
        }
        if let Some(offer) = installed.and_then(|p| next::offer(&self.plugins, p, self.shot, &self.next, window, cx)) {
            return Some(offer.into_any_element());
        }
        if self.offline() {
            return Some(
                callout(Role::Neutral, t(cx, PLUGINS_OFFLINE))
                    .description(t(cx, PLUGINS_OFFLINE_DETAIL))
                    .glyph(Icon::CloudOff.path())
                    .into_any_element(),
            );
        }
        if let Some(repo) = self.overview.repositories.iter().find(|r| r.address == *entry.from() && r.contact.silent.is_some()) {
            let mut notice = callout(Role::Warning, t(cx, PLUGINS_STALE)).glyph(Icon::Warn.path()).action(self.retry(cx));
            if let Some(when) = repo.contact.read.and_then(|read| lately_said(cx, read / 1000)) {
                notice = notice.description(tf(cx, PLUGINS_SOURCE_STALE, &[("when", Arg::Str(&when))]));
            }
            return Some(notice.into_any_element());
        }
        self.plugins.read(cx).failure().map(|f| callout(Role::Danger, why(cx, f)).into_any_element())
    }
}
