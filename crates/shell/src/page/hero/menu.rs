//! The hero's menus: `⋯`, what the game and its engine take of their own, and a catalog game's ADD GAME.

use std::{iter, sync::Arc};

use client::{
    library::{Game, GameId, sources::Entry},
    profile::OverlayMode,
};
use gpui_kit::{App, Context, SharedString, WeakEntity, Window, base::Align, hash, prelude::*, px};
use i18n::{Arg, Key};
use tweak_ui::{
    Role, tokens,
    widgets::{Item, Menu, Size, Variant, icon, pressable},
};

use super::{Hero, action_icon};
use crate::{
    library::{SourcePick, pick_entry, pick_source, source_items, source_options, version_rows},
    overlay::{InGame, modes},
    page::list::toggle_hidden,
    run::process_items,
    ui::{
        assets::Icon,
        key,
        menu::choices,
        text::{t, text as said, tf},
    },
};

/// A menu's least width.
const MENU: f32 = 300.;
/// The game's own hotkeys switch: the app's, on, off.
const HOTKEYS: [(Key, Option<bool>); 3] = [(key::PAGE_AS_SETTINGS, None), (key::ON, Some(true)), (key::OFF, Some(false))];

impl Hero {
    /// ADD GAME: GET ON each store of the title, then the executable by hand, as the catalog record open.
    pub(super) fn add_game(&self, game: &Arc<Game>, cx: &Context<Self>) -> Menu {
        let caption = t(cx, key::PAGE_ADD_GAME);
        // The game's own: another one opened leaves its menu behind.
        let (id, name) = (("add-game", hash(&game.id)), caption.clone());
        let trigger = move |_: bool, cx: &App| {
            pressable(id, name.clone(), Variant::Solid, Role::Accent, Size::Lg, cx)
                .child(icon(Icon::Plus.path(), 13., tokens(cx).color.accent.fg))
                .child(name.clone())
        };
        let (game, picker) = (game.clone(), self.picker.downgrade());
        let items = move |cx: &App| {
            let stores = game.stores.iter().map(|(store, link)| {
                let link = link.clone();
                let item = Item::new(tf(cx, key::PAGE_GET_ON, &[("store", Arg::Str(store.name))])).icon(store.icon);
                item.on_pick(move |_, cx| cx.open_url(&link))
            });
            let manual = Item::new(t(cx, key::PAGE_ADD_MANUALLY)).icon(Icon::FilePlus.path()).rule();
            let manual = manual.when_some(game.record_id().cloned(), |item, record| {
                item.on_pick_in(&picker, move |picker, window, cx| picker.add_to(record.clone(), window, cx))
            });
            stores.chain([manual]).collect::<Vec<_>>()
        };
        Menu::new(caption, trigger, items).align(Align::End).width(px(MENU))
    }

    pub(super) fn more(&self, covered: bool, cx: &Context<Self>) -> Menu {
        let label = t(cx, key::PAGE_SOURCE);
        let (view, opened, name) = (cx.entity(), cx.weak_entity(), label.clone());
        let trigger = move |_: bool, cx: &App| action_icon("source", name.clone(), Icon::More, 15., tokens(cx).color.text_3, covered, cx);
        Menu::new(label, trigger, move |cx: &App| view.read(cx).more_items(&view.downgrade(), cx))
            .align(Align::End)
            .width(px(MENU))
            .tipped()
            .open(self.menu, move |open, _, cx| {
                _ = opened.update(cx, |hero, cx| {
                    hero.menu = open;
                    if open && let Some(game) = hero.library.read(cx).open_id() {
                        hero.load_branches(hero.runs.read(cx).holds(game), cx);
                    }
                    cx.notify();
                });
            })
    }

    /// The Version and Process branches' rows, for those the menu has.
    pub(super) fn load_branches(&self, held: bool, cx: &mut Context<Self>) {
        let library = self.library.read(cx);
        let Some(source) = library.opened().map(|game| source_options(library, game, held)) else { return };
        if source.has(&Entry::Version) {
            self.trainers.update(cx, |trainers, cx| trainers.load_releases(cx));
        }
        if source.has(&Entry::Process) {
            self.runs.update(cx, |runs, cx| runs.read_programs(cx));
        }
    }

