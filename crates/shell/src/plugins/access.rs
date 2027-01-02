use gpui_kit::{
    App, Div, SharedString,
    component::{h_flex, v_flex},
    prelude::*,
};
use i18n::{Arg, Key};
use model::{
    OWN_DATA,
    automation::*,
    extensions::Slot,
    market::{Access, Grant, Part, Place},
};
use tweak_ui::{
    Role, Text, tokens,
    widgets::{Callout, badge, callout, icon, text},
};

use super::adds;
use crate::ui::{
    assets::Icon,
    key::*,
    text::{sized, t, tf},
};

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Weight {
    Changes,
    Sees,
    Connects,
    Also,
    Keeps,
}
use Weight::*;

fn order(rows: &mut [(Weight, SharedString)], sends: bool) {
    rows.sort_by_key(|(w, _)| (sends && *w != Sees, *w));
}

fn permission(id: &str) -> Option<(Weight, Key)> {
    Some(match id {
        READ_RUN => (Sees, ACCESS_READ_RUN),
        READ_GAME => (Sees, ACCESS_READ_GAME),
        READ_GAMES => (Sees, ACCESS_READ_GAMES),
        READ_SHEET => (Sees, ACCESS_READ_SHEET),
        READ_VALUES => (Sees, ACCESS_READ_VALUES),
        READ_MAP => (Sees, ACCESS_READ_MAP),
        READ_PLAYER => (Sees, ACCESS_READ_PLAYER),
        READ_SETTINGS => (Sees, ACCESS_READ_SETTINGS),
        RUN_LIVE => (Sees, ACCESS_EVENT_LIVE),
        model::automation::RUN_ENDED => (Sees, ACCESS_EVENT_END),
        PIN_FOUND => (Sees, ACCESS_EVENT_PIN),
        WRITE_RUN => (Changes, ACCESS_RUN),
        WRITE_FAVORITE => (Changes, ACCESS_WRITE_FAVORITE),
        WRITE_SELECTION => (Changes, ACCESS_WRITE_SELECTION),
        WRITE_COLLECTION => (Changes, ACCESS_WRITE_COLLECTION),
        WRITE_VALUE => (Changes, ACCESS_WRITE_VALUE),
        WRITE_FOUND => (Changes, ACCESS_WRITE_FOUND),
        WRITE_SETTING => (Changes, ACCESS_WRITE_SETTING),
        "background" => (Also, ACCESS_BACKGROUND),
        "storage" => (Keeps, ACCESS_STORAGE),
        _ => return None,
    })
}

/// What a permission lets it see, as a line that stands alone: under "It sees" the verb is the heading's.
fn sentence(key: Key) -> Key {
    match key {
        ACCESS_READ_RUN => ACCESS_SEES_RUN,
        ACCESS_READ_GAME => ACCESS_SEES_GAME,
        ACCESS_READ_GAMES => ACCESS_SEES_GAMES,
        ACCESS_READ_SHEET => ACCESS_SEES_SHEET,
        ACCESS_READ_VALUES => ACCESS_SEES_VALUES,
        ACCESS_READ_MAP => ACCESS_SEES_MAP,
        ACCESS_READ_PLAYER => ACCESS_SEES_PLAYER,
        ACCESS_READ_SETTINGS => ACCESS_SEES_SETTINGS,
        other => other,
    }
}

fn grant(grant: &Grant, cx: &App) -> (Weight, SharedString) {
    match grant {
        Grant::Host(host) => (Connects, tf(cx, ACCESS_HOSTS, &[("hosts", Arg::Str(host))])),
        Grant::Link(host) => (Also, tf(cx, ACCESS_LINKS, &[("hosts", Arg::Str(host))])),
        Grant::Permission(id) => match permission(id) {
            Some((w, ACCESS_STORAGE)) => (w, tf(cx, ACCESS_STORAGE, &[("size", Arg::Str(&sized(cx, OWN_DATA)))])),
            Some((w, key)) => (w, t(cx, key)),
            None => (Sees, id.clone().into()),
        },
    }
}

fn implicit(part: &Part) -> Option<Key> {
    match part.place {
        Place::Slot(Slot::Tables) => Some(ACCESS_TABLE),
        Place::Slot(Slot::Search) => Some(ACCESS_QUERY),
        Place::Slot(Slot::Autofind) => Some(ACCESS_FOUND),
        _ => None,
    }
}

