//! The search: a row per listed game and per title with a trainer the list does not hold, ranked as the user types.

use std::collections::{HashMap, HashSet};

use launchers::store_key;
use model::Ref;

use super::{
    Game, GameId, Library, by_name,
    game::{Title, title},
    rows::facts,
    store_of,
};

/// A row of the search.
pub struct Find {
    /// The listed game it opens; `None`: the record `at`, not installed.
    pub row: Option<GameId>,
    /// Its record, into `Library::catalog`; `None` for a listed game no catalog names.
    pub at: Option<usize>,
    pub name: String,
    /// The store as printed, or empty.
    pub store: String,
    /// Lower case: the name, then each of the title's other names and those of the titles its install stands for, a line
    /// each.
    pub search: String,
}

impl Library {
    /// The search's rows by name: each listed game, then for each other title with a trainer its Steam record, else
    /// its first with a trainer. A title with a record of a listed install is that install's: the game stands for it.
    pub fn finds(&self) -> Vec<Find> {
        let mut at_of: HashMap<&Ref, _> = self.games.iter().filter_map(|game| Some((game.record_id()?, None))).collect();
        let mut listed_titles = self.games.iter().filter_map(|game| game.record.as_deref().map(title)).collect();
        let held = self.aliases(&listed_titles);
        listed_titles.extend(held.values().flatten().map(|record| title(record)));
        let steam = |at: usize| self.catalog[at].store_ids.iter().any(|id| id.steam_app().is_some());
        // Catalog order preserves sorted runs that iterating the hash map would scramble.
        let mut titles = HashMap::new();
        let mut editions = Vec::new();
        for (at, record) in self.catalog.iter().enumerate() {
            if let Some(slot) = at_of.get_mut(&record.id) {
                *slot = Some(at);
            } else if record.trainer.is_some() && !listed_titles.contains(&title(record)) {
                let slot = titles.entry(title(record)).or_insert_with(|| {
                    editions.push(at);
                    editions.len() - 1
                });
                let best = &mut editions[*slot];
                if steam(at) && !steam(*best) {
                    *best = at;
                }
            }
        }
        let row = |game: &Game| {
            let record = game.record.as_deref();
            // Its launcher's install names it, as when the row was made; a picked one only when there is none.
            let local = game.launcher_install().or(game.install.as_ref()).or(game.other.as_ref());
            let name = facts::name(record, local.map(|found| &found.install));
            let mut text = game.search.clone();
            if let Some(record) = record {
                append_terms(&mut text, record);
            }
            for other in held.get(&game.id).into_iter().flatten() {
                text.push('\n');
                text.push_str(&other.name.to_lowercase());
                append_terms(&mut text, other);
            }
            let store = game.store.as_deref().map(str::to_owned).or_else(|| record.map(store_of)).unwrap_or_default();
            Find { row: Some(game.id.clone()), at: record.and_then(|record| at_of[&record.id]), name, store, search: text }
        };
        let unlisted = editions.into_iter().map(|at| {
            let record = &self.catalog[at];
            let mut search = record.name.to_lowercase();
            append_terms(&mut search, record);
            Find { row: None, at: Some(at), name: record.name.clone(), store: store_of(record), search }
        });
        let mut finds: Vec<Find> = self.games.iter().map(|game| row(game)).chain(unlisted).collect();
        finds.sort_by(|a, b| by_name(&a.search, &b.search).then(a.at.cmp(&b.at)));
        finds
    }

    fn aliases(&self, listed: &HashSet<Title>) -> HashMap<&GameId, Vec<&model::Game>> {
        let mut installs = HashMap::<_, Vec<(&GameId, _)>>::new();
        for game in &self.games {
            for (own, id) in game.launcher_ids() {
                // Many matches on one row can name the same launcher.
                let bucket = installs.entry(store_key(id.as_str())).or_default();
                if bucket.last().is_none_or(|&(last, ..)| last != &game.id) {
                    bucket.push((&game.id, own));
                }
            }
        }
        let mut held = HashMap::<&GameId, Vec<&model::Game>>::new();
        let mut owners = HashSet::new();
        'records: for record in self.catalog.iter().filter(|record| !listed.contains(&title(record))) {
            if let Some(id) = self.row_of(&record.id) {
                held.entry(id).or_default().push(record);
                continue;
            }
            owners.clear();
            let mut first = None;
            let candidates = record.store_ids.iter().filter_map(|id| installs.get(store_key(id.as_str()).as_ref()));
            for &(id, own) in candidates.flatten() {
                if owners.contains(id) || !launchers::same_version_file(record, own) {
                    continue;
                }
                // Two copies of one title may share an edition's name. Two different titles must not.
                let owner = title(own);
                if *first.get_or_insert(owner) != owner {
                    continue 'records;
                }
                owners.insert(id);
            }
            for &id in &owners {
                held.entry(id).or_default().push(record);
            }
        }
        held
    }
}

fn append_terms(search: &mut String, record: &model::Game) {
    for term in &record.terms {
        search.push('\n');
        search.push_str(&term.to_lowercase());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_leading_the_does_not_count_in_the_order() {
        let mut names = ["the witcher 3", "theme hospital", "tetris", "the forest", "witcher"];
        names.sort_by(|a, b| by_name(a, b));
        assert_eq!(names, ["the forest", "tetris", "theme hospital", "witcher", "the witcher 3"]);
    }
}
