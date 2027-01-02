use std::{collections::HashMap, sync::Arc};

use blocking::unblock;
use client::library::{
    GameId,
    tables::{Table, TableIndex},
};
use futures::StreamExt;
use gpui_kit::{App, Context, Entity, EventEmitter, SharedString, Task, Window};
use i18n::Arg;
use model::{Ref, discovery::Finder};
use tweak_ui::{Role, widgets::toast};

use super::super::{Doing, Library, LibraryEvent, TablesChanged, tables_list::TablesList};
use crate::{
    run::{RunEvent, Runs},
    ui::{
        key, say,
        text::{Texts, day, t, tf},
    },
};

#[derive(Default)]
pub(in crate::library) struct Shelf {
    index: Arc<TableIndex>,
    named: Vec<Arc<Table>>,
    summaries: Vec<SharedString>,
    positions: HashMap<Ref, usize>,
    finders: Vec<(Arc<dyn Finder>, crate::ui::Credit)>,
    work: Option<Task<()>>,
}

pub struct Indexed;
impl EventEmitter<Indexed> for Library {}
pub struct BrowseFinders;
impl EventEmitter<BrowseFinders> for Library {}

impl Library {
    pub fn bind_tables(&mut self, runs: &Entity<Runs>, window: &mut Window, cx: &mut Context<Self>) {
        let mut writes = self.selections.writes();
        let writer = cx.spawn_in(window, async move |_, cx| {
            while let Some(result) = writes.next().await {
                if let Err(error) = result {
                    log::warn!("selection: {error:#}");
                    _ = cx.update(|window, cx| say(toast(t(cx, key::TABLES_SAVE_FAILED)).role(Role::Danger), window, cx));
                }
            }
        });
        let mut writer = Some(writer);
        cx.on_app_quit(move |library, _| {
            library.selections.close_writes();
            writer.take().unwrap_or_else(|| Task::ready(()))
        })
        .detach();
        cx.observe_global::<Texts>(Self::summarize).detach();
        cx.subscribe(&cx.entity(), |library, _, _: &TablesChanged, cx| library.reindex(cx)).detach();
        cx.subscribe(&cx.entity(), |library, _, event: &LibraryEvent, cx| match event {
            LibraryEvent::Opened => library.match_name(cx),
            LibraryEvent::Importing if matches!(library.importing().map(|i| &i.doing), Some(Doing::Replace(_))) => library.reindex(cx),
            LibraryEvent::ImportChanged if library.importing().is_none_or(|i| i.ended.is_some()) => library.reindex(cx),
            _ => (),
        })
        .detach();
        cx.subscribe(runs, |library, _, event: &RunEvent, cx| {
            if event.changes_state() {
                library.reindex(cx);
            }
        })
        .detach();
        self.reindex(cx);
    }

    /// The extension host mounts only slots the user enabled after startup agreements.
    pub fn finder_slot(&mut self, finder: &Arc<dyn Finder>, credit: Option<crate::ui::Credit>, cx: &mut Context<Self>) {
        if let Some(credit) = credit {
            self.shelf.finders.push((finder.clone(), credit));
        } else if let Some(at) = self.shelf.finders.iter().position(|(f, _)| Arc::ptr_eq(f, finder)) {
            self.shelf.finders.remove(at);
        }
        cx.emit(Indexed);
        cx.notify();
    }

    pub(in crate::library) fn import_positions(&mut self) {
        self.shelf.positions = self.imports.iter().enumerate().map(|(i, t)| (t.offer.id.clone(), i)).collect();
    }

    pub(in crate::library) fn import_position(&self, id: &Ref) -> Option<usize> {
        self.shelf.positions.get(id).copied()
    }

    pub(in crate::library) fn reindex(&mut self, cx: &mut Context<Self>) {
        let imports = self.imports.clone();
        let games = self.games().to_vec();
        let groups = self.selections.groups().clone();
        let holds = self.holds.clone();
        let reading = self
            .importing()
            .and_then(|i| match &i.doing {
                Doing::Replace(id) if i.ended.is_none() => Some(id.clone()),
                _ => None,
            })
            .into_iter()
            .collect();
        self.shelf.work = Some(cx.spawn(async move |view, cx| {
            let index = unblock(move || TableIndex::new(&imports, &groups, &games, &holds, &reading)).await;
            _ = view.update(cx, |library, cx| {
                library.shelf.index = Arc::new(index);
                library.match_name(cx);
            });
        }));
    }