pub(super) fn subjects(a: &model::Approval, cx: &App) -> String {
    let read = a.access.permissions.iter().filter_map(|id| permission(id).map(|(_, key)| key));
    let mut data = Vec::new();
    for key in read.chain(a.parts.iter().filter_map(implicit)) {
        let topic = match key {
            ACCESS_READ_GAME => ACCESS_DATA_GAME,
            ACCESS_READ_GAMES => ACCESS_DATA_GAMES,
            ACCESS_READ_RUN | ACCESS_EVENT_LIVE | ACCESS_EVENT_END => ACCESS_DATA_RUN,
            ACCESS_READ_SHEET => ACCESS_DATA_SHEET,
            ACCESS_READ_VALUES => ACCESS_DATA_VALUES,
            ACCESS_READ_MAP => ACCESS_DATA_MAP,
            ACCESS_READ_PLAYER => ACCESS_DATA_PLAYER,
            ACCESS_READ_SETTINGS => ACCESS_DATA_SETTINGS,
            ACCESS_EVENT_PIN | ACCESS_FOUND => ACCESS_DATA_PINS,
            ACCESS_TABLE => ACCESS_DATA_TABLE,
            ACCESS_QUERY => ACCESS_DATA_QUERY,
            _ => continue,
        };
        if !data.contains(&topic) {
            data.push(topic);
        }
    }
    data.into_iter().map(|k| t(cx, k)).collect::<Vec<_>>().join(", ")
}

pub(super) struct Scope {
    rows: Vec<(Weight, SharedString)>,
    hosts: String,
    pub search_only: bool,
}

impl Scope {
    pub fn of(access: &Access, parts: &[Part], cx: &App) -> Self {
        let rows = access.grants().iter().map(|g| grant(g, cx)).collect();
        Self::with(rows, access, parts, cx)
    }

    /// Its lines under no heading that says "It sees", the hosts in one.
    pub fn alone(access: &Access, parts: &[Part], cx: &App) -> Self {
        let line = |g: &Grant| match g {
            Grant::Permission(id) if let Some((Sees, key)) = permission(id) => (Sees, t(cx, sentence(key))),
            g => grant(g, cx),
        };
        let joined = |hosts: &[String]| if hosts.is_empty() { vec![] } else { vec![hosts.join(", ")] };
        let said = Access { hosts: joined(&access.hosts), links: joined(&access.links), ..access.clone() };
        Self::with(said.grants().iter().map(line).collect(), access, parts, cx)
    }

    fn with(mut rows: Vec<(Weight, SharedString)>, access: &Access, parts: &[Part], cx: &App) -> Self {
        let mut search_only = true;
        for key in parts.iter().filter_map(implicit) {
            search_only &= key == ACCESS_TABLE;
            let row = (Sees, t(cx, key));
            if !rows.contains(&row) {
                rows.push(row);
            }
        }
        order(&mut rows, !access.hosts.is_empty());
        search_only &= rows.iter().filter(|(w, _)| matches!(w, Sees | Changes)).count() == 1
            && parts.iter().any(|p| implicit(p) == Some(ACCESS_TABLE));
        Self { rows, hosts: access.hosts.join(", "), search_only }
    }

    pub fn sends(&self) -> bool {
        !self.hosts.is_empty() && self.rows.iter().any(|(w, _)| *w == Sees)
    }

    pub fn warning(&self, reads: &str, update: bool, cx: &App) -> Callout {
        let note = |role, icon: Icon, words| callout(role, "").glyph(icon.path()).description(words);
        let change = self.rows.iter().find(|(w, _)| *w == Changes).map(|(_, label)| label);
        if self.sends() {
            if self.search_only && !update {
                return note(Role::Info, Icon::External, t(cx, ACCESS_SEARCH_OUT));
            }
            let title = if update { PLUGINS_UPDATE_MORE } else { ACCESS_SUM_SENDS };
            return callout(Role::Warning, t(cx, title)).glyph(Icon::Warn.path()).description(tf(
                cx,
                ACCESS_SUM_SENDS_WHAT,
                &[("what", Arg::Str(reads)), ("hosts", Arg::Str(&self.hosts))],
            ));
        }
        if let Some(change) = change {
            let title = if !self.hosts.is_empty() {
                return callout(Role::Neutral, change.clone()).glyph(Icon::Edit.path()).description(tf(
                    cx,
                    ACCESS_HOSTS,
                    &[("hosts", Arg::Str(&self.hosts))],
                ));
            } else if reads.is_empty() {
                tf(cx, ACCESS_SUM_CHANGES, &[("what", Arg::Str(change))])
            } else {
                tf(cx, ACCESS_SUM_BOTH, &[("what", Arg::Str(change)), ("reads", Arg::Str(reads))])
            };
            return note(Role::Neutral, Icon::Edit, title);
        }
        let title = if !reads.is_empty() {
            tf(cx, ACCESS_SUM_SEES, &[("what", Arg::Str(reads))])
        } else if !self.hosts.is_empty() {
            tf(cx, ACCESS_HOSTS, &[("hosts", Arg::Str(&self.hosts))])
        } else if let Some((_, first)) = self.rows.first() {
            first.clone()
        } else {
            t(cx, ACCESS_SUM_EMPTY)
        };
        note(Role::Neutral, if self.rows.is_empty() { Icon::Check } else { Icon::Eye }, title)
    }

