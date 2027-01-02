//! Which discovered title is a library game's: by store id, never by name; names only order the picker.

mod links;

use std::{
    cmp::Reverse,
    collections::{HashMap, HashSet},
    sync::Arc,
};

use model::{SourceId, StoreId, Title};

use super::Game;
pub use links::Links;

fn stores(game: &Game) -> impl Iterator<Item = &StoreId> {
    let own = game.record.iter().flat_map(|record| &record.store_ids);
    own.chain(game.install.as_ref().and_then(|found| found.install.origin.store_id()))
}

/// The `games` with no map of their own that get one from `source`: [`matched`] over all of them at once.
pub fn mapped_by<'a>(games: &'a [Arc<Game>], titles: &[Title], source: &SourceId) -> impl Iterator<Item = &'a Arc<Game>> {
    let mut first = HashMap::new();
    for (at, title) in titles.iter().enumerate() {
        for store in &title.stores {
            first.entry(store.as_str().to_ascii_lowercase()).or_insert((at, title.id.source() == source));
        }
    }
    games.iter().filter(move |game| {
        let found = stores(game).filter_map(|store| first.get(&store.as_str().to_ascii_lowercase())).min();
        game.maps().is_empty() && found.is_some_and(|(_, ours)| *ours)
    })
}

/// The first title sharing a store id with the game's record or its active install. Another release of the title
/// (a sibling record) does not count.
pub fn matched<'a>(game: &Game, titles: &'a [Title]) -> Option<&'a Title> {
    let keys: Vec<&StoreId> = stores(game).collect();
    titles.iter().find(|title| title.stores.iter().any(|store| keys.iter().any(|key| key.as_str().eq_ignore_ascii_case(store.as_str()))))
}

/// A picker's order of `names` for a game named `name`, by index: the same name first, then a name holding the other,
/// then by the words they share; ties by name.
pub fn likeness<'a>(name: &str, names: impl IntoIterator<Item = &'a str>) -> Vec<usize> {
    let plain = |text: &str| text.chars().filter(|c| c.is_alphanumeric() || c.is_whitespace()).collect::<String>().to_lowercase();
    let wanted = plain(name);
    let words: HashSet<&str> = wanted.split_whitespace().collect();
    let mut order: Vec<(u8, Reverse<usize>, String, usize)> = names
        .into_iter()
        .enumerate()
        .map(|(at, name)| {
            let have = plain(name);
            let rank = if have == wanted {
                0
            } else if !have.is_empty() && (have.contains(&wanted) || wanted.contains(&have)) {
                1
            } else {
                2
            };
            let shared = have.split_whitespace().filter(|word| words.contains(word)).count();
            (rank, Reverse(shared), have, at)
        })
        .collect();
    order.sort();
    order.into_iter().map(|(.., at)| at).collect()
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use model::{Origin, Ref};

    use super::*;

    fn title(id: &str, name: &str, stores: &[&str]) -> Title {
        let stores = stores.iter().map(|store| StoreId::parse(store).unwrap()).collect();
        Title { id: Ref::parse(&format!("plugin-maps:{id}")).unwrap(), name: name.into(), stores }
    }

    fn game(stores: &[&str], installed: &str) -> Game {
        let id = Ref::parse("wand:1").unwrap();
        let record = model::Game {
            id: id.clone(),
            title_id: "t".into(),
            name: "Night City".into(),
            edition: None,
            terms: Vec::new(),
            store_ids: stores.iter().map(|store| StoreId::parse(store).unwrap()).collect(),
            exe: None,
            purchase: Vec::new(),
            standalone: Vec::new(),
            package_apps: Vec::new(),
            cover: None,
            thumbnail: None,
            maps: Vec::new(),
            trainer: None,
        };
        let found = crate::library::tests::found(Origin::Launcher(StoreId::parse(installed).unwrap()), "c:/games", &[(&id, None)]);
        super::super::rows::game(super::super::GameId::of(&found.install), Some(record), Some(found), None, Path::new("."))
    }

    #[test]
    fn a_title_matches_by_the_records_or_the_active_installs_store_id_only() {
        let titles = [title("a", "Night City", &["steam:1"]), title("b", "Other", &["epic:2"]), title("c", "UWP", &["uwp:Halo_8w"])];
        let found = |game: &Game| matched(game, &titles).map(|title| title.id.id().to_owned());
        assert_eq!(found(&game(&["steam:1"], "steam:9")).as_deref(), Some("a"), "the record's store id");
        assert_eq!(found(&game(&["steam:9"], "epic:2")).as_deref(), Some("b"), "the active install's");
        assert_eq!(found(&game(&["uwp:halo_8w"], "steam:9")).as_deref(), Some("c"), "store ids match ignoring case");
        assert_eq!(found(&game(&["steam:9"], "steam:9")), None, "a name alone never matches");
    }

    #[test]
    fn a_source_is_told_only_the_games_whose_map_is_its_own() {
        let other = |id, stores: &[&str]| Title { id: Ref::parse(&format!("plugin-later:{id}")).unwrap(), ..title(id, "x", stores) };
        let titles = [title("a", "Night City", &["steam:1"]), other("b", &["STEAM:1", "epic:2"])];
        let games = [Arc::new(game(&["steam:1"], "steam:9")), Arc::new(game(&["steam:8"], "epic:2")), Arc::new(game(&[], "steam:7"))];
        let told = |source: &str| {
            let source = SourceId::new(source).unwrap();
            mapped_by(&games, &titles, &source).map(|found| games.iter().position(|game| Arc::ptr_eq(game, found)).unwrap()).collect()
        };
        let (first, later): (Vec<_>, Vec<_>) = (told("plugin-maps"), told("plugin-later"));
        assert_eq!((first, later), (vec![0], vec![1]));
    }

    #[test]
    fn the_picker_puts_the_same_name_first_then_a_name_holding_it_then_shared_words() {
        let titles =
            [title("a", "Far Cry", &[]), title("b", "Night City Wire", &[]), title("c", "Night City", &[]), title("d", "City Lights", &[])];
        let order: Vec<_> = likeness("NIGHT CITY", titles.iter().map(|title| title.name.as_str()))
            .into_iter()
            .map(|at| titles[at].id.id().to_owned())
            .collect();
        assert_eq!(order, ["c", "b", "d", "a"]);
    }
}
