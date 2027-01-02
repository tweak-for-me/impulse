//! The library's share of the search: every listed game and every other title with a trainer, the open game's commands
//! and actions under its name, then Recent.

mod actions;

use std::rc::Rc;

use client::library::{Find, GameId};
use gpui_kit::{App, Entity, SharedString};
use i18n::Arg;

use super::{Library, Played, sidebar::order};
use crate::{
    search::{Found, Item, Provider, Tier},
    settings::Sort,
    ui::{
        Run, key,
        text::{t, tf},
    },
};

/// Recent games before anything is typed.
const RECENT: usize = 5;

/// What the page lists on the open game, made each time the search opens.
pub type Commands = Box<dyn Fn(&App) -> Vec<Item>>;

/// Each game Impulse ran, for Recent in the library's Last played order.
pub type History = Box<dyn Fn(&App) -> Played>;

pub struct Games {
    library: Entity<Library>,
    /// The open game's commands, as its right-click menu offers them.
    game: Commands,
    played: History,
}

impl Games {
    pub fn new(library: Entity<Library>, game: Commands, played: History) -> Self {
        Self { library, game, played }
    }

    fn item(&self, find: Find, catalog: &[model::Game], cx: &App) -> Item {
        let record = find.at.map(|at| &catalog[at]);
        let offer = record.and_then(|record| record.trainer.as_ref());
        let meta = offer.map(|offer| tf(cx, key::TRAINER_MODS, &[("count", Arg::Num(offer.cheats.into()))]));
        let listed = find.row.is_some();
        let tag = match listed {
            true => tf(cx, key::PICKER_IN_LIBRARY, &[("store", Arg::Str(&find.store))]),
            false => SharedString::default(),
        };
        let (library, row, record) = (self.library.clone(), find.row, record.map(|record| record.id.clone()));
        let run: Run = Rc::new(move |_, cx| {
            // A list made since may have let the row go: its record, if any, is browsed instead.
            let row = row.clone().filter(|id| library.read(cx).game(id).is_some());
            match (row, record.clone()) {
                (Some(id), _) => library.update(cx, |library, cx| library.open(id, cx)),
                (None, Some(record)) => library.update(cx, |library, cx| library.browse(record, None, cx)),
                (None, None) => {}
            }
        });
        let tier = if listed { Tier::Library } else { Tier::Catalog };
        Item { name: find.name.into(), search: find.search, english: String::new(), tag, meta, icon: None, credit: None, tier, run }
    }
}

impl Provider for Games {
    fn find(&self, cx: &App) -> Found {
        let library = self.library.read(cx);
        let (catalog, finds) = library.list().map(|list| (list.catalog.clone(), list.finds())).unwrap_or_default();
        let open = library.opened().map(|game| (game.id.clone(), SharedString::from(&game.name)));
        let played = (self.played)(cx);
        let ran = |id: &GameId| played.get(id).is_some_and(|&(at, _)| at > 0) && open.as_ref().is_none_or(|(open, _)| open != id);
        // By the listed game's own name, as the sidebar sorts: a find's search holds aliases too.
        let mut recent: Vec<_> = finds
            .iter()
            .enumerate()
            .filter_map(|(at, find)| library.game(find.row.as_ref()?).map(|game| (&game.id, game.search.as_str(), at)))
            .filter(|(id, ..)| ran(id))
            .collect();
        recent.sort_by(|a, b| order(Sort::LastPlayed, &played, (a.0, a.1), (b.0, b.1)));
        let recent: Vec<usize> = recent.into_iter().take(RECENT).map(|(.., at)| at).collect();
        let mut items: Vec<Item> = finds.into_iter().map(|find| self.item(find, &catalog, cx)).collect();
        let listed = items.len();
        items.extend((self.game)(cx).into_iter().chain(actions::actions(&self.library, cx)));
        let mut groups = Vec::new();
        if let Some((_, name)) = open {
            groups.push((name, (listed..items.len()).collect()));
        }
        groups.push((t(cx, key::PICKER_RECENT), recent));
        Found { items, groups }
    }
}