    pub fn spoken(&self, parts: &[Part], cx: &App) -> String {
        let mut words = Vec::new();
        if self.sends() {
            words.push(t(cx, ACCESS_SUM_SENDS));
        } else if self.rows.is_empty() {
            words.push(t(cx, ACCESS_NONE));
        }
        words.extend(self.rows.iter().map(|(_, line)| line.clone()));
        words.extend(adds::labels(parts, cx).into_iter().map(|(_, label)| label));
        words.join(". ")
    }

    pub fn lines(&self, cx: &App) -> Div {
        column(cx)
            .when(self.rows.is_empty(), |col| col.child(line(Icon::Check, t(cx, ACCESS_NONE), false, cx)))
            .children(self.rows.iter().map(|(w, title)| detail(*w, title.clone(), self.sends(), cx)))
    }

    pub fn grid(&self, cx: &App) -> Div {
        if self.rows.is_empty() {
            return self.lines(cx);
        }
        let tk = tokens(cx);
        let lines = self
            .rows
            .iter()
            .map(|(w, title)| detail(*w, title.clone(), self.sends(), cx))
            .chain(self.hosts.is_empty().then(|| line(Icon::Check, t(cx, PLUGINS_NO_CONNECTIONS), false, cx)));
        h_flex().flex_wrap().items_start().children(lines.enumerate().map(|(i, cell)| {
            cell.w(gpui_kit::relative(0.5)).py(tk.u(1.25)).when_else(i % 2 == 0, |cell| cell.pr(tk.u(3.)), |cell| cell.pl(tk.u(3.)))
        }))
    }

    pub fn columns(&self, approval: &model::Approval, cx: &App) -> Div {
        let parts = &approval.parts;
        let group = |w, key| {
            let mut rows = self.rows.iter().filter(|(weight, _)| *weight == w || (w == Also && *weight == Keeps)).peekable();
            rows.peek()?;
            let title = if w == Sees && self.sends() { tf(cx, ACCESS_GROUP_SENDS, &[("host", Arg::Str(&self.hosts))]) } else { t(cx, key) };
            Some(grouped(title, cx).children(rows.map(|(w, label)| detail(*w, label.clone(), self.sends(), cx))))
        };
        let changes = group(Changes, ACCESS_GROUP_CHANGES);
        let sees = || group(Sees, ACCESS_GROUP_SEES);
        let mut left = column(cx);
        let mut right = column(cx);
        if self.search_only && self.sends() {
            let sites = approval.access.hosts.iter().map(|site| line(Icon::External, site.clone().into(), false, cx));
            left = left.child(grouped(t(cx, ACCESS_GROUP_CONNECTS), cx).children(sites));
        } else if self.sends() {
            left = left.children(sees()).children(changes);
        } else {
            let split = changes.is_some();
            left = left.children(changes).children(group(Connects, ACCESS_GROUP_CONNECTS));
            if split { right = right.children(sees()) } else { left = left.children(sees()) }
        }
        right = right
            .children(group(Also, ACCESS_GROUP_ALSO))
            .when(!parts.is_empty(), |r| r.child(grouped(t(cx, PLUGINS_ADDS), cx).children(adds::parts(parts, cx))));
        if self.rows.is_empty() {
            return right;
        }
        h_flex().items_start().gap(tokens(cx).u(4.)).child(left).child(right)
    }
}

fn column(cx: &App) -> Div {
    v_flex().flex_1().min_w_0().gap(tokens(cx).u(2.))
}

pub(super) fn grouped(label: SharedString, cx: &App) -> Div {
    v_flex().gap(tokens(cx).u(1.5)).child(text(Text::Eyebrow, label, cx).text_color(tokens(cx).color.text_3))
}

