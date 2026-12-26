//! Which of a catalog's records each install is.

#[cfg(test)]
pub(crate) mod tests;

use std::{borrow::Cow, cmp::Reverse, collections::HashMap, path::Path, time::Instant};

use model::{Game, Image, Install, Match, Ref, StoreId};

use crate::{
    Found, anti_cheat,
    paths::{present, same_path, start_exe, with_final_path},
    start,
    stores::ea,
    version,
};

/// One launcher install per record: of its store ids found, the one it lists first. An install whose record's version
/// file gives no build is none: the game is gone or no longer the one the record describes; a package's file that is
/// there but refuses reading is one, its build unknown. A record gives way to one with its version file that the
/// launcher names. Installs at one location are one: the first launcher's, so its id stays, with the others' folders; a
/// record another launcher there recorded starts through that one (`Match::via`). A `probed` one, there only for a
/// catalog, is one only with a record.
pub(crate) fn launched(games: &[Game], by_store_id: &ByStoreId, discovered: &[Install], probed: &[Install]) -> Vec<Found> {
    let installs: Vec<&Install> = discovered.iter().chain(probed).collect();
    let mut best = best(games, &installs, by_store_id);
    let mut first_at = HashMap::new();
    let lead: Vec<usize> = installs
        .iter()
        .enumerate()
        .map(|(at, install)| *first_at.entry(model::normalize_folder(&install.location)).or_insert(at))
        .collect();
    // Same location, same game: the lead keeps its own art and takes what is missing from the others.
    let mut donors = vec![Vec::new(); installs.len()];
    for (at, &lead) in lead.iter().enumerate().filter(|&(at, &lead)| lead != at) {
        donors[lead].push(installs[at]);
    }
    let mut matches = vec![Vec::new(); installs.len()];
    for game in games {
        if let Some(Best { at, mut matched, .. }) = best.remove(&game.id) {
            let own = installs[lead[at]].origin.store_id();
            // EA's installer records its games in other launchers' copies too: those are not the EA app's to start.
            let starts = |id: &StoreId| id.store() != ea::STORE.prefix && start::starts(id.store());
            matched.via = installs[at].origin.store_id().filter(|&id| Some(id) != own && starts(id)).cloned();
            matches[lead[at]].push((game, matched));
        }
    }
    let shown = |at: usize, matches: &[(&Game, Match)]| !matches.is_empty() || (at < discovered.len() && lead[at] == at);
    let started = Instant::now();
    let out: Vec<Found> = installs
        .iter()
        .zip(matches)
        .enumerate()
        .filter(|(at, (_, matches))| shown(*at, matches))
        .map(|(at, (install, matches))| {
            let exes: Vec<&str> = matches.iter().filter_map(|(game, _)| game.exe.as_deref()).collect();
            Found { install: settled(joined(install, &donors[at]), &exes), matches: ranked(matches) }
        })
        .collect();
    log::debug!("final paths and anti-cheat: {} installs read in {:?}", out.len(), started.elapsed());
    out
}

/// The install a record matches best.
struct Best {
    // The place of the install's store id among the record's own.
    rank: usize,
    // Which install.
    at: usize,
    matched: Match,
}

fn best<'a>(games: &'a [Game], installs: &[&Install], by_store_id: &ByStoreId<'a>) -> HashMap<&'a Ref, Best> {
    let mut best = HashMap::<&Ref, Best>::new();
    for (at, install) in installs.iter().enumerate() {
        // The launcher's own name for the game: which of the records sharing its store id it is.
        let label: Vec<String> = install.label.as_deref().map(words).into_iter().flatten().collect();
        let named = |game: &Game| !label.is_empty() && words(&game.name).eq(label.iter().cloned());
        let mut offer = |game: &'a Game, rank: usize| {
            if best.get(&game.id).is_some_and(|had| had.rank <= rank) {
                return;
            }
            let matched = matched(game, install);
            // A record naming no version file stays: another release of its title may have the trainer.
            let protected = || {
                let package = install.origin.store_id().is_some_and(|id| id.store() == "uwp");
                package && game.exe.as_deref().is_some_and(|exe| present(&install.location.join(exe)))
            };
            if matched.build.is_some() || game.exe.is_none() || protected() {
                best.insert(&game.id, Best { rank, at, matched });
            } else {
                log::debug!("{} {:?} @ {}: no build of its version file", game.id, install.origin, install.location.display());
            }
        };
        for id in store_ids(install) {
            for game in editions(id, by_store_id, &named) {
                let rank = game.store_ids.iter().position(|own| own.as_str().eq_ignore_ascii_case(id.as_str())).unwrap_or(usize::MAX);
                offer(game, rank);
            }
        }
        // Launchers whose ids no record has: a game is known by its version file there.
        let known: &dyn Fn(&Game) -> bool = match install.origin.store_id().map(StoreId::store) {
            Some("origin") => &ea::recognises,
            Some("amazon") => &named,
            _ => continue,
        };
        let there = |exe: &str| present(&install.location.join(exe));
        for game in games.iter().filter(|game| known(game) && game.exe.as_deref().is_some_and(there)) {
            offer(game, usize::MAX);
        }
    }
    best
}

