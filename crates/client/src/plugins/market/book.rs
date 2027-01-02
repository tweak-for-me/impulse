//! `repositories.json`: whom the user follows, and what each address last answered. The answers are kept beside it in
//! the cache, as they came: they are checked again each time they are read.

use std::collections::BTreeMap;

use model::{PluginOrigin, SourceId};
use serde::{Deserialize, Serialize};

use super::Address;

/// More than anybody follows; each is a request a day.
const MOST: usize = 64;

#[derive(Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub(super) struct Book {
    official_off: bool,
    added: Vec<Added>,
    pub reads: BTreeMap<Address, Read>,
    /// When all were last read, ms since 1970.
    pub checked: Option<u64>,
    /// The withdrawn version each plugin was turned off for: turned on again, it stays on.
    pub turned_off: BTreeMap<String, TurnedOff>,
    /// Where the addresses the user followed to a new place are now: what was installed from the old one is from there.
    former: BTreeMap<Address, Address>,
}

#[derive(Clone, Serialize, Deserialize)]
struct Added {
    address: Address,
    #[serde(default)]
    off: bool,
}

#[derive(Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub(super) struct Read {
    /// When it last answered, ms since 1970.
    pub at: u64,
    /// The address that answered: what the index's own URLs are relative to.
    pub from: String,
    pub etag: Option<String>,
    /// It has no `index.json`: the copy is one plugin's `manifest.json`.
    pub single: bool,
    /// Since when it does not answer, or not with what can be read.
    pub silent: Option<u64>,
    /// Not asked before this, ms since 1970: its server said how long to wait.
    pub again: u64,
    pub moved: Option<Address>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct TurnedOff {
    pub version: String,
    /// Ms since 1970.
    pub at: u64,
}

impl Book {
    /// Impulse's own first, then the user's in their order, and whether each is on.
    pub fn repositories(&self) -> Vec<(Address, bool)> {
        let added = self.added.iter().map(|added| (added.address.clone(), !added.off));
        [(self.official(), !self.official_off)].into_iter().chain(added).collect()
    }

    pub fn official(&self) -> Address {
        self.now(&Address::official())
    }

    pub fn has(&self, address: &Address) -> bool {
        self.repositories().iter().any(|(known, _)| known == address)
    }

    /// Adds `address`, turned on; `false` when there is no room for one more.
    pub fn add(&mut self, address: Address) -> bool {
        if self.added.len() >= MOST && !self.has(&address) {
            return false;
        }
        // One the user left for its new address and adds again is itself again.
        self.former.remove(&address);
        if self.has(&address) {
            self.turn(&address, true);
        } else {
            self.added.push(Added { address, off: false });
        }
        true
    }

    pub fn turn(&mut self, address: &Address, on: bool) {
        if *address == self.official() {
            self.official_off = !on;
        }
        self.added.iter_mut().filter(|added| added.address == *address).for_each(|added| added.off = !on);
    }

    /// Impulse's own stays.
    pub fn remove(&mut self, address: &Address) {
        self.added.retain(|added| added.address != *address);
    }

    /// Takes `old`'s new address in its place.
    pub fn follow(&mut self, old: &Address, new: Address) {
        // Listed twice, it stays where it was: the official one is not in `added`.
        let gone = if *old == self.official() { &new } else { old };
        if self.has(&new) {
            self.added.retain(|added| added.address != *gone);
        }
        self.added.iter_mut().filter(|added| added.address == *old).for_each(|added| added.address = new.clone());
        self.former.values_mut().filter(|now| *now == old).for_each(|now| *now = new.clone());
        // One that moved back leads nowhere else.
        self.former.remove(&new);
        self.former.insert(old.clone(), new);
    }

    pub fn now(&self, address: &Address) -> Address {
        self.former.get(address).unwrap_or(address).clone()
    }

    /// Where the updates of a plugin from `origin` are, and whether that is its own address.
    pub fn source(&self, origin: &PluginOrigin) -> Option<(Address, bool)> {
        let (address, own) = match origin {
            PluginOrigin::Repository { address } => (address, false),
            PluginOrigin::Direct { address } => (address, true),
            PluginOrigin::File { .. } | PluginOrigin::Unknown => return None,
        };
        Some((self.now(&Address::parse(address)?), own))
    }

    pub fn turned_off(&self, id: &SourceId, version: &str) -> Option<&TurnedOff> {
        self.turned_off.get(id.as_str()).filter(|off| off.version == version)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(name: &str) -> Address {
        Address::parse(name).unwrap()
    }

    #[test]
    fn the_official_repository_is_there_from_the_start_and_only_turns_off() {
        let mut book = Book::default();
        assert_eq!(book.repositories(), [(Address::official(), true)]);
        book.remove(&Address::official());
        book.turn(&Address::official(), false);
        assert_eq!(book.repositories(), [(Address::official(), false)]);
        assert!(book.add(Address::official()));
        assert_eq!(book.repositories(), [(Address::official(), true)], "added again it is turned on");
    }

    #[test]
    fn one_that_moved_keeps_its_place_and_what_was_installed_from_it() {
        let (old, new, next) = (at("a/old"), at("a/new"), at("b/next"));
        let mut book = Book::default();
        for address in [&old, &at("c/d")] {
            book.add(address.clone());
        }
        book.follow(&old, new.clone());
        book.follow(&new, next.clone());
        assert_eq!(book.repositories()[1..], [(next.clone(), true), (at("c/d"), true)]);
        let origin = PluginOrigin::Repository { address: old.url().into() };
        assert_eq!(book.source(&origin), Some((next.clone(), false)));
        book.follow(&next, old.clone());
        assert_eq!(book.source(&origin), Some((old, false)), "moved back");
    }

    #[test]
    fn a_move_to_one_that_is_listed_already_leaves_one() {
        let (old, new) = (at("a/old"), at("a/new"));
        let mut book = Book::default();
        book.add(new.clone());
        book.add(old.clone());
        book.follow(&old, new.clone());
        assert_eq!(book.repositories()[1..], [(new, true)]);
    }

    #[test]
    fn the_file_reads_back_as_it_was() {
        let mut book = Book::default();
        book.add(at("a/b"));
        book.reads.insert(at("a/b"), Read { at: 5, etag: Some("x".into()), ..Read::default() });
        book.follow(&at("x/y"), at("x/z"));
        let back: Book = serde_json::from_value(serde_json::to_value(&book).unwrap()).unwrap();
        assert_eq!(back.repositories(), book.repositories());
        assert_eq!((back.reads[&at("a/b")].at, back.now(&at("x/y"))), (5, at("x/z")));
    }
}
