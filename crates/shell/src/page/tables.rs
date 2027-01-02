//! An importing engine's line under the game's name: its tables as a select (the one in use checked, each removable,
//! then the import and the list of all), what the one in use counts and whose it is.

use std::{rc::Rc, sync::Arc};

use client::library::{Choice, Game, GameId};
use gpui_kit::{
    AnyElement, App, Context, Div, Entity, IntoElement, Render, SharedString, Window, base::Align, component::h_flex, prelude::*,
};
use i18n::Arg;
use model::{Ref, SourceId};
use tweak_ui::{
    Text, tokens,
    widgets::{Dropdown, MenuEvent, WithTip, icon, select, text, tip},
};

use crate::{
    library::{Library, choose_for, find_for, import, remove_from_game, use_tables},
    run::Runs,
    trainer::Trainers,
    ui::{
        assets::Icon,
        key, redraw_on,
        text::{t, tf},
    },
};

/// Opens Settings on what the source has.
pub type OpenSources = Rc<dyn Fn(&SourceId, &mut Window, &mut App)>;

pub struct TableSelect {
    library: Entity<Library>,
    trainers: Entity<Trainers>,
    open_sources: OpenSources,
    open: Option<Options>,
}

struct Options {
    game: Arc<Game>,
    labels: Rc<[SharedString]>,
    tables: Rc<[(Ref, u32)]>,
    named: bool,
    /// Below the tables, in this order.
    actions: Vec<Action>,
}

#[derive(Clone, Copy, PartialEq)]
enum Action {
    Choose,
    Import,
    Settings,
    Find,
}

impl Options {
    fn new(game: &Arc<Game>, library: &Library, cx: &App) -> Self {
        let mut labels = Vec::new();
        let mut tables = Vec::new();
        for choice in game.active_tab().into_iter().flat_map(|tab| tab.choices()) {
            labels.push(SharedString::from(choice.name.as_ref()));
            tables.push((choice.offer.id.clone(), choice.offer.cheats));
        }
        let named = tables.is_empty();
        if named {
            for table in library.named_tables() {
                labels.push(SharedString::from(table.name.as_ref()));
                tables.push((table.id.clone(), table.mods));
            }
        }
        let mut actions = vec![Action::Choose, Action::Import, Action::Settings, Action::Find];
        actions.retain(|action| *action != Action::Choose || library.can_choose());
        labels.extend(actions.iter().map(|action| {
            let label = match action {
                Action::Choose => key::PAGE_TABLES_CHOOSE,
                Action::Import => key::PAGE_TABLE_IMPORT,
                Action::Settings => key::PAGE_TABLE_ALL,
                Action::Find if library.sites().next().is_some() => key::TABLES_FIND,
                Action::Find => key::TABLES_GET_FINDER,
            };
            t(cx, label)
        }));
        Self { game: game.clone(), labels: labels.into(), tables: tables.into(), named, actions }
    }
}

impl TableSelect {
    pub fn new(
        library: Entity<Library>,
        trainers: Entity<Trainers>,
        runs: Entity<Runs>,
        open_sources: OpenSources,
        cx: &mut Context<Self>,
    ) -> Self {
        redraw_on(&[&library, &trainers, &runs], cx);
        Self { library, trainers, open_sources, open: None }
    }

    fn available(&self, game: &Arc<Game>, cx: &App) -> bool {
        self.library.read(cx).opened().is_some_and(|open| Arc::ptr_eq(open, game)) && !self.library.read(cx).held(&game.id)
    }

    fn select(&self, game: &Arc<Game>, current: Option<&Choice>, cx: &Context<Self>) -> Option<AnyElement> {
        let tk = tokens(cx);
        let source = game.engine.as_ref().and_then(|engine| self.library.read(cx).import_kind(engine)).map(|(source, _)| source.clone())?;
        let shown = match current {
            Some(table) => SharedString::from(table.name.as_ref()),
            None => t(cx, key::PAGE_TABLE_NONE),
        };
        let face = h_flex().gap(tk.u(1.5)).child(icon(Icon::FileImport.path(), 13., tk.color.text_2)).child(shown.clone());
        let trigger = select("table", face, cx).min_w(tk.px(160.));
        let (view, drawn) = (cx.weak_entity(), game.clone());
        let on_event = move |event, window: &mut Window, cx: &mut App| {
            _ = view.update(cx, |view, cx| view.menu_event(event, &drawn, &source, window, cx));
        };
        let current = current.map(|_| 0);
        let name = t(cx, key::PAGE_TABLES);
        let Some(options) = &self.open else {
            let held = self.library.read(cx).held(&game.id);
            let menu = Dropdown::new(move |_| trigger, name, [shown], current, on_event).disabled(held);
            return Some(if held { menu.tip(tip(t(cx, key::SOURCES_HELD))).into_any_element() } else { menu.into_any_element() });
        };
        let (view, drawn, tables) = (cx.weak_entity(), game.clone(), options.tables.clone());
        let on_act = move |at: usize, _action: usize, window: &mut Window, cx: &mut App| {
            _ = view.update(cx, |view, cx| view.remove(&drawn, at, window, cx));
        };
        let count = tables.len();
        let named = options.named;
        let remove = t(cx, key::PAGE_TABLE_REMOVE);
        let width = if count == 0 && !options.actions.contains(&Action::Choose) { 268. } else { 360. };
        let mut menu = Dropdown::windowed(move |_| trigger, name, options.labels.clone(), current, tk.px(width), on_event)
            .footer(count)
            .details(move |at, cx| {
                let meta = tf(cx, key::PAGE_TABLE_MODS, &[("count", Arg::Num(tables[at].1.into()))]);
                (meta, if named { vec![] } else { vec![(Icon::Close.path(), remove.clone())] })
            })
            .on_act(on_act)
            .align(Align::Start)
            .open(true);
        if count > 0 {
            menu = menu.group(0, t(cx, if named { key::PAGE_TABLES_WITH_NAME } else { key::PAGE_TABLES_YOURS }), None);
        }
        let credit = self.library.read(cx).finder_credit().cloned();
        for (action, at) in options.actions.iter().zip(count..) {
            menu = match (action, &credit) {
                (Action::Choose, _) => menu.icon(at, Icon::Table.path()).meta(at, self.library.read(cx).table_count().to_string()),
                (Action::Import, _) => menu.icon(at, Icon::FileImport.path()),
                (Action::Settings, _) => menu.icon(at, Icon::Settings.path()).meta(at, t(cx, key::PAGE_TABLE_SETTINGS)),
                (Action::Find, Some(credit)) => menu.meta(at, credit.name.clone()),
                (Action::Find, None) => menu.icon(at, Icon::Search.path()),
            };
        }
        if named || credit.is_some() {
            let find = options.actions.iter().position(|action| *action == Action::Find).map(|at| count + at);
            menu = menu.option_lead(move |index, cx| {
                if Some(index) == find
                    && let Some(credit) = &credit
                {
                    return credit.picture(16.).into_any_element();
                }
                if named && index < count {
                    return icon(Icon::Table.path(), 14., tokens(cx).color.text_3).into_any_element();
                }
                gpui_kit::Empty.into_any_element()
            });
        }
        Some(menu.into_any_element())
    }

