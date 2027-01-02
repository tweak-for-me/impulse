//! Installed games, found through each launcher's own records.

mod anti_cheat;
mod command;
mod custom;
mod discover;
mod matching;
mod pages;
mod paths;
mod registry;
mod shortcut;
mod start;
mod stores;
#[cfg(test)]
mod tests;
mod version;

use std::time::Instant;

use model::{Game, Install, Match};

pub use custom::{edition, install, owners};
pub use matching::{apart, same_install, same_version_file, store_key};
pub use pages::{page, store_links};
pub use shortcut::shortcut;
pub use start::start;
pub use stores::{
    Store,
    steam::{cover as steam_cover, hero as steam_hero},
    store_icon, store_name,
};

/// An install, with the catalog's records it is: the first is the one shown; none when no record names it.
#[derive(Clone, Debug)]
pub struct Found {
    pub install: Install,
    pub matches: Vec<Match>,
    /// With no match: the version file, missing or unreadable here, of a record with a trainer. A native Linux build has none.
    pub unread: Option<String>,
}

/// Every launcher's installs, with the records of `games` each is (blocking: registry and file reads).
pub fn scan(games: &[Game]) -> Vec<Found> {
    let by_store_id = matching::index_by_store_id(games);
    let found = discover::discover();
    let probed = discover::probe(&found, games, &by_store_id);
    let builds = Instant::now();
    let out = matching::launched(games, &by_store_id, &found.installs, &probed);
    log::debug!("builds: {} installs read in {:?}", out.len(), builds.elapsed());
    out
}
