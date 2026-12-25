//! The list's order within a section, as the user sorts it.

use std::{cmp::Ordering, collections::HashMap};

use client::library::{GameId, by_name};

use super::{Sidebar, away::Away, entries::Entry};
use crate::settings::Sort;

/// Each game Impulse ran: when its last run went live (Unix seconds; 0 before that was kept) and its seconds live.
pub type Played = HashMap<GameId, (u64, u64)>;

impl Sidebar {
    /// Puts each section in the user's order, the starred games not installed after the others.
    pub(super) fn sort(&mut self) {
        let (sort, played, away) = (self.listing.sort, &self.marks.played, &self.away);
        for section in &mut self.sections {
            section.sort_by(|a, b| {
                let ((a_away, a, a_name), (b_away, b, b_name)) = (key(a, away), key(b, away));
                a_away.cmp(&b_away).then_with(|| order(sort, played, (a, a_name), (b, b_name)))
            });
        }
    }
}

/// Whether `entry` is a starred game not installed, its id and its lower-case name.
fn key<'a>(entry: &'a Entry, away: &'a [Away]) -> (bool, &'a GameId, &'a str) {
    match entry {
        Entry::Game(listed) => (false, &listed.game.id, &listed.game.search),
        Entry::Away(at) => (true, &away[*at].id, &away[*at].search),
    }
}

/// Two games, each its id and lower-case name: by name, or by play first, those never played after by name.
pub(in crate::library) fn order(sort: Sort, played: &Played, (a, a_name): (&GameId, &str), (b, b_name): (&GameId, &str)) -> Ordering {
    let of = |id| {
        let (at, secs) = played.get(id).copied().unwrap_or_default();
        if sort == Sort::LastPlayed { at } else { secs }
    };
    match sort {
        Sort::Name => by_name(a_name, b_name),
        Sort::NameDescending => by_name(b_name, a_name),
        Sort::LastPlayed | Sort::MostPlayed => of(b).cmp(&of(a)).then_with(|| by_name(a_name, b_name)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn id(name: &str) -> GameId {
        GameId::parse(name).unwrap()
    }

    fn sorted(sort: Sort, played: &Played) -> Vec<&'static str> {
        let mut names = vec!["the bard", "ark", "zeta", "cube"];
        names.sort_by(|a, b| order(sort, played, (&id(a), a), (&id(b), b)));
        names
    }

    #[test]
    fn games_never_played_follow_the_played_by_name() {
        let played = Played::from([(id("zeta"), (20, 5)), (id("cube"), (10, 50))]);
        assert_eq!(sorted(Sort::Name, &played), ["ark", "the bard", "cube", "zeta"]);
        assert_eq!(sorted(Sort::NameDescending, &played), ["zeta", "cube", "the bard", "ark"]);
        assert_eq!(sorted(Sort::LastPlayed, &played), ["zeta", "cube", "ark", "the bard"]);
        assert_eq!(sorted(Sort::MostPlayed, &played), ["cube", "zeta", "ark", "the bard"]);
    }
}