    /// `game`: as the menu was drawn for it.
    fn menu_event(&mut self, event: MenuEvent, game: &Arc<Game>, source: &SourceId, window: &mut Window, cx: &mut Context<Self>) {
        if !self.available(game, cx) {
            return;
        }
        match event {
            MenuEvent::Open(open) => self.open = open.then(|| Options::new(game, self.library.read(cx), cx)),
            MenuEvent::Pick(at) => {
                let Some(options) = self.open.take() else { return };
                match (options.tables.get(at), at.checked_sub(options.tables.len()).and_then(|at| options.actions.get(at))) {
                    (Some((id, _)), _) if options.named => {
                        use_tables(&self.library, &game.id, std::slice::from_ref(id), window, cx);
                    }
                    (Some((id, _)), _) => {
                        self.library.update(cx, |lib, cx| lib.set_trainer(&game.id, Some(id), cx));
                    }
                    (_, Some(Action::Choose)) => choose_for(&self.library, &game.id, window, cx),
                    (_, Some(Action::Import)) => import(&self.library, Some(game.id.clone()), source.clone(), None, cx),
                    (_, Some(Action::Settings)) => (self.open_sources)(source, window, cx),
                    (_, Some(Action::Find)) => find_for(&self.library, &game.id, window, cx),
                    (None, None) => (),
                }
            }
        }
        cx.notify();
    }

    fn remove(&mut self, game: &Arc<Game>, at: usize, window: &mut Window, cx: &mut Context<Self>) {
        let Some(options) = self.open.take() else { return };
        cx.notify();
        if !options.named
            && self.available(game, cx)
            && let Some((id, _)) = options.tables.get(at)
        {
            remove_from_game(&self.library, &game.id, id, window, cx);
        }
    }
}

impl Render for TableSelect {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let tk = tokens(cx);
        let row = h_flex().flex_wrap().items_center().gap_x(tk.u(2.5)).gap_y(tk.u(1.)).text_color(tk.color.text_3);
        let Some(game) = self.library.read(cx).opened() else {
            self.open = None;
            return row;
        };
        if self.open.as_ref().is_some_and(|options| !self.available(&options.game, cx)) {
            self.open = None;
        }
        let tab = game.active_tab();
        let current = tab.and_then(|tab| tab.current.as_ref());
        let slash = || text(Text::Meta, "/", cx).text_color(tk.color.text_4);
        let counts = current.map(|current| self.counts(&game.id, current, cx));
        let mine = current.is_some_and(|choice| choice.asset.is_none());
        row.children(self.select(game, current, cx))
            .when_some(counts, |row, counts| row.child(slash()).child(counts))
            .when(mine, |row| row.child(slash()).child(text(Text::Meta, t(cx, key::PAGE_TABLE_YOURS), cx)))
    }
}

impl TableSelect {
    /// The mods of `current`, and how many wait for a script and cannot be set once its sheet is in.
    fn counts(&self, game: &GameId, current: &Choice, cx: &App) -> Div {
        let tk = tokens(cx);
        let sheet = self.trainers.read(cx).sheet(game).filter(|sheet| sheet.trainer == current.offer.id).map(|sheet| sheet.counts());
        let dot = || text(Text::Meta, "·", cx).text_color(tk.color.text_4);
        let mods = sheet.map_or(current.offer.cheats as usize, |counts| counts.work + counts.wait);
        let said = |key, count: usize| text(Text::Meta, tf(cx, key, &[("count", Arg::Num(count as f64))]), cx);
        let row = h_flex().gap(tk.u(1.5)).child(said(key::PAGE_TABLE_MODS, mods));
        match sheet {
            Some(counts) => row
                .when(counts.wait > 0, |row| row.child(dot()).child(said(key::PAGE_TABLE_WAIT, counts.wait)))
                .when(counts.unsupported > 0, |row| row.child(dot()).child(said(key::CHEATS_UNSUPPORTED_COUNT, counts.unsupported))),
            None => row,
        }
    }
}
