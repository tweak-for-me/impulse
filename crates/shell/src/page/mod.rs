//! The combined page: the title bar, the installed games, the open game's pane and the status
//! bar. It makes the slices' entities and lays out their views; over a game the overlay's `Hud` takes its place.

mod artwork;
mod commands;
mod compose;
mod decor;
mod extensions;
mod header;
mod hero;
mod keys;
mod layers;
mod list;
mod notices;
mod owners;
mod pane;
mod status;
mod tables;

use std::sync::Arc;

use client::engines::Engines;
use gpui_kit::{
    App, Context, Entity, IntoElement, Render, StyleRefinement, Window,
    component::{h_flex, v_flex},
    div,
    prelude::*,
    px,
};
use model::OverlayDll;

use crate::{
    cheats::CheatList,
    drop::Drops,
    first_run::FirstRunView,
    help::Help,
    home::Home,
    library::{Sidebar, sidebar_edge},
    log_view::LogView,
    map::MapView,
    overlay::{Hud, Layer},
    remote::{RemoteView, Serve},
    run::Elevation,
    search::Search,
    settings::{PrefsFile, SettingsView},
    sync::CloudSync,
    systray::TrayIcon,
};
use header::{bare_header, pulse};
use hero::Hero;
use notices::Notices;
use owners::Owners;
use pane::Pane;

pub struct Page {
    owners: Owners,
    extensions: extensions::Extensions,
    home: Entity<Home>,
    notices: Notices,
    artwork: artwork::Backdrop,
    first_run: Entity<FirstRunView>,
    log: Entity<LogView>,
    drops: Entity<Drops>,
    hero: Entity<Hero>,
    map: Entity<MapView>,
    cheat_list: Entity<CheatList>,
    settings_view: Entity<SettingsView>,
    search: Entity<Search>,
    /// None in a build without the remote panel's server.
    remote_view: Option<Entity<RemoteView>>,
    help: Entity<Help>,
    sidebar: Entity<Sidebar>,
    pane: Entity<Pane>,
    // Drawn in place of the page while over a game.
    hud: Entity<Hud>,
    /// Impulse runs as administrator.
    elevated: bool,
    _tray: Entity<TrayIcon>,
}

/// What the app gives the window besides the registry and the plugins.
pub struct Provided {
    /// The remote panel's server, in a build with it.
    pub serve: Option<Serve>,
    pub elevation: Elevation,
    pub cloud: CloudSync,
    pub engines: Arc<Engines>,
    /// Loaded before the engines were composed.
    pub prefs: PrefsFile,
    pub overlay: Arc<dyn OverlayDll>,
}

impl Page {
    /// The map `Root` shows over the page.
    pub fn map(&self) -> &Entity<MapView> {
        &self.map
    }

    /// HELP, whose tours `Root` draws over everything.
    pub fn help(&self) -> &Entity<Help> {
        &self.help
    }

    /// What a file dragged over the window would do, which `Root` draws over the page.
    pub fn drops(&self) -> &Entity<Drops> {
        &self.drops
    }

    /// Whether the page is over a game: `Root` draws no stage then.
    pub fn layer(&self) -> &Entity<Layer> {
        &self.owners.layer
    }

    /// The open map shows over the page; over a game it is in a dock.
    pub fn map_modal(&self, cx: &App) -> bool {
        !self.owners.layer.read(cx).is_over() && self.owners.maps.read(cx).is_open(cx)
    }

    /// Whether nothing may move on the page by itself: a game or the open map needs the frames.
    pub fn stands_still(&self, cx: &App) -> bool {
        let Owners { layer, runs, maps, .. } = &self.owners;
        layer.read(cx).is_over() || runs.read(cx).live_game().is_some() || maps.read(cx).is_open(cx)
    }

    /// Fills the page anew after a source's caches were cleared. The session stays: it is not a cache, but it
    /// is asked for again.
    fn reload(&mut self, cx: &mut Context<Self>) {
        log::info!("caches cleared");
        let Owners { runs, library, account, trainers, .. } = &self.owners;
        runs.update(cx, |runs, cx| runs.stop_all(cx));
        library.update(cx, |library, cx| library.reload(cx));
        account.update(cx, |account, cx| account.reload(cx));
        trainers.update(cx, |trainers, cx| trainers.clear(cx));
        cx.notify();
    }
}

impl Render for Page {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        if self.owners.layer.read(cx).is_over() {
            return self.hud.clone().into_any_element();
        }
        // Only the window's buttons: what the rest of the page does waits for Finish.
        if self.owners.first_run.read(cx).is_up() {
            return v_flex()
                .relative()
                .size_full()
                .child(bare_header(window, cx))
                .child(div().flex_1().min_h_0().child(self.first_run.clone()))
                .child(pulse(cx))
                .into_any_element();
        }
        let covered = self.log.read(cx).is_open();
        let home = self.home.read(cx);
        let (up, far) = (home.up(cx).is_some(), home.is_far(cx));
        if far && !covered {
            return v_flex().relative().size_full().child(self.home.clone()).into_any_element();
        }
        v_flex()
            .relative()
            .size_full()
            .child(self.header(window, cx))
            .child(
                h_flex()
                    .flex_1()
                    .min_h_0()
                    .items_start()
                    .when(up, |body| body.child(self.home.clone()))
                    .when(!up, |body| {
                        body.child(
                            self.sidebar
                                .clone()
                                .cached(StyleRefinement::default().w(px(self.sidebar.read(cx).width(cx))).h_full().flex_none()),
                        )
                        .child(self.pane.clone().cached(StyleRefinement::default().flex_1().min_w_0().h_full()))
                        // After the pane, whose hitboxes would cover it.
                        .children(sidebar_edge(&self.sidebar, cx))
                    })
                    .when(covered, |body| body.child(div().occlude().absolute().top_0().left_0().size_full().child(self.log.clone()))),
            )
            .child(self.status_bar(cx))
            .children(tweak_ui::effects::foreground(px(header::HEIGHT), px(status::HEIGHT), covered, cx))
            .child(pulse(cx))
            .into_any_element()
    }
}