pub(super) fn line(glyph: Icon, title: SharedString, warn: bool, cx: &App) -> Div {
    let tk = tokens(cx);
    h_flex()
        .items_start()
        .gap(tk.u(2.))
        .child(icon(glyph.path(), 13., if warn { tk.color.warning.ink } else { tk.color.text_2 }).mt(tk.u(0.5)))
        .child(text(Text::Hint, title, cx).min_w_0().flex_1())
}
fn detail(w: Weight, title: SharedString, sends: bool, cx: &App) -> Div {
    let warning = w == Sees && sends;
    let glyph = match w {
        Sees if warning => Icon::Warn,
        Sees => Icon::Eye,
        Changes => Icon::Edit,
        Connects => Icon::External,
        Also => Icon::Info,
        Keeps => Icon::Save,
    };
    line(glyph, title, warning, cx)
}
pub(super) fn changes(access: &model::market::Change<Grant>, parts: &model::market::Change<Part>, full: bool, cx: &App) -> Div {
    let host = |g: &Grant| matches!(g, Grant::Host(_));
    let sends = access.new.iter().chain(&access.same).any(host);
    let mut col = column(cx);
    let mut reads = false;
    for (title, grants, items) in [
        (PLUGINS_GROUP_NEW, &access.new, &parts.new),
        (PLUGINS_GROUP_BEFORE, &access.same, &parts.same),
        (PLUGINS_GROUP_REMOVED, &access.gone, &parts.gone),
    ] {
        let mut rows: Vec<_> = grants.iter().map(|g| grant(g, cx)).collect();
        rows.extend(items.iter().filter_map(implicit).map(|k| (Sees, t(cx, k))));
        let new = title == PLUGINS_GROUP_NEW;
        if new {
            reads = rows.iter().any(|(w, _)| *w == Sees);
        } else if !full && title == PLUGINS_GROUP_BEFORE {
            // A new destination can receive existing reads, and a new read can go to existing hosts.
            let connects = access.new.iter().any(host);
            rows.retain(|(w, _)| (*w == Sees && connects) || (*w == Connects && reads));
        }
        if rows.is_empty() {
            continue;
        }
        let warn = sends && title != PLUGINS_GROUP_REMOVED;
        order(&mut rows, warn);
        col = col.child(
            grouped(t(cx, title), cx).children(
                rows.into_iter()
                    .map(|(w, label)| detail(w, label, warn, cx).when(new, |row| row.child(badge(t(cx, PLUGINS_NEW), Role::Accent)))),
            ),
        );
    }
    if parts.new.is_empty() && parts.gone.is_empty() && (!full || parts.same.is_empty()) {
        return col;
    }
    let title = if full || !parts.gone.is_empty() { PLUGINS_GROUP_PARTS } else { PLUGINS_NEW_PARTS };
    let mut part_list = grouped(t(cx, title), cx);
    for (group, mark) in
        [(&parts.new, Some((PLUGINS_NEW, Role::Accent))), (&parts.same, None), (&parts.gone, Some((PLUGINS_GONE, Role::Neutral)))]
    {
        if full || mark.is_some() {
            part_list = part_list.children(group.iter().map(|p| {
                line(adds::glyph(&p.place), adds::label(p, cx), false, cx)
                    .when_some(mark, |row, (key, role)| row.child(badge(t(cx, key), role)))
            }));
        }
    }
    col.child(part_list)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn every_operation_has_an_access_sentence() {
        for id in PERMISSIONS {
            assert!(permission(id).is_some(), "{id}");
        }
        assert_eq!(permission("write.run").unwrap().1, ACCESS_RUN);
    }

    #[test]
    fn writes_lead_local_access_but_what_can_leave_the_pc_comes_first() {
        gpui_kit::TestAppContext::single().update(|cx| {
            cx.set_global(crate::ui::text::Texts::new(i18n::Language::english(), &[], &[]));
            let mut access = Access::default();
            access.permissions.extend([READ_GAME.into(), "write.run".into(), "write.selection".into()]);
            let local = Scope::of(&access, &[], cx);
            assert_eq!(local.rows[0].1, t(cx, ACCESS_RUN));
            assert!(local.rows[1].1.contains("full-screen home"));
            access.hosts.push("one.example".into());
            let online = Scope::of(&access, &[], cx);
            assert_eq!(online.rows[0].1, t(cx, ACCESS_READ_GAME));
            assert_eq!(online.rows[1].1, t(cx, ACCESS_RUN));
        });
    }

    #[test]
    fn search_access_cannot_hide_a_second_read_or_a_destination() {
        gpui_kit::TestAppContext::single().update(|cx| {
            cx.set_global(crate::ui::text::Texts::new(i18n::Language::english(), &[], &[]));
            let finder = Part { id: "tables".into(), title: "Tables".into(), description: None, place: Place::Slot(Slot::Tables) };
            let mut access = Access::default();
            access.hosts.push("first.example".into());
            let scope = Scope::of(&access, std::slice::from_ref(&finder), cx);
            assert!(scope.search_only && scope.sends());
            access.permissions.push(READ_PLAYER.into());
            access.hosts.push("second.example".into());
            let scope = Scope::of(&access, &[finder], cx);
            assert!(!scope.search_only && scope.sends());
            assert_eq!(scope.hosts, "first.example, second.example");
            assert_eq!(scope.rows.iter().filter(|r| r.0 == Sees).count(), 2);
        });
    }
}