    fn match_name(&mut self, cx: &mut Context<Self>) {
        self.shelf.named = self.opened().map(|game| self.shelf.index.named(&game.name)).unwrap_or_default();
        self.summarize(cx);
        cx.emit(Indexed);
    }

    fn summarize(&mut self, cx: &mut Context<Self>) {
        self.shelf.summaries = self
            .shelf
            .named
            .iter()
            .take(3)
            .map(|table| {
                let mut meta = tf(cx, key::PAGE_TABLE_MODS, &[("count", Arg::Num(table.mods.into()))]);
                if let Some(trust) = table.code {
                    let code =
                        t(cx, if trust == model::Trust::Trusted { key::SOURCES_TABLE_CODE_TRUSTED } else { key::SOURCES_TABLE_CODE_OFF });
                    meta = tf(cx, key::TABLES_MODS_CODE, &[("mods", Arg::Str(&meta)), ("code", Arg::Str(&code.to_lowercase()))]);
                }
                if let Some(date) = table.imported.and_then(|secs| day(cx, secs)) {
                    let when = tf(cx, key::CHEATS_TABLE_IMPORTED, &[("day", Arg::Str(&date))]);
                    meta = tf(cx, key::TABLES_MODS_IMPORTED, &[("mods", Arg::Str(&meta)), ("when", Arg::Str(&when))]);
                }
                meta
            })
            .collect();
        cx.notify();
    }

    /// The three newest name matches with their captions for the game page.
    pub fn table_suggestions(&self) -> impl Iterator<Item = (&Arc<Table>, SharedString)> {
        self.shelf.named.iter().zip(self.shelf.summaries.iter().cloned())
    }

    pub fn add_table(
        &self,
        source: &model::SourceId,
        finder: Arc<dyn Finder>,
        entry: &model::discovery::Entry,
    ) -> futures::stream::BoxStream<'static, model::ImportStep<model::Imported>> {
        self.registry.add_table(source, finder, entry)
    }
    pub fn table_index(&self) -> &Arc<TableIndex> {
        &self.shelf.index
    }
    /// How many tables a new group of `game` takes in.
    pub fn to_group(&self, game: &client::library::GameId) -> usize {
        let engine = self.table_import().map(|(_, kind)| &kind.engine);
        engine.map_or(0, |engine| self.selections.to_group(game, engine, &self.shelf.index))
    }
    pub fn named_tables(&self) -> &[Arc<Table>] {
        &self.shelf.named
    }
    pub fn table_count(&self) -> usize {
        self.shelf.index.len()
    }
    pub fn can_choose(&self) -> bool {
        self.table_count() > 0 || self.finders().any(|f| !f.tables().is_empty())
    }
    pub fn sites(&self) -> impl Iterator<Item = &model::discovery::Site> {
        self.finders().flat_map(|finder| finder.sites()).filter(|site| site.host.is_some())
    }
    /// Only a single online provider owns the Find action. Packs live in Choose instead.
    pub fn finder_credit(&self) -> Option<&crate::ui::Credit> {
        let mut online = self.finder_slots().filter(|(f, _)| f.sites().iter().any(|site| site.host.is_some()));
        let (_, credit) = online.next()?;
        online.next().is_none().then_some(credit)
    }
    pub fn finders(&self) -> impl Iterator<Item = &Arc<dyn Finder>> {
        self.finder_slots().map(|(finder, _)| finder)
    }
    fn finder_slots(&self) -> impl Iterator<Item = &(Arc<dyn Finder>, crate::ui::Credit)> {
        self.shelf.finders.iter().enumerate().filter_map(|(at, slot)| {
            (slot.0.current() && !self.shelf.finders[..at].iter().any(|(f, _)| Arc::ptr_eq(f, &slot.0))).then_some(slot)
        })
    }
}

pub fn choose_for(library: &Entity<Library>, game: &GameId, window: &mut Window, cx: &mut App) {
    TablesList::choose(library.clone(), game, window, cx);
}

pub fn find_for(library: &Entity<Library>, game: &GameId, window: &mut Window, cx: &mut App) {
    if library.read(cx).sites().next().is_none() {
        library.update(cx, |_, cx| cx.emit(BrowseFinders));
    } else {
        crate::discovery::open(library, Some(game), window, cx);
    }
}
