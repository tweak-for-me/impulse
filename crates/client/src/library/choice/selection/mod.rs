//! The trainer each game uses (`selection.json`): the engine in use and each engine's choice, kept apart so going back
//! to one restores it, with the ones each replaced kept besides until removed. A game whose install holds several
//! editions (`crate::library::edition`) has its choices per edition once the user picked one.

mod groups;
mod slot;
mod tables;
#[cfg(test)]
mod tests;

use std::{
    collections::{BTreeMap, HashSet},
    iter,
};

use model::{EngineId, Ref};
use serde::{Deserialize, Serialize};

use crate::{
    library::{Choice, GameId, Links},
    storage::{Paths, Stored},
};
pub use groups::{GroupId, TableGroup, TableGroups};
use slot::{Slot, Was};
pub use tables::{TableAction, TableChanges, TableUndo};

#[derive(Clone, Default, Serialize, Deserialize)]
#[serde(default)]
struct File {
    #[serde(skip_serializing_if = "TableGroups::empty")]
    groups: TableGroups,
    games: BTreeMap<GameId, Selection>,
}

#[derive(Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
struct Selection {
    /// The engine in use; `None`: the one of the game's own trainer.
    #[serde(skip_serializing_if = "Option::is_none")]
    active: Option<String>,
    /// All its choices until an edition is picked, then those of `first`.
    #[serde(flatten)]
    own: Slot,
    /// The edition the user picked, by its file in the install.
    #[serde(skip_serializing_if = "Option::is_none")]
    edition: Option<String>,
    /// The one in use before the user picked any.
    #[serde(skip_serializing_if = "Option::is_none")]
    first: Option<String>,
    /// The other editions' choices, by file.
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    editions: BTreeMap<String, Slot>,
}

impl Selection {
    /// `edition`'s choices; `None` with none picked.
    fn slot_mut(&mut self, edition: Option<&str>) -> &mut Slot {
        match edition.filter(|_| self.first.as_deref() != edition) {
            Some(edition) => self.editions.entry(edition.into()).or_default(),
            None => &mut self.own,
        }
    }

    fn slots(&self) -> impl Iterator<Item = (Option<&str>, &Slot)> {
        iter::once((self.first.as_deref(), &self.own)).chain(self.editions.iter().map(|(edition, slot)| (Some(edition.as_str()), slot)))
    }

    fn slots_mut(&mut self) -> impl Iterator<Item = (Option<&str>, &mut Slot)> {
        iter::once((self.first.as_deref(), &mut self.own))
            .chain(self.editions.iter_mut().map(|(edition, slot)| (Some(edition.as_str()), slot)))
    }

    /// Drops the editions left with no choice; `false` with nothing left to keep.
    fn tidied(&mut self) -> bool {
        self.editions.retain(|_, slot| *slot != Slot::default());
        *self != Self::default()
    }

    /// Takes `other`'s engine in use when this one has none chosen, and the choices of each slot it has none for.
    fn absorb(&mut self, mut other: Selection) {
        if self.active.is_none() && self.own.legacy.is_none() {
            self.active = other.active;
        } else {
            other.own.legacy = None;
        }
        // Another edition in use would leave this one's choices unused.
        if self.edition.is_none() && self.own == Slot::default() {
            (self.edition, self.first) = (other.edition, other.first.clone());
        }
        self.slot_mut(other.first.as_deref()).absorb(other.own);
        for (edition, slot) in other.editions {
            self.slot_mut(Some(&edition)).absorb(slot);
        }
    }
}

/// A game's selection as the list resolves it.
#[derive(Default)]
pub struct Chosen {
    /// The engine in use; `None`: the one of the game's own trainer.
    pub active: Option<EngineId>,
    /// Each engine's choice in use, then its others, newest first.
    pub engines: Vec<(EngineId, Option<Ref>, Vec<Ref>)>,
    /// `Slot::process`.
    pub process: Option<String>,
}

/// A choice taken off a game, for `Selections::restore`.
pub struct Removed {
    game: GameId,
    engine: String,
    names: String,
    was: Vec<(Option<String>, Was)>,
    group: Option<GroupId>,
}

impl Removed {
    pub fn game(&self) -> &GameId {
        &self.game
    }

    /// The engine it was taken off.
    pub fn engine(&self) -> Option<EngineId> {
        EngineId::new(&self.engine)
    }
}

pub struct Selections(Stored<File>, Option<futures::channel::mpsc::UnboundedSender<Stored<File>>>);

impl Selections {
    /// The first load takes `trainer-links.json`'s links as pending; saved with the first change.
    pub fn load(paths: &Paths) -> Self {
        let first = !paths.selection().exists();
        let mut stored = Stored::<File>::load(paths.selection());
        if first {
            // One that does not parse would hold a moved install's own back (`absorb`).
            let valid = Links::older_trainers(paths).into_iter().filter(|(_, link)| Ref::parse(link).is_some());
            let pending = valid
                .map(|(game, link)| (game, Selection { own: Slot { legacy: Some(link), ..Default::default() }, ..Default::default() }));
            stored.get_mut().games.extend(pending);
        }
        Self(stored, None)
    }

