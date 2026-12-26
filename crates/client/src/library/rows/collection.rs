//! One launcher install may contain several independently playable titles.

use std::{
    collections::{BTreeSet, HashMap},
    mem,
    path::Path,
};

use launchers::Found;
use model::{Install, Origin, Ref, normalize_folder};

use super::picked::Pick;
use crate::library::{
    GameId, Library, Links, Picked, Selections, executable,
    game::{store_ids, title},
};

/// A proven folder move includes temporarily missing members, not just the files readable today.
pub(super) fn relocate(members: &mut BTreeSet<GameId>, moves: &mut Vec<(GameId, GameId)>) {
    if moves.is_empty() {
        return;
    }
    let mut moved = Vec::new();
    for member in mem::take(members) {
        if let Some((_, new)) = moves.iter().find(|(old, _)| member.collection() == Some(old.as_str())) {
            let id = member.at_install(new);
            members.insert(id.clone());
            moved.push((member, id));
        } else {
            members.insert(member);
        }
    }
    moves.extend(moved);
}

/// The scan ranks records best first. Keep that order within each title and for the old install's default.
pub(super) fn split(
    mut found: Found,
    all: &[model::Game],
    records: &HashMap<&Ref, &model::Game>,
    picks: &mut [Pick],
    moves: &mut Vec<(GameId, GameId)>,
    members: &mut BTreeSet<GameId>,
) -> Vec<(GameId, Found)> {
    let base = GameId::of(&found.install);
    found.matches.retain(|m| records.contains_key(&m.record));
    let mut titles = found.matches.iter().map(|m| title(records[&m.record]));
    let Some(first) = titles.next() else { return vec![(base, found)] };
    if titles.all(|key| key == first) && !members.iter().any(|id| id.collection() == Some(base.as_str())) {
        return vec![(base, found)];
    }

    let mut rows = Vec::new();
    let mut at = HashMap::new();
    for matched in found.matches {
        let key = title(records[&matched.record]);
        let index = *at.entry(key).or_insert_with(|| {
            rows.push((base.member(key), Found { install: found.install.clone(), matches: Vec::new() }));
            rows.len() - 1
        });
        rows[index].1.matches.push(matched);
    }

    let mut default = |from: &GameId| {
        let Some(pick) = picks.iter_mut().find(|pick| pick.key == *from) else { return rows[0].0.clone() };
        if let Some(Origin::Picked(exe)) = pick.found.as_ref().map(|found| &found.install.origin)
            && let Some((id, record)) = member_running(exe, &found.install, &rows, records)
        {
            pick.rebind(record, all);
            return id.clone();
        }
        if let Some(record) = pick.record.as_ref().and_then(|id| records.get(id)) {
            return base.member(title(record));
        }
        if pick.record.is_none() {
            pick.rebind(records[&rows[0].1.matches[0].record], all);
        }
        rows[0].0.clone()
    };
    members.extend(rows.iter().map(|(id, _)| id.clone()));
    if let Some((old, to)) = moves.iter_mut().find(|(_, to)| *to == base) {
        *to = default(old);
    }
    moves.push((base.clone(), default(&base)));
    rows
}

/// The one member of `rows` a record names `exe` for, with that record.
fn member_running<'a>(
    exe: &Path,
    install: &Install,
    rows: &'a [(GameId, Found)],
    records: &HashMap<&Ref, &'a model::Game>,
) -> Option<(&'a GameId, &'a model::Game)> {
    let path = normalize_folder(exe);
    let file = executable::member_file(install, &path)?;
    let mut named = rows.iter().filter_map(|(id, row)| {
        let record = row.matches.iter().map(|matched| records[&matched.record]).find(|record| executable::names(record, file))?;
        Some((id, record))
    });
    let only = named.next()?;
    named.next().is_none().then_some(only)
}

impl Library {
    /// Move an old install's state once, not once per member.
    pub fn migrate(&mut self, picked: &mut Picked, links: &mut Links, selections: &mut Selections) {
        let mut moves = mem::take(&mut self.installs_moved);
        for (from, to) in &mut moves {
            if let Some(member) = self.heir(from, to, selections) {
                *to = member;
            }
        }
        self.installs_moved = moves;
        picked.moved(&self.picks_moved);
        let moved = |id: &GameId| self.moved_to(id).cloned();
        links.moved(moved);
        selections.moved(moved);
    }

    /// The member that takes the state of the old install `from` in place of `to`, the first: without a pick, of the
    /// title of the edition the user picked, there or not, else of the chosen trainer's.
    fn heir(&self, from: &GameId, to: &GameId, selections: &Selections) -> Option<GameId> {
        if from.collection().is_some() || self.picks_moved.contains_key(from) {
            return None;
        }
        let base = GameId::parse(to.collection()?)?;
        let lead = self.games.iter().find(|game| game.id == *to)?;
        let stores = [&lead.install, &lead.other].into_iter().flatten().flat_map(store_ids);
        let shared = |record: &model::Game| {
            record.store_ids.iter().any(|id| stores.clone().any(|store| id.as_str().eq_ignore_ascii_case(store.as_str())))
        };
        let edition = selections.edition(from).and_then(|file| {
            let mut named = self.catalog.iter().filter(|record| executable::names(record, file) && shared(record));
            let first = named.next()?;
            named.all(|record| title(record) == title(first)).then_some(first)
        });
        let chosen = || selections.in_use(from).and_then(|id| self.catalog.iter().find(|record| record.id == id));
        let record = edition.or_else(chosen)?;
        let member = base.member(title(record));
        let known =
            self.games.iter().any(|game| game.id == member) || self.catalog.iter().any(|game| title(game) == title(record) && shared(game));
        known.then_some(member)
    }
}
