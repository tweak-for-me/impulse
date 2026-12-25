//! Ownership of an executable handed over by a launcher.

use std::{iter, path::Path};

use model::{Install, Origin, Ref, file_in, normalize_folder};

use super::{Game, GameId, Library};

pub(super) fn relative<'a>(install: &Install, exe: &'a str) -> Option<&'a str> {
    iter::once(&install.location).chain(&install.alternates).filter_map(|dir| file_in(dir, exe)).min_by_key(|path| path.len())
}

pub(super) fn member_file<'a>(install: &Install, exe: &'a str) -> Option<&'a str> {
    let file = relative(install, exe)?;
    // A shared launcher can itself be the version file of just one member.
    (!install.exe.as_ref().is_some_and(|start| normalize_folder(Path::new(start)) == file)).then_some(file)
}

pub(super) fn names(record: &model::Game, file: &str) -> bool {
    record.exe.as_ref().is_some_and(|path| normalize_folder(Path::new(path)) == file)
}

impl Library {
    /// Equal candidates are for manual selection, not automatic launch.
    pub fn games_of(&self, exe: &Path) -> Vec<GameId> {
        let path = normalize_folder(exe);
        let mut best = (0, 0);
        let mut games = Vec::new();
        for game in &self.games {
            let Some(rank) = self.claim(game, &path) else { continue };
            if rank > best {
                best = rank;
                games.clear();
            }
            if rank == best {
                games.push(game.id.clone());
            }
        }
        games
    }

    /// How surely `path` is `game`'s, the greater the surer: the executable the user picked, one a record of its install
    /// names, else one in its folder, the deepest folder first.
    fn claim(&self, game: &Game, path: &str) -> Option<(u8, usize)> {
        let found = game.install.as_ref()?;
        let install = &found.install;
        if matches!(&install.origin, Origin::Picked(pick) if normalize_folder(pick) == path) {
            return Some((3, 0));
        }
        let folder = path.len() - relative(install, path)?.len();
        let named = member_file(install, path).is_some_and(|file| {
            let own = |id: &Ref| game.record.as_deref().filter(|own| own.id == *id);
            let record = |id: &Ref| own(id).or_else(|| self.catalog.iter().find(|other| other.id == *id));
            found.matches.iter().filter_map(|m| record(&m.record)).any(|record| names(record, file))
        });
        Some(if named { (2, 0) } else { (1, folder) })
    }
}