    /// The game's group, then its engine's. A live game locks its install, not the other engines' trainer choices.
    fn more_items(&self, view: &WeakEntity<Self>, cx: &App) -> Vec<Item> {
        let library = self.library.read(cx);
        let Some(game) = library.opened() else { return Vec::new() };
        let profile = self.trainers.read(cx).game_profile(&game.id);
        let source = source_options(library, game, self.runs.read(cx).holds(&game.id));
        let engine = source.engine;
        let engines = library.engines(cx);
        let engine_name = engines.of(game).map(|engine| said(cx, &engine.name));
        // A game with no trainer has it as the bar's button.
        let play = (game.trained() && self.runs.read(cx).plays_alone(game)).then(|| {
            let item = Item::new(t(cx, key::RUN_PLAY_ALONE)).icon(Icon::PlayOutline.path()).group(t(cx, key::PAGE_MENU_GAME));
            picks(item, game, view, |hero, id, window, cx| hero.ask.update(cx, |ask, cx| ask.play_alone(id, window, cx)))
        });
        let row = |(at, (entry, caption, icon)): (usize, (Entry, SharedString, &'static str))| {
            let item = Item::new(caption)
                .icon(icon)
                .when(at == 0 && play.is_none(), |item| item.group(t(cx, key::PAGE_MENU_GAME)))
                .when_some(engine_name.clone().filter(|_| engine == Some(at)), Item::group);
            match entry {
                Entry::Source => self.source(item, game, view, cx),
                Entry::Version => self.version(item, game, view, cx),
                Entry::Process => self.process(item, game, view, cx),
                Entry::Overlay => self.overlay(item, game, profile.overlay(), view, cx),
                Entry::Hotkeys => self.keys(item, game, profile.hotkeys, view, cx),
                entry => picks(item, game, view, move |hero, id, window, cx| hero.pick(id, &entry, window, cx)),
            }
        };
        let rows: Vec<_> = source.rows(profile.hidden, cx).enumerate().map(row).collect();
        play.into_iter().chain(rows).chain((self.extra)(&game.id, cx)).collect()
    }

    /// `entry`, while the menu still has it: a run may have started since its row was drawn.
    fn pick(&self, id: &GameId, entry: &Entry, window: &mut Window, cx: &mut Context<Self>) {
        let library = self.library.read(cx);
        let Some(game) = library.opened() else { return };
        if !source_options(library, game, self.runs.read(cx).holds(id)).has(entry) {
            return;
        }
        match entry {
            Entry::Hide => toggle_hidden(&self.library, &self.trainers, id, window, cx),
            entry => pick_entry(&self.library, &self.picker, id.clone(), entry.clone(), window, cx),
        }
    }

    /// Where the game runs from, beside `item`.
    fn source(&self, item: Item, game: &Game, view: &WeakEntity<Self>, cx: &App) -> Item {
        let run = |pick: SourcePick| while_open(game, view, move |hero, id, _, cx| pick_source(&hero.library, id, pick.clone(), cx));
        let (rows, used) = source_items(self.library.read(cx), game, run, cx);
        item.branch(rows).when_some(used, Item::meta)
    }

    /// The trainer's releases beside `item`.
    fn version(&self, item: Item, game: &Game, view: &WeakEntity<Self>, cx: &App) -> Item {
        let trainers = self.trainers.read(cx);
        let shown = trainers.sheet(&game.id).and_then(|sheet| sheet.version.as_deref());
        let (rows, current, caption) = version_rows(trainers.releases(game), shown, cx);
        let rows = rows.into_iter().enumerate().map(|(at, (day, mods))| {
            let row = Item::new(day).current(current == Some(at));
            // With no count it is a note, not a release: they load, or there are none.
            let (Some(mods), Some(offer)) = (mods, game.offer()) else { return row.disabled(true) };
            let trainer = offer.id.clone();
            picks(row.meta(mods), game, view, move |hero, id, _, cx| {
                hero.trainers.update(cx, |trainers, cx| trainers.choose_release(id, &trainer, at, cx));
            })
        });
        item.branch(rows).when_some(caption, Item::meta)
    }

    fn process(&self, item: Item, game: &Game, view: &WeakEntity<Self>, cx: &App) -> Item {
        let choose = |row: Item, name: Option<SharedString>| {
            picks(row, game, view, move |hero, id, _, cx| {
                hero.library.update(cx, |library, cx| library.set_process(id, name.as_deref(), cx));
            })
        };
        let own = game.process.as_deref().map_or_else(|| t(cx, key::RUN_PROCESS_AUTO), |name| name.to_owned().into());
        item.branch(process_items(self.runs.read(cx), game.process.as_deref(), choose, cx)).meta(own)
    }

    fn overlay(&self, item: Item, game: &Game, own: Option<OverlayMode>, view: &WeakEntity<Self>, cx: &App) -> Item {
        let mode = InGame::preferred(own, self.settings.read(cx));
        let caption = modes().find(|(_, choice)| *choice == mode).map(|(caption, _)| summary(caption, own.is_none(), cx));
        let choose = |row: Item, mode| {
            picks(row, game, view, move |hero, id, _, cx| hero.trainers.update(cx, |trainers, cx| trainers.set_overlay(id, mode, cx)))
        };
        let rows = iter::once((key::PAGE_AS_SETTINGS, None)).chain(modes().map(|(caption, mode)| (caption, Some(mode))));
        choices(item, rows, own, choose, cx).when_some(caption, Item::meta)
    }

    fn keys(&self, item: Item, game: &Game, own: Option<bool>, view: &WeakEntity<Self>, cx: &App) -> Item {
        let on = self.hotkeys.read(cx).enabled_for(&game.id, cx);
        let choose = |row: Item, on| {
            picks(row, game, view, move |hero, id, _, cx| hero.trainers.update(cx, |trainers, cx| trainers.set_hotkeys(id, on, cx)))
        };
        choices(item, HOTKEYS, own, choose, cx).meta(summary(if on { key::ON } else { key::OFF }, own.is_none(), cx))
    }
}

/// `item`, whose pick is `act` (`while_open`).
fn picks(
    item: Item,
    game: &Game,
    view: &WeakEntity<Hero>,
    act: impl Fn(&mut Hero, &GameId, &mut Window, &mut Context<Hero>) + 'static,
) -> Item {
    item.on_pick(while_open(game, view, act))
}

/// `act` while `game`, whose menu it is in, is still the one open.
fn while_open(
    game: &Game,
    view: &WeakEntity<Hero>,
    act: impl Fn(&mut Hero, &GameId, &mut Window, &mut Context<Hero>) + 'static,
) -> impl Fn(&mut Window, &mut App) + 'static {
    let (id, view) = (game.id.clone(), view.clone());
    move |window, cx| {
        view.update(cx, |hero, cx| {
            if hero.library.read(cx).open_id() == Some(&id) {
                act(hero, &id, window, cx);
            }
        })
        .ok();
    }
}

/// What a setting of the game's own comes to: `inherited` from the app's.
fn summary(caption: Key, inherited: bool, cx: &App) -> SharedString {
    let value = t(cx, caption);
    if inherited { tf(cx, key::PAGE_INHERITED, &[("value", Arg::Str(&value))]) } else { value }
}