    /// For a UI owner: save complete snapshots in order on a worker, coalescing bursts.
    pub fn writes(&mut self) -> futures::stream::BoxStream<'static, anyhow::Result<()>> {
        use futures::{StreamExt, channel::mpsc, stream};
        let (tx, rx) = mpsc::unbounded();
        self.1 = Some(tx);
        stream::unfold(rx, |mut rx| async move {
            let mut saved = rx.next().await?;
            while let Ok(newer) = rx.try_recv() {
                saved = newer;
            }
            Some((blocking::unblock(move || saved.try_flush()).await, rx))
        })
        .boxed()
    }

    /// Stop accepting new writes; drain the stream before the UI exits.
    pub fn close_writes(&self) {
        if let Some(sender) = &self.1 {
            sender.close_channel();
        }
    }

    fn update<R>(&mut self, edit: impl FnOnce(&mut File) -> R) -> R {
        let Some(tx) = &self.1 else { return self.0.edit(edit) };
        let answer = edit(self.0.get_mut());
        if tx.unbounded_send(self.0.clone()).is_err() {
            log::warn!("selection writer closed");
        }
        answer
    }

    fn try_update<R>(&mut self, edit: impl FnOnce(&mut File) -> R) -> anyhow::Result<R> {
        if self.1.is_none() {
            return self.0.try_edit(edit);
        }
        anyhow::ensure!(self.0.saves(), "this selection file belongs to another version");
        Ok(self.update(edit))
    }

    /// The edition of `game` the user picked, by its file.
    pub fn edition(&self, game: &GameId) -> Option<&str> {
        self.0.games.get(game)?.edition.as_deref()
    }

    /// Uses the edition `to` of `game`, the first time instead of `from`: what the game had was that one's.
    pub fn use_edition(&mut self, game: &GameId, from: &str, to: &str) {
        self.edit(game, |selection| {
            if selection.edition.replace(to.into()).is_none() {
                selection.first = Some(from.into());
                // A selection moved here may have brought its own.
                if let Some(moved) = selection.editions.remove(from) {
                    selection.own.absorb(moved);
                }
            }
        });
    }

    /// What `game` uses as `edition` (`None`: not told apart). The other editions' choices are only offered.
    pub(crate) fn chosen(&self, game: &GameId, edition: Option<&str>) -> Chosen {
        let Some(selection) = self.0.games.get(game) else { return Chosen::default() };
        let mut engines: Vec<(EngineId, Option<Ref>, Vec<Ref>)> = Vec::new();
        let mut seen = HashSet::new();
        let mine = selection.slots().filter(|(of, _)| *of == edition);
        let others = selection.slots().filter(|(of, _)| *of != edition);
        for (of, slot) in mine.chain(others) {
            for (engine, names) in slot.engines() {
                let Some(id) = EngineId::new(engine) else { continue };
                let at = engines.iter().position(|(had, ..)| *had == id).unwrap_or_else(|| {
                    engines.push((id.clone(), None, Vec::new()));
                    engines.len() - 1
                });
                let (_, current, kept) = &mut engines[at];
                if of == edition {
                    *current = slot.choices.get(engine).and_then(|names| Ref::parse(names));
                }
                for names in names.filter_map(|names| Ref::parse(names)) {
                    if current.as_ref() != Some(&names) && seen.insert((id.clone(), names.clone())) {
                        kept.push(names);
                    }
                }
            }
        }
        let process = selection.slots().find(|(of, _)| *of == edition).and_then(|(_, slot)| slot.process.clone());
        Chosen { active: selection.active.as_deref().and_then(EngineId::new), engines, process }
    }

    /// Uses `choice` for `game` as `edition`, the one it replaces kept. Saved at once.
    pub fn choose(&mut self, game: &GameId, edition: Option<&str>, choice: &Choice) {
        self.update(|file| {
            if choice.record.is_none() && choice.asset.is_none() {
                file.groups.join(game, choice.names().to_string());
            }
            let selection = file.games.entry(game.clone()).or_default();
            selection.active = Some(choice.offer.engine.as_str().into());
            selection.slot_mut(edition).take(choice);
        });
    }

    /// Uses `game`'s own trainer again: its engine (`engine`, `None` without one) in use, that engine's choice
    /// forgotten; the other engines' stay.
    pub fn own(&mut self, game: &GameId, edition: Option<&str>, engine: Option<&EngineId>) {
        self.edit(game, |selection| {
            let slot = selection.slot_mut(edition);
            if let Some(engine) = engine {
                slot.choices.remove(engine.as_str());
            }
            slot.legacy = None;
            selection.active = None;
        });
    }

    /// The program `game`'s trainers attach to as `edition`, by its file name; `None`: the one each trainer names.
    pub fn set_process(&mut self, game: &GameId, edition: Option<&str>, process: Option<&str>) {
        self.edit(game, |selection| selection.slot_mut(edition).process = process.map(str::to_owned));
    }

    /// Uses `engine`'s choice for `game`, or none when it has none.
    pub fn activate(&mut self, game: &GameId, engine: &EngineId) {
        self.edit(game, |selection| selection.active = Some(engine.as_str().into()));
    }

    /// Takes `trainer` (`Choice::names`) off `game`'s `engine`, whichever edition has it: where in use, that one's newest
    /// other takes its place.
    pub fn remove(&mut self, game: &GameId, engine: &EngineId, trainer: &Ref) -> Option<Removed> {
        let (engine, names) = (engine.as_str().to_owned(), trainer.to_string());
        self.update(|file| {
            let selection = file.games.get_mut(game)?;
            let was: Vec<_> =
                selection.slots_mut().filter_map(|(of, slot)| Some((of.map(str::to_owned), slot.remove(&engine, &names)?))).collect();
            if was.is_empty() {
                return None;
            }
            if !selection.tidied() {
                file.games.remove(game);
            }
            let group = file.groups.detach(game, &names);
            Some(Removed { game: game.clone(), engine, names, was, group })
        })
    }

    /// Puts a removed choice back where it was.
    pub fn restore(&mut self, Removed { game, engine, names, was, group }: Removed) {
        self.update(|file| {
            if group.is_some() && file.groups.for_game(&game) == group {
                file.groups.join(&game, names.clone());
            }
            let selection = file.games.entry(game).or_default();
            for (edition, was) in was {
                selection.slot_mut(edition.as_deref()).restore(&engine, names.clone(), was);
            }
        });
    }

    /// Takes `trainer` off every game, pending links too; saved when one held it.
    pub fn purge(&mut self, trainer: &Ref) {
        self.purge_many(iter::once(trainer));
    }

    pub fn purge_many<'a>(&mut self, trainers: impl Iterator<Item = &'a Ref>) {
        let names: HashSet<_> = trainers.map(Ref::to_string).collect();
        if names.is_empty()
            || (!names.iter().any(|name| self.0.groups.members.contains_key(name))
                && !self.0.games.values().any(|selection| selection.slots().any(|(_, slot)| slot.holds_any(&names))))
        {
            return;
        }
        self.update(|file| {
            file.groups.members.retain(|name, _| !names.contains(name));
            file.games.values_mut().flat_map(Selection::slots_mut).for_each(|(_, slot)| slot.purge(&names));
            file.games.retain(|_, selection| selection.tidied());
        });
    }

    /// An older build's links include games missing from the current scan.
    pub(in crate::library) fn resolve(&mut self, catalog: &[model::Game], imports: &[model::Imported]) {
        let slots = self.0.games.iter().flat_map(|(game, selection)| selection.slots().map(move |(of, slot)| (game, of, slot)));
        let pending: Vec<_> = slots.filter_map(|(game, of, slot)| Some((game, of, Ref::parse(slot.legacy.as_deref()?)?))).collect();
        let listed = super::lookup(catalog, imports, pending.iter().map(|(.., link)| link));
        let found: Vec<(GameId, Option<String>, Choice)> =
            pending.into_iter().filter_map(|(game, of, link)| Some((game.clone(), of.map(str::to_owned), listed.get(&link)?))).collect();
        if !found.is_empty() {
            self.update(|file| {
                for (game, edition, choice) in &found {
                    let selection = file.games.entry(game.clone()).or_default();
                    if selection.edition == *edition {
                        selection.active = Some(choice.offer.engine.as_str().into());
                    }
                    selection.slot_mut(edition.as_deref()).take(choice);
                }
            });
        }
    }

    /// Takes each game's selection to the row its key moved to (`Library::moved_to`), merged with the row's own.
    pub(crate) fn moved(&mut self, moved_to: impl Fn(&GameId) -> Option<GameId>) {
        let moves = GameId::moves(self.0.games.keys(), &moved_to);
        let groups = GameId::moves(self.0.groups.games(), moved_to);
        if moves.is_empty() && groups.is_empty() {
            return;
        }
        self.update(|file| {
            for (from, to) in groups {
                file.groups.relocate(&from, to);
            }
            for (from, to) in moves {
                if let Some(selection) = file.games.remove(&from) {
                    file.games.entry(to).or_default().absorb(selection);
                }
            }
        });
    }

    /// Changes `game`'s selection and saves it; one left empty goes.
    fn edit(&mut self, game: &GameId, change: impl FnOnce(&mut Selection)) {
        self.update(|file| {
            let selection = file.games.entry(game.clone()).or_default();
            change(selection);
            if !selection.tidied() {
                file.games.remove(game);
            }
        });
    }

    /// The choice in use, else the pending link.
    pub(in crate::library) fn in_use(&self, game: &GameId) -> Option<Ref> {
        let selection = self.0.games.get(game)?;
        let (_, slot) = selection.slots().find(|(of, _)| *of == selection.edition.as_deref())?;
        let active = selection.active.as_ref().and_then(|engine| slot.choices.get(engine));
        active.or(slot.legacy.as_ref()).and_then(|names| Ref::parse(names))
    }
}
