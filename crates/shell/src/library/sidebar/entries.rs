//! What the list holds: each game's row in its section, with its marks and its label, made on input and never in `render`.

use std::{mem, sync::Arc};

use client::library::{Game, GameId};
use gpui_kit::{App, Entity, SharedString, hash};
use i18n::Arg;

use super::{
    Marks, Sidebar,
    badges::{Engine, Look, Mark, Run, Words, hue, marks},
};
use crate::{
    settings::{Badges, Settings, Sort},
    ui::{
        key,
        text::{Texts, day, played, t, text as said, tf},
    },
};

/// The hidden games' place in `sections`.
pub(super) const HIDDEN: usize = 2;

/// A row as made on input; its number is its place across both sections, before any filter.
pub(super) enum Entry {
    Game(Listed),
    /// An index into `away`.
    Away(usize),
}

/// A listed game with what its row says of it, made on input.
pub(super) struct Listed {
    pub key: u64,
    pub game: Arc<Game>,
    pub marks: Vec<Mark>,
    /// No engine on has a trainer for it.
    pub faint: bool,
    /// Its name and its marks' words: dots alone would say them by color.
    pub label: SharedString,
}

/// The prefs the rows are made with, and the texts' revision.
#[derive(Clone, Copy, PartialEq)]
pub(super) struct Listing {
    pub badges: Badges,
    pub sort: Sort,
    pub trainer_only: bool,
    pub show_hidden: bool,
    pub texts: u64,
}

impl Listing {
    pub(super) fn of(settings: &Entity<Settings>, cx: &App) -> Self {
        let prefs = settings.read(cx).prefs();
        let texts = cx.global::<Texts>().revision();
        Self { badges: prefs.badges, sort: prefs.sort, trainer_only: prefs.with_trainer_only, show_hidden: prefs.show_hidden, texts }
    }
}

impl Marks {
    fn section(&self, id: &GameId) -> usize {
        if self.hidden.contains(id) { HIDDEN } else { usize::from(!self.favorites.contains_key(id)) }
    }
}

impl Sidebar {
    /// After a change in Settings: the list's prefs and the language change the rows, a slider's drag or a game's pick none.
    pub(super) fn follow_prefs(&mut self, cx: &App) {
        let was = mem::replace(&mut self.listing, Listing::of(&self.settings, cx));
        if (was.sort, was.trainer_only) != (self.listing.sort, self.listing.trainer_only) {
            self.relist(cx);
        } else if was.show_hidden != self.listing.show_hidden {
            self.refilter(cx);
        } else if was != self.listing {
            self.rebadge(cx);
        }
    }

    pub(super) fn relist(&mut self, cx: &App) {
        self.row_menu.close();
        self.refresh_away(cx);
        let mut sections: [Vec<Entry>; 3] = Default::default();
        for game in self.library.read(cx).games() {
            sections[self.marks.section(&game.id)].push(Entry::Game(Listed {
                key: hash(&game.id),
                game: game.clone(),
                marks: Vec::new(),
                faint: false,
                label: SharedString::default(),
            }));
        }
        for (at, game) in self.away.iter().enumerate() {
            sections[self.marks.section(&game.id)].push(Entry::Away(at));
        }
        self.sections = sections;
        self.rebadge(cx);
        if self.listing.trainer_only {
            self.sections[1].retain(|entry| !matches!(entry, Entry::Game(listed) if listed.faint));
        }
        self.sort();
        self.places = self.sections.iter().flatten().map(|entry| self.entry_key(entry)).zip(0..).collect();
        self.refilter(cx);
    }

    pub(super) fn entry_key(&self, entry: &Entry) -> u64 {
        match entry {
            Entry::Game(listed) => listed.key,
            Entry::Away(at) => hash(&self.away[*at].id),
        }
    }

    /// Makes every row's marks again, from the engines on, the run and the badges' choice. Hidden, they are not drawn but
    /// still said.
    pub(super) fn rebadge(&mut self, cx: &App) {
        let library = self.library.read(cx);
        let switches = library.engines(cx);
        let engines: Vec<Engine> = (0..)
            .zip(switches.list())
            .filter(|(_, (_, on))| *on)
            .map(|(place, (engine, _))| Engine { id: engine.id.clone(), tag: said(cx, &engine.tag), role: hue(place) })
            .collect();
        self.look = match self.listing.badges {
            Badges::Text if engines.len() < 2 => Badges::Dots,
            badges => badges,
        };
        let history = |id| match (self.listing.sort, self.marks.played.get(id)) {
            (Sort::LastPlayed, Some(&(at, _))) if at > 0 => {
                day(cx, at).map(|date| tf(cx, key::LIBRARY_PLAYED_ON, &[("date", Arg::Str(&date))]))
            }
            (Sort::MostPlayed, Some(&(_, secs))) => Some(played(secs, cx)),
            _ => None,
        };
        self.not_installed[0].word = t(cx, key::TRAINER_NOT_INSTALLED);
        for away in &mut self.away {
            away.label = label(&away.name, &self.not_installed, history(&away.id));
        }
        let words = Words {
            live: t(cx, key::LIBRARY_LIVE),
            waiting: t(cx, key::LIBRARY_WAITING),
            outdated: t(cx, key::LIBRARY_OUTDATED),
            no_trainer: t(cx, key::LIBRARY_NO_TRAINER),
        };
        let look = Look { engines: &engines, words: &words, alone_marked: library.no_catalog() };
        let count =
            |tag: &str, held: usize| tf(cx, key::LIBRARY_ENGINE_COUNT, &[("engine", Arg::Str(tag)), ("count", Arg::Num(held as f64))]);
        let (live, waiting) = (self.marks.live.as_ref(), self.marks.waiting.as_ref());
        for listed in self.sections.iter_mut().flatten().filter_map(|entry| match entry {
            Entry::Game(listed) => Some(listed),
            Entry::Away(_) => None,
        }) {
            let run = match Some(&listed.game.id) {
                id if id == live => Run::Live,
                id if id == waiting => Run::Waiting,
                _ => Run::Idle,
            };
            (listed.marks, listed.faint) = marks(&listed.game, run, &look, count);
            listed.label = label(&listed.game.name, &listed.marks, history(&listed.game.id));
        }
    }

    pub(super) fn search<'a>(&'a self, entry: &'a Entry) -> &'a str {
        match entry {
            Entry::Game(listed) => &listed.game.search,
            Entry::Away(at) => &self.away[*at].search,
        }
    }
}

/// Shared by accessibility and the row's status tips.
fn label(name: &str, marks: &[Mark], history: Option<SharedString>) -> SharedString {
    let mut label = name.to_owned();
    for detail in marks.iter().map(|mark| &mark.word).chain(history.iter()) {
        label.push_str(", ");
        label.push_str(detail);
    }
    label.into()
}

#[test]
fn hidden_takes_priority_over_a_favorite() {
    let id = GameId::parse("test:game").unwrap();
    let mut marks = Marks::default();
    marks.favorites.insert(id.clone(), None);
    assert_eq!(marks.section(&id), 0);
    marks.hidden.insert(id.clone());
    assert_eq!(marks.section(&id), HIDDEN);
}
