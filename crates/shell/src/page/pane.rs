//! The open game's pane under the hero's bar: its banner, the cheat list, the map panel and the session, as `Panels`
//! lays them out. Its own view, drawn cached: a hover in the sidebar, the title bar or the status bar redraws the page
//! around it, not the cheat list.

use std::sync::Arc;

use client::library::Game;
use gpui_kit::{
    AnyElement, App, Axis, Context, Div, Entity, IntoElement, Render, ScrollHandle, Window, canvas,
    component::{h_flex, scroll::ScrollableElement, v_flex},
    div,
    prelude::*,
    px,
};
use tweak_ui::{tokens, widgets::pages};

use super::{
    hero::{Hero, alone, banner, pinned},
    owners::Owners,
    tables::TableSelect,
};
use crate::{
    cheats::CheatList,
    hotkeys::{Hotkeys, hotkeys_scope},
    library::{Library, Sidebar, vacant},
    map::{MapView, Maps, map_panel, paneled},
    run::{Runs, session_panel},
    settings::{Panels, Settings},
    trainer::Trainers,
    ui::redraw_on,
};

// Below this pane width the side panels drop under the cheat list.
const WIDE_PANE: f32 = 900.;
const SIDE_WIDTH: f32 = 280.;
const SESSION_WIDTH: f32 = 300.;

pub(super) struct Pane {
    library: Entity<Library>,
    trainers: Entity<Trainers>,
    runs: Entity<Runs>,
    hotkeys: Entity<Hotkeys>,
    settings: Entity<Settings>,
    maps: Entity<Maps>,
    map: Entity<MapView>,
    cheat_list: Entity<CheatList>,
    hero: Entity<Hero>,
    table_select: Entity<TableSelect>,
    /// The sidebar's width, copied by an observer: read in `render`, every hover of the sidebar would redraw the pane.
    sidebar: f32,
    /// The open game's place in the sidebar, copied as its width is.
    place: usize,
    /// The hero's bar stays over it.
    scroll: ScrollHandle,
}

impl Pane {
    pub(super) fn new(
        owners: &Owners,
        map: Entity<MapView>,
        cheat_list: Entity<CheatList>,
        hero: Entity<Hero>,
        table_select: Entity<TableSelect>,
        sidebar: &Entity<Sidebar>,
        cx: &mut Context<Self>,
    ) -> Self {
        let Owners { library, trainers, runs, hotkeys, settings, maps, .. } = owners;
        // `maps`: the map panel reads the open game's offers and the titles to link.
        redraw_on(&[library, trainers, runs, hotkeys, settings, maps, &cheat_list], cx);
        cx.observe(sidebar, |pane, sidebar, cx| {
            let (width, place) = (sidebar.read(cx).width(cx), sidebar.read(cx).place(cx));
            if (pane.sidebar, pane.place) != (width, place) {
                (pane.sidebar, pane.place) = (width, place);
                cx.notify();
            }
        })
        .detach();
        let (sidebar, place) = (sidebar.read(cx).width(cx), sidebar.read(cx).place(cx));
        let scroll = cheat_list.read(cx).page_scroll().clone();
        Self {
            library: library.clone(),
            trainers: trainers.clone(),
            runs: runs.clone(),
            hotkeys: hotkeys.clone(),
            settings: settings.clone(),
            maps: maps.clone(),
            map,
            cheat_list,
            hero,
            table_select,
            sidebar,
            place,
            scroll,
        }
    }

    fn map_panel(&self, game: &Arc<Game>, cx: &App) -> Div {
        map_panel(&self.map, &self.maps, &self.library, game, cx)
    }

    fn session(&self, game: &Game, strip: bool, cx: &App) -> Div {
        session_panel(self.runs.read(cx), self.trainers.read(cx), game, strip, hotkeys_scope(&self.hotkeys, &game.id, cx), cx)
    }

    /// The map panel and the session around `cheats`, as the user's `Panels` say.
    fn body(&self, game: &Arc<Game>, cheats: AnyElement, window: &Window, cx: &App) -> Div {
        let tk = tokens(cx);
        let body = div().flex().flex_none().gap(tk.u(5.)).px(tk.u(6.)).pt(tk.u(5.)).pb(tk.u(7.));
        // A game not installed has no session.
        let session = |strip| game.installed().then(|| self.session(game, strip, cx));
        match self.settings.read(cx).prefs().panels {
            // Without a map the session takes the row alone, as a strip.
            Panels::Top if !paneled(&self.maps, cx) => body.flex_col().children(session(true)).child(cheats),
            Panels::Top => {
                let map = self.map_panel(game, cx).flex_1().min_w_0();
                let session = session(false).map(|panel| panel.w(px(SESSION_WIDTH)).flex_none());
                body.flex_col().child(h_flex().items_stretch().gap(tk.u(4.)).child(map).children(session)).child(cheats)
            }
            Panels::Side => {
                let wide = window.viewport_size().width >= px(self.sidebar + WIDE_PANE);
                let map = self.map_panel(game, cx).w(px(SIDE_WIDTH)).flex_none();
                let session = session(false);
                if wide {
                    let side = v_flex().flex_none().gap(tk.u(4.)).child(map).children(session);
                    body.items_start().child(cheats).child(side)
                } else {
                    let session = session.map(|panel| panel.flex_1());
                    let side = h_flex().items_start().gap(tk.u(4.)).child(map).children(session);
                    body.flex_col().child(cheats).child(side)
                }
            }
        }
    }
}

impl Render for Pane {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let Some(game) = self.library.read(cx).opened().cloned() else {
            return div().size_full().p(tokens(cx).u(6.)).child(vacant(self.library.read(cx), cx)).into_any_element();
        };
        let provider = self.library.read(cx).engines(cx).choices(&game).map_or(0, |(_, current)| current);
        let cheats = div().flex_1().min_w_0().flex().child(self.cheat_list.clone());
        // Each game's own: another game is another page of all the pane.
        let cheats = pages(("mods", gpui_kit::hash(&game.id)), provider, Axis::Horizontal, cheats).into_any_element();
        // An importing engine in use names its tables under the game's name.
        let tables = game.engine.as_ref().and_then(|engine| self.library.read(cx).import_kind(engine)).is_some();
        let meta = tables.then(|| self.table_select.clone().into_any_element());
        let banner = banner(&game, self.trainers.read(cx), !self.settings.read(cx).prefs().no_banner, meta, cx);
        let body = self.body(&game, cheats, window, cx);
        let pane = v_flex().id("pane").size_full().overflow_y_scroll().track_scroll(&self.scroll).child(banner).child(body);
        let (scroll, was) = (self.scroll.clone(), alone(&self.scroll, cx));
        // The scroll is clamped in prepaint, after `was` (a grown window): a changed answer draws the pane once more.
        let recheck = canvas(
            move |_, window, cx| {
                if alone(&scroll, cx) != was {
                    window.request_animation_frame();
                }
            },
            |_, _, _, _| {},
        );
        let pane = div().relative().size_full().child(pane).child(recheck.absolute().size_0()).child(pinned(&self.hero, was, cx));
        div()
            .relative()
            .size_full()
            .child(pages("games", self.place, Axis::Vertical, pane).of(&game.id).by(px(24.)))
            .vertical_scrollbar(&self.scroll)
            .into_any_element()
    }
}
