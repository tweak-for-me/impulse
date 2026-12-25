//! The title the user linked a game to for the maps a source discovers (`map-links.json`).

use std::collections::BTreeMap;

use model::Ref;
use serde::{Deserialize, Serialize};

use crate::{
    library::GameId,
    storage::{BEFORE_MOVES, Paths, Stored},
};

#[derive(Clone, Default, Serialize, Deserialize)]
#[serde(default)]
struct File {
    /// A `Ref` as `source:id`; one that does not parse is ignored.
    links: BTreeMap<GameId, String>,
}

/// A link to a source or record not there stays, unused, until it is back or the user replaces it.
pub struct Links(Stored<File>);

impl Links {
    pub fn maps(paths: &Paths) -> Self {
        Self(Stored::load(paths.map_links()))
    }

    /// An older build's trainer links (`trainer-links.json`, this file's shape), for `Selections` to take once.
    pub(in crate::library) fn older_trainers(paths: &Paths) -> BTreeMap<GameId, String> {
        Stored::<File>::load(paths.trainer_links()).links.clone()
    }

    pub fn get(&self, game: &GameId) -> Option<Ref> {
        self.0.links.get(game).and_then(|to| Ref::parse(to))
    }

    /// Saved at once (blocking: a tiny file).
    pub fn set(&mut self, game: &GameId, to: &Ref) {
        self.0.edit(|file| {
            file.links.insert(game.clone(), to.to_string());
        });
    }

    /// Takes each link to the row its key moved to (`Library::moved_to`); a row's own link stays.
    pub(crate) fn moved(&mut self, moved_to: impl Fn(&GameId) -> Option<GameId>) {
        let moves = GameId::moves(self.0.links.keys(), moved_to);
        if moves.is_empty() {
            return;
        }
        self.0.keep_copy(BEFORE_MOVES);
        self.0.edit(|file| {
            for (from, to) in moves {
                if let Some(link) = file.links.remove(&from) {
                    file.links.entry(to).or_insert(link);
                }
            }
        });
    }

    /// Forgets the link, saved at once; whether there was one.
    pub fn clear(&mut self, game: &GameId) -> bool {
        let linked = self.0.links.contains_key(game);
        if linked {
            self.0.edit(|file| file.links.remove(game));
        }
        linked
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::storage::temp_paths;

    #[test]
    fn a_link_is_kept_and_one_that_does_not_parse_is_ignored() {
        let paths = temp_paths();
        let (game, title) = (GameId::record(&Ref::parse("wand:1").unwrap()), Ref::parse("plugin-maps:night").unwrap());
        Links::maps(&paths).set(&game, &title);
        assert_eq!(Links::maps(&paths).get(&game), Some(title.clone()));
        let mut links = Links::maps(&paths);
        assert!(links.clear(&game) && !links.clear(&game));
        assert_eq!(Links::maps(&paths).get(&game), None);
        std::fs::write(paths.map_links(), r#"{"version": 2, "links": {"wand:1": "not a ref", "wand:2": "wand:3"}}"#).unwrap();
        let links = Links::maps(&paths);
        assert_eq!(links.get(&game), None);
        assert_eq!(links.get(&GameId::record(&Ref::parse("wand:2").unwrap())), Ref::parse("wand:3"));

        // A record's link goes to its row, unless the row has its own; the file as it was is kept once.
        let row = GameId::parse("store:steam:2@c:\\g").unwrap();
        let mut links = Links::maps(&paths);
        links.set(&GameId::record(&Ref::parse("wand:4").unwrap()), &title);
        links.moved(|key| key.as_record().filter(|record| record.id() != "1").map(|_| row.clone()));
        assert_eq!(links.get(&row), Ref::parse("wand:3"), "the first key's, in order");
        assert!(std::fs::read_to_string(paths.map_links().with_extension("v2.json")).unwrap().contains("wand:4"));
    }
}