/// The records of the store id `id`: a game's editions, or a collection's games. A record of the same files gives way to
/// the one `named` as the launcher names the game.
fn editions<'a>(id: &StoreId, by_store_id: &ByStoreId<'a>, named: &impl Fn(&Game) -> bool) -> impl Iterator<Item = &'a Game> {
    let editions = by_store_id.get(store_key(id.as_str()).as_ref()).map_or(&[][..], Vec::as_slice);
    let renamed = move |game: &Game| !named(game) && editions.iter().any(|other| named(other) && same_install(other, game, id));
    editions.iter().copied().filter(move |game| !renamed(game))
}

/// `install` with the art and folders it lacks, from the others at its location.
fn joined(install: &Install, others: &[&Install]) -> Install {
    let mut install = install.clone();
    for other in others {
        install.art.fill(&other.art);
        for folder in &other.alternates {
            if !install.alternates.iter().any(|had| same_path(had, folder)) {
                install.alternates.push(folder.clone());
            }
        }
    }
    install
}

/// An install's records, the shown one first.
fn ranked(mut matches: Vec<(&Game, Match)>) -> Vec<Match> {
    rank(&mut matches);
    matches.into_iter().map(|(_, matched)| matched).collect()
}

/// Best first: the one whose trainer knows the build, else one with a trainer; of several, one not retired, then the
/// newest, else the first in the catalog.
pub(crate) fn rank<'a>(matches: &mut [(&'a Game, Match)]) {
    let rank = |(game, matched): &(&'a Game, Match)| {
        let offer = game.trainer.as_ref();
        let known =
            offer.zip(matched.build).is_some_and(|(offer, build)| offer.builds.as_ref().is_some_and(|builds| builds.contains(&build)));
        Reverse((known, offer.map(|offer| (!offer.retired, offer.revision.as_deref()))))
    };
    matches.sort_by_key(rank);
}

/// What `game` reads of `install`: its version file's stamp there (`version::build`), its package's app.
pub(crate) fn matched(game: &Game, install: &Install) -> Match {
    let package = install.origin.store_id().filter(|id| id.store() == "uwp");
    let build = game.exe.as_deref().and_then(|exe| version::build(&install.location, exe, package.is_some()));
    let app = package.and_then(|id| game.package_apps.iter().find(|(of, _)| of.as_str().eq_ignore_ascii_case(id.as_str())));
    Match { record: game.id.clone(), build, app: app.map(|(_, app)| app.clone()), via: None }
}

/// An install's last step: its final path (`with_final_path`) and the anti-cheat its folders show, merged into what the
/// launcher recorded; its start executable's icon when it has no other. `record_exes` are the version files of the
/// records it matches (blocking).
pub(crate) fn settled(install: Install, record_exes: &[&str]) -> Install {
    let mut install = with_final_path(install);
    let disk = anti_cheat::read(&install, record_exes);
    install.anti_cheat.extend(disk);
    install.anti_cheat.sort();
    install.anti_cheat.dedup();
    if install.art.icon.is_none() {
        // Epic's and Battle.net's icon in Playnite; never a catalog's version file.
        let exe = start_exe(&install).filter(|exe| exe.extension().is_some_and(|ext| ext.eq_ignore_ascii_case("exe")) && exe.is_file());
        install.art.icon = exe.map(Image::File);
    }
    install
}

/// A name as compared: its words of letters and digits, in lower case.
fn words(name: &str) -> impl Iterator<Item = String> {
    name.split(|c: char| !c.is_alphanumeric()).filter(|word| !word.is_empty()).map(str::to_lowercase)
}

pub(crate) fn store_ids(install: &Install) -> impl Iterator<Item = &StoreId> {
    install.origin.store_id().into_iter().chain(&install.aliases)
}

/// Whether `record` is one install with `game` under `store_id`: it lists the store id and has the same version file.
pub fn same_install(record: &Game, game: &Game, store_id: &StoreId) -> bool {
    record.store_ids.iter().any(|id| id.as_str().eq_ignore_ascii_case(store_id.as_str())) && same_version_file(record, game)
}

/// The remaining check for `same_install` when both records came from the same store ID bucket.
pub fn same_version_file(record: &Game, game: &Game) -> bool {
    record.exe.as_deref().zip(game.exe.as_deref()).is_some_and(|(a, b)| a.eq_ignore_ascii_case(b))
}

/// Whether two records of a title are different games of one install: a store id in common, but each its own version file
/// and edition. Stores name different files of one game too, and so do builds of it the source does not tell apart.
pub fn apart(a: &Game, b: &Game) -> bool {
    let files = a.exe.as_deref().zip(b.exe.as_deref());
    let shared = || a.store_ids.iter().any(|id| b.store_ids.iter().any(|other| id.as_str().eq_ignore_ascii_case(other.as_str())));
    a.id.source() == b.id.source()
        && a.title_id == b.title_id
        && a.edition != b.edition
        && files.is_some_and(|(a, b)| !same_path(Path::new(a), Path::new(b)))
        && shared()
}

/// The full store ID as compared by `same_install`.
pub fn store_key(id: &str) -> Cow<'_, str> {
    if id.bytes().any(|b| b.is_ascii_uppercase()) { Cow::Owned(id.to_ascii_lowercase()) } else { Cow::Borrowed(id) }
}

pub(crate) type ByStoreId<'a> = HashMap<Cow<'a, str>, Vec<&'a Game>>;

pub(crate) fn index_by_store_id(games: &[Game]) -> ByStoreId<'_> {
    let mut by_store_id = ByStoreId::new();
    for game in games {
        for id in &game.store_ids {
            by_store_id.entry(store_key(id.as_str())).or_default().push(game);
        }
    }
    by_store_id
}
