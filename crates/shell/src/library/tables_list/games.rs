use std::{collections::HashSet, rc::Rc};

use client::library::{GameId, GroupId, TableAction, tables::Section};
use gpui_kit::{App, Context, Div, Entity, SharedString, Stateful, Window, prelude::*};
use model::Ref;
use tweak_ui::{
    Role, tokens,
    widgets::{Dropdown, MenuEvent, MultiSelection, picture, toast},
};

use super::{Grid, Id, Library, failed};
use crate::ui::{key, say, text::t};

/// Keep the options stable while a link changes the library beneath the open field.
pub(super) struct Games {
    target: Option<Id>,
    tables: Vec<Ref>,
    games: Rc<[GameId]>,
    labels: Rc<[SharedString]>,
    checks: MultiSelection,
}

fn group(target: Option<&Id>) -> Option<GroupId> {
    match target {
        Some(Id::Heading(Section::Group(group))) => *group,
        _ => None,
    }
}

pub(super) fn thumbnail(library: Entity<Library>, games: Rc<[GameId]>) -> impl Fn(usize, &App) -> Div {
    move |at, cx| {
        let game = games.get(at).and_then(|id| library.read(cx).game(id));
        gpui_kit::div().when_some(game, |row, game| {
            row.child(
                picture(SharedString::from(game.name.clone()), game.thumbnail.clone().map(crate::ui::art::source)).size(18.).decoration(),
            )
        })
    }
}

impl Games {
    pub(super) fn refresh(&mut self, library: &Library) {
        let mut tables = self.tables.iter().filter_map(|id| library.table_index().get(id));
        let Some(first) = tables.next() else { return };
        let mut checked: HashSet<_> = first.games.iter().map(|g| &g.id).collect();
        for table in tables {
            if checked.is_empty() {
                break;
            }
            let games = table.games.iter().map(|g| &g.id).collect::<HashSet<_>>();
            checked.retain(|id| games.contains(id));
        }
        self.checks.set_selected(self.games.iter().enumerate().filter_map(|(at, game)| checked.contains(game).then_some(at)));
    }
}

impl Grid {
    pub(super) fn choosing(&self, target: &Id) -> bool {
        self.games.as_ref().is_some_and(|picker| picker.target.as_ref() == Some(target))
    }

    pub(super) fn games(&mut self, target: Option<Id>, cx: &mut Context<Self>) {
        let library = self.library.read(cx);
        let owner = group(target.as_ref());
        let owned = library.selections.groups().by_game();
        let options = library.games().iter().filter(|game| owner.is_none_or(|id| owned.get(&game.id).is_none_or(|other| *other == id)));
        let (games, mut labels): (Vec<_>, Vec<_>) = options.map(|g| (g.id.clone(), SharedString::from(g.name.clone()))).unzip();
        if owner.is_some() {
            labels.push(t(cx, key::GROUP_NEW_NO_GAME));
        }
        let labels: Rc<[_]> = labels.into();
        let checks = MultiSelection::new(labels.clone(), [], t(cx, key::TABLES_NO_GAME));
        let tables = if owner.is_some() { vec![] } else { self.ids(target.as_ref()) };
        let mut games = Games { target, tables, games: games.into(), labels, checks };
        games.refresh(library);
        self.games = Some(games);
        cx.notify();
    }

    pub(super) fn game_menu(&self, face: Stateful<Div>, target: Option<Id>, cx: &Context<Self>) -> Dropdown {
        let width = tokens(cx).px(268.);
        let name = t(
            cx,
            match &target {
                None => key::TABLES_USE_FOR,
                Some(Id::Heading(_)) => key::GROUP_GAME,
                _ => key::TABLES_CHOOSE_GAME,
            },
        );
        let current = self.games.as_ref().filter(|picker| picker.target == target);
        let weak = cx.weak_entity();
        let event = move |event, window: &mut Window, cx: &mut App| {
            _ = weak.update(cx, |grid, cx| match event {
                MenuEvent::Open(true) => grid.games(target.clone(), cx),
                _ if grid.games.as_ref().is_none_or(|picker| picker.target != target) => (),
                MenuEvent::Open(false) => {
                    grid.games = None;
                    cx.notify();
                }
                MenuEvent::Pick(at) => grid.pick_game(at, window, cx),
            });
        };
        let Some(picker) = current else {
            return Dropdown::windowed(move |_| face, name, Rc::default(), None, width, event);
        };
        let filter = t(cx, key::TABLES_FILTER);
        let none = t(cx, key::LIBRARY_NO_MATCH);
        let menu = if let Some(id) = group(picker.target.as_ref()) {
            let owner = self.library.read(cx).selections.groups().get(id).and_then(|g| g.game.as_ref());
            let at = picker.games.iter().position(|id| Some(id) == owner).unwrap_or(picker.games.len());
            Dropdown::windowed(move |_| face, name, picker.labels.clone(), at, width, event).search(filter, none)
        } else {
            Dropdown::multi(face, name, picker.checks.clone(), width, event).search(filter, none).search_hint(t(cx, key::TABLES_SHARED))
        };
        menu.option_lead(thumbnail(self.library.clone(), picker.games.clone())).open(true)
    }

    fn pick_game(&mut self, at: usize, window: &mut Window, cx: &mut Context<Self>) {
        let Some(picker) = &self.games else { return };
        let game = picker.games.get(at);
        if let Some(id) = group(picker.target.as_ref()) {
            self.library.update(cx, |lib, cx| {
                let Some((_, kind)) = lib.table_import() else { return };
                let engine = kind.engine.clone();
                if game.is_some_and(|game| lib.holds.holds_engine(game, &engine)) {
                    say(toast(t(cx, key::SOURCES_HELD)).role(Role::Warning), window, cx);
                } else if lib.selections.group_game(id, game, &engine, &lib.imports, &lib.holds).is_ok() {
                    lib.relink(cx);
                } else {
                    failed(window, cx);
                }
            });
            self.games = None;
            self.focus.focus(window, cx);
            cx.notify();
        } else if let Some(game) = game {
            let action = if picker.checks.contains(at) { TableAction::Remove(game.clone()) } else { TableAction::Use(game.clone()) };
            self.library.update(cx, |lib, cx| lib.edit_tables(action, &picker.tables, &[], window, cx));
        }
    }
}
