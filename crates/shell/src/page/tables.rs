//! An importing engine's line under the game's name: its tables as a select (the one in use checked, each removable,
//! then the import and the list of all), what the one in use counts and whose it is.

use std::{rc::Rc, sync::Arc};

use client::library::{Choice, Game, GameId};
use gpui_kit::{
    AnyElement, App, Context, Div, Entity, IntoElement, Render, SharedString, Window, base::Align, component::h_flex, prelude::*, px,
};
use i18n::Arg;
use model::SourceId;
use tweak_ui::{
    Text, tokens,
    widgets::{Dropdown, MenuEvent, WithTip, icon, select, text, tip},
};

use crate::{
    library::{Library, import, remove_from_game},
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
    open: Option<(Arc<Game>, Rc<[SharedString]>)>,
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
        let trigger = select("table", face, cx).min_w(px(160.));
        let (view, drawn) = (cx.weak_entity(), game.clone());
        let on_event = move |event, window: &mut Window, cx: &mut App| {
            _ = view.update(cx, |view, cx| view.menu_event(event, &drawn, &source, window, cx));
        };
        let current = current.map(|_| 0);
        let name = t(cx, key::PAGE_TABLES);
        let Some((_, labels)) = &self.open else {
            let held = self.library.read(cx).held(&game.id);
            let menu = Dropdown::new(move |_| trigger, name, [shown], current, on_event).disabled(held);
            return Some(if held { menu.tip(tip(t(cx, key::SOURCES_HELD))).into_any_element() } else { menu.into_any_element() });
        };
        let (view, drawn, tables) = (cx.weak_entity(), game.clone(), game.clone());
        let on_act = move |at: usize, _action: usize, window: &mut Window, cx: &mut App| {
            _ = view.update(cx, |view, cx| view.remove(&drawn, at, window, cx));
        };
        let (count, remove) = (choices(game).count(), t(cx, key::PAGE_TABLE_REMOVE));
        let menu = Dropdown::windowed(move |_| trigger, name, labels.clone(), current, px(360.), on_event)
            .group(0, t(cx, key::PAGE_TABLES_YOURS), None)
            .footer(count)
            .details(move |at, cx| {
                let choice = choices(&tables).nth(at).unwrap();
                let meta = tf(cx, key::PAGE_TABLE_MODS, &[("count", Arg::Num(choice.offer.cheats.into()))]);
                (meta, vec![(Icon::Close.path(), remove.clone())])
            })
            .icon(count, Icon::FileImport.path())
            .icon(count + 1, Icon::Settings.path())
            .meta(count + 1, t(cx, key::PAGE_TABLE_SETTINGS))
            .on_act(on_act)
            .align(Align::Start)
            .open(true);
        Some(menu.into_any_element())
    }

    /// `game`: as the menu was drawn for it.
    fn menu_event(&mut self, event: MenuEvent, game: &Arc<Game>, source: &SourceId, window: &mut Window, cx: &mut Context<Self>) {
        if !self.available(game, cx) {
            return;
        }
        match event {
            MenuEvent::Open(open) => self.open = open.then(|| (game.clone(), labels(game, cx))),
            MenuEvent::Pick(at) => {
                self.open = None;
                self.pick(game, at, source, window, cx);
            }
        }
        cx.notify();
    }

    /// Row `at` of the menu, as `labels` lists them.
    fn pick(&self, game: &Game, at: usize, source: &SourceId, window: &mut Window, cx: &mut Context<Self>) {
        match choices(game).nth(at) {
            Some(choice) => {
                self.library.update(cx, |library, cx| library.set_trainer(&game.id, Some(choice.clone()), cx));
            }
            None if at == choices(game).count() => import(&self.library, Some(game.id.clone()), source.clone(), None, cx),
            None => (self.open_sources)(source, window, cx),
        }
    }

    fn remove(&mut self, game: &Arc<Game>, at: usize, window: &mut Window, cx: &mut Context<Self>) {
        let Some(choice) = choices(game).nth(at) else { return };
        self.open = None;
        cx.notify();
        if self.available(game, cx) {
            remove_from_game(&self.library, &game.id, &choice.offer.id, window, cx);
        }
    }
}

/// The tables of the engine `game` uses.
fn choices(game: &Game) -> impl Iterator<Item = &Choice> {
    game.active_tab().into_iter().flat_map(|tab| tab.choices())
}

/// The menu's rows: the tables, the import and the list of all.
fn labels(game: &Game, cx: &App) -> Rc<[SharedString]> {
    let tables = choices(game).map(|choice| SharedString::from(choice.name.as_ref()));
    tables.chain([t(cx, key::PAGE_TABLE_IMPORT), t(cx, key::PAGE_TABLE_ALL)]).collect()
}

impl Render for TableSelect {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let tk = tokens(cx);
        let row = h_flex().flex_wrap().items_center().gap_x(tk.u(2.5)).gap_y(tk.u(1.)).text_color(tk.color.text_3);
        let Some(game) = self.library.read(cx).opened() else {
            self.open = None;
            return row;
        };
        if self.open.as_ref().is_some_and(|(from, _)| !self.available(from, cx)) {
            self.open = None;
        }
        let tab = game.active_tab();
        let current = tab.and_then(|tab| tab.current.as_ref());
        let slash = || text(Text::Meta, "/", cx).text_color(tk.color.text_4);
        let counts = current.map(|current| self.counts(&game.id, current, cx));
        let mine = current.is_some() || tab.is_some_and(|tab| !tab.kept.is_empty());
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
