use client::plugins::Problem;
use gpui_kit::{App, SharedString};
use i18n::Arg;
use model::{Failure, FailureKind, Mistake, Wrong};

use crate::ui::{
    key::*,
    text::{sized, t, tf, why},
};

pub(super) fn mistake(m: &Mistake, cx: &App) -> SharedString {
    let (location, message) = diagnosis(m, cx);
    format!("{location}: {message}").into()
}

pub(super) fn diagnosis(m: &Mistake, cx: &App) -> (SharedString, SharedString) {
    let location =
        m.at.map(|(line, col)| {
            tf(cx, PLUGINS_FILE_AT, &[("file", Arg::Str(&m.file)), ("line", Arg::Num(line.into())), ("column", Arg::Num(col.into()))])
        })
        .unwrap_or_else(|| m.file.clone().into());
    let message = match &m.what {
        Wrong::Said(s) => SharedString::from(s.clone()),
        Wrong::Field { name, near: None } => tf(cx, PLUGINS_FIELD, &[("field", Arg::Str(name))]),
        Wrong::Field { name, near: Some(near) } => tf(cx, PLUGINS_FIELD_HINT, &[("field", Arg::Str(name)), ("near", Arg::Str(near))]),
    };
    (location, message)
}

pub(super) fn turned_off(reason: &str, cx: &App) -> SharedString {
    tf(cx, PLUGINS_WITHDRAWN_REASON, &[("reason", Arg::Str(reason.trim_end_matches('.')))])
}

/// Why an installed plugin does not work; `ran`: it opened, and failed later.
pub(super) fn unopened(failure: &Failure, ran: bool, cx: &App) -> SharedString {
    match failure.kind {
        FailureKind::Unsupported => t(cx, PLUGINS_UPGRADE),
        FailureKind::Refused if failure.message.is_none() => t(cx, if ran { PLUGINS_PART_FAILED } else { PLUGINS_DISABLED }),
        _ => why(cx, failure),
    }
}

pub(super) fn explain(problem: &Problem, current: &str, cx: &App) -> (SharedString, SharedString) {
    match problem {
        Problem::Offline { host } => (t(cx, PLUGINS_FAIL_NETWORK), tf(cx, PLUGINS_AWAY, &[("host", Arg::Str(host))])),
        Problem::Broken { done, total, .. } => {
            let done = match total.filter(|&n| n > 0) {
                Some(n) => tf(cx, PLUGINS_PERCENT, &[("count", Arg::Num((*done as f64 * 100. / n as f64).round()))]),
                None => sized(cx, *done),
            };
            (t(cx, PLUGINS_FAILED), tf(cx, PLUGINS_INTERRUPTED, &[("done", Arg::Str(&done))]))
        }
        Problem::Differs { .. } => (t(cx, PLUGINS_FAIL_HASH), t(cx, PLUGINS_BAD_FILE)),
        Problem::Refused(r) => {
            (t(cx, PLUGINS_FAIL_MANIFEST), r.mistakes.first().map(|m| mistake(m, cx)).unwrap_or_else(|| why(cx, &r.failure)))
        }
        Problem::NoSpace { drive, needed, free } => (
            tf(cx, PLUGINS_NO_SPACE, &[("drive", Arg::Str(drive))]),
            tf(cx, PLUGINS_SPACE, &[("needed", Arg::Str(&sized(cx, *needed))), ("free", Arg::Str(&sized(cx, *free)))]),
        ),
        Problem::NeedsNewer { needs, older } => (
            tf(cx, PLUGINS_NEEDS_APP, &[("version", Arg::Str(&needs.to_string())), ("current", Arg::Str(current))]),
            older.as_ref().map(|o| tf(cx, PLUGINS_NEEDS_APP_OLDER, &[("version", Arg::Str(&o.to_string()))])).unwrap_or_default(),
        ),
        Problem::Withdrawn(w) => (t(cx, PLUGINS_WITHDRAWN_LABEL), w.reason.clone().into()),
        _ => (t(cx, PLUGINS_FAILED), why(cx, &problem.clone().into())),
    }
}
