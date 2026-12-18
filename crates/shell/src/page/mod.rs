//! The combined page: the title bar, the installed games, the open game's pane and the status
//! bar. It makes the slices' entities and lays out their views; over a game the overlay's `Hud` takes its place.

mod code_notice;
mod header;
mod hero;
mod hosted;
mod import_dialog;
mod keys;
mod list;
mod pane;
mod setup_notice;
mod signed_out;
mod status;
mod tables;
mod trouble_notice;
mod update_notice;

use std::{rc::Rc, sync::Arc};

use self::tables::{OpenSources, TableSelect};

use client::{Registry, library::Holds, storage::Paths};
use gpui_kit::{
    App, Context, Entity, IntoElement, Render, StyleRefinement, Window,
    component::{h_flex, v_flex},
    div,
    prelude::*,
    px,
};

use crate::{
    about::AboutView,
    account::Account,
    agreements::Agreements,
    cheats::CheatList,
    crash,
    drop::{Covered, Drops},
    engines::Engines,
    first_run::{FirstRun, FirstRunView, Parts, SignIn},
    help::{Bridge, Help},
    hotkeys::{HotkeySettings, Hotkeys},
    input::Input,
    library::{GamePicker, Games, Library, Sidebar, TablesList, sidebar_edge},
    log_view::{LogEvent, LogView},
    map::{MapEvent, MapView, Maps},
    overlay::{Entered, Hud, InGame, Layer, OverlaySettings, pin_caps},
    plugins::{Plugins, PluginsView},
    remote::{Remote, RemoteView, Serve},
    resources::{Resources, ResourcesEvent, ResourcesView},
    run::{Ask, Elevation, RunEvent, Runs},
    search::Search,
    settings::{FolderSet, Folders, Looked, PrefsFile, Settings, SettingsLink, SettingsTab, SettingsView, TabView, Tabs},
    setup::Setup,
    sounds::{Cues, SoundsView},
    sources::Sources,
    sync::{CloudSync, FilesCame, OpenSync, SyncChip, SyncView, Syncer},
    systray::TrayIcon,
    trainer::{GameMarksChanged, Trainers},
    update::{UpdatePanel, Updates},
};
use code_notice::CodeNotice;
use header::{bare_header, header, pulse, search_box};
use hero::Hero;
use hosted::HostedGame;
use import_dialog::ImportDialog;
use pane::Pane;
use setup_notice::SetupNotice;
use signed_out::SignedOut;
use status::status_bar;
use update_notice::{Opened, Settled, UpdateNotice};

pub struct Page {
    account: Entity<Account>,
    library: Entity<Library>,
    trainers: Entity<Trainers>,
    runs: Entity<Runs>,
    hotkeys: Entity<Hotkeys>,
    sidebar: Entity<Sidebar>,
    picker: Entity<GamePicker>,
    search: Entity<Search>,
    settings_view: Entity<SettingsView>,
    pane: Entity<Pane>,
    /// None in a build without the remote panel's server.
    remote_view: Option<Entity<RemoteView>>,
    help: Entity<Help>,
    drops: Entity<Drops>,
    /// Impulse runs as administrator.
    elevated: bool,
    _tray: Entity<TrayIcon>,
    layer: Entity<Layer>,
    // Drawn in place of the page while over a game.
    hud: Entity<Hud>,
    log: Entity<LogView>,
    maps: Entity<Maps>,
    map: Entity<MapView>,
    resources: Entity<Resources>,
    cheat_list: Entity<CheatList>,
    hero: Entity<Hero>,
    updates: Entity<Updates>,
    // The notices open their own dialogs; the page keeps the last of the chain, which holds those before it. The
    // header opens the sign-in again.
    signed_out: Entity<SignedOut>,
    /// Up on a first start, over the whole window until Finish.
    first_run: Entity<FirstRun>,
    first_run_view: Entity<FirstRunView>,
    _update_notice: Entity<UpdateNotice>,
    _hosted: Option<Entity<HostedGame>>,
    _cues: Entity<Cues>,
    _sources: Entity<Sources>,
    _import_dialog: Entity<ImportDialog>,
}

/// What the app gives the window besides the registry and the plugins.
pub struct Provided {
    /// The remote panel's server, in a build with it.
    pub serve: Option<Serve>,
    pub elevation: Elevation,
    pub cloud: CloudSync,
    pub engines: Arc<client::engines::Engines>,
    /// Loaded before the engines were composed.
    pub prefs: PrefsFile,
}

impl Page {
    pub fn new(
        registry: Arc<Registry>,
        plugins: Arc<client::plugins::Plugins>,
        paths: Paths,
        provided: Provided,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let Provided { serve, elevation, cloud, engines, prefs } = provided;
        let sources = cx.new(|cx| Sources::new(&registry, cx));
        let settings = cx.new(|cx| Settings::new(prefs, &paths, registry.clone(), &sources, cx));
        cx.observe(&settings, |_, _, cx| cx.notify()).detach();
        let switches = cx.new(|_| Engines::new(engines.clone()));
        let first_start = settings.read(cx).first_start();
        let first_run = cx.new(|cx| FirstRun::new(first_start, switches.clone(), cx));
        cx.observe(&first_run, |_, _, cx| cx.notify()).detach();
        let agreements =
            cx.new(|cx| Agreements::new(settings.clone(), registry.clone(), &sources, switches.clone(), first_run.clone(), window, cx));
        let setup = cx.new(|cx| Setup::new(registry.clone(), &sources, cx));
        let folders = cx.new(|cx| Folders::new(registry.clone(), &setup, &sources, cx));
        let read = setup.downgrade();
        cx.subscribe(&folders, move |_, _, _: &FolderSet, cx| _ = read.update(cx, |setup, cx| setup.read(cx))).detach();
        let holds = Holds::default();
        let library =
            cx.new(|cx| Library::new(registry.clone(), &paths, settings.clone(), &sources, switches.clone(), holds.clone(), window, cx));
        cx.observe(&library, |_, _, cx| cx.notify()).detach();
        let account = cx.new(|cx| Account::new(registry.clone(), &library, &setup, &sources, cx));
        cx.observe(&account, |_, _, cx| cx.notify()).detach();
        let setup_notice = cx.new(|cx| SetupNotice::new(setup.clone(), agreements, first_start, window, cx));
        let signed_out = cx.new(|cx| SignedOut::new(account.clone(), setup_notice.clone(), registry.clone(), first_start, window, cx));
        let first_run_view = {
            let signed_out = signed_out.clone();
            let sign_in: SignIn = Rc::new(move |window, cx| signed_out.update(cx, |notice, cx| notice.open(window, cx)));
            let (settings, registry, engines) = (settings.clone(), registry.clone(), switches.clone());
            let parts =
                Parts { settings, registry, engines, setup: setup.clone(), folders: folders.clone(), account: account.clone(), sign_in };
            cx.new(|cx| FirstRunView::new(first_run.clone(), parts, window, cx))
        };
        let trainers = cx.new(|cx| Trainers::new(registry.clone(), &paths, library.clone(), &account, &sources, cx));
        cx.observe(&trainers, |_, _, cx| cx.notify()).detach();
        let import_dialog = cx.new(|cx| ImportDialog::new(library.clone(), trainers.clone(), setup_notice.clone(), window, cx));
        let runs = cx.new(|cx| Runs::new(library.clone(), trainers.clone(), engines, holds, elevation.resume, elevation.restart, cx));
        cx.observe(&runs, |_, _, cx| cx.notify()).detach();
        let hosted = elevation.hosted.map(|game| cx.new(|cx| HostedGame::new(game, signed_out.clone(), account.clone(), runs.clone(), cx)));
        crash::watch(&runs, cx);
        let log = cx.new(|cx| LogView::new(window, cx));
        cx.subscribe(&log, |_, _, _: &LogEvent, cx| cx.notify()).detach();
        let maps = cx.new(|cx| Maps::new(registry.clone(), &paths, library.clone(), runs.clone(), trainers.clone(), &sources, cx));
        // The map panel reads the open game's offers and the titles to link.
        cx.observe(&maps, |_, _, cx| cx.notify()).detach();
        let resources = cx.new(|cx| Resources::new(registry.clone(), &paths, &sources, maps.clone(), cx));
        let plugins = cx.new(|cx| Plugins::new(plugins, cx));
        let input = cx.new(|cx| Input::new(&runs, cx));
        let hotkeys = cx.new(|cx| Hotkeys::new(&paths, &library, trainers.clone(), runs.clone(), input.clone(), window, cx));
        let sync = cx.new(|cx| Syncer::new(cloud.store, cloud.account, maps.clone(), hotkeys.clone(), settings.clone(), &paths, cx));
        cx.subscribe(&sync, |page, _, _: &FilesCame, cx| page.maps.update(cx, |maps, cx| maps.files_came(cx))).detach();
        // Only a source the page reads from reloads it: a plugin's answer cache must not stop a live trainer.
        let plays = registry.clone();
        cx.subscribe(&resources, move |page, _, event: &ResourcesEvent, cx| match event {
            ResourcesEvent::Cleared(sources) if sources.iter().any(|source| plays.plays(source)) => page.reload(cx),
            ResourcesEvent::Cleared(_) => {}
        })
        .detach();
        let ask = cx.new(|cx| Ask::new(runs.clone(), settings.clone(), window, cx));
        let (actions, game) = list::actions(library.clone(), trainers.clone(), runs.clone(), ask.clone());
        let picker = cx.new(|_| GamePicker::new(library.clone()));
        let drops = {
            let page = cx.weak_entity();
            let covered: Covered = Box::new(move |window, cx| page.upgrade().is_none_or(|page| page.read(cx).covered(window, cx)));
            cx.new(|cx| Drops::new(library.clone(), runs.clone(), picker.clone(), covered, cx))
        };
        let in_game = cx.new(|cx| InGame::new(registry.clone(), &runs, &settings, &trainers, cx));
        let layer = cx.new(|cx| Layer::new(&hotkeys, &runs, &settings, input, in_game.clone(), window, cx));
        cx.observe(&hotkeys, |_, _, cx| cx.notify()).detach();
        let hero = cx.new(|cx| {
            let (ask, layer, picker, settings, engines) = (ask.clone(), layer.clone(), picker.clone(), settings.clone(), switches.clone());
            Hero::new(library.clone(), trainers.clone(), runs.clone(), ask, layer, picker, settings, engines, hotkeys.clone(), cx)
        });
        let pin_caps = pin_caps(&hotkeys, cx);
        let chip = cx.new(|cx| SyncChip::new(sync.clone(), cx));
        let map = cx.new(|cx| MapView::new(maps.clone(), &library, &paths, pin_caps, chip.clone().into(), window, cx));
        cx.subscribe_in(&map, window, |page, map, event: &MapEvent, window, cx| match event {
            MapEvent::Up => page.help.update(cx, |help, cx| help.map_tour(false, window, cx)),
            MapEvent::Tour => page.help.update(cx, |help, cx| help.map_tour(true, window, cx)),
            // Over a game the map is a dock, and Escape's last step leaves the overlay.
            MapEvent::Close if page.layer.read(cx).is_over() => page.layer.read(cx).leave(),
            MapEvent::Close => map.update(cx, |map, cx| map.hide(window, cx)),
        })
        .detach();
        let cheat_list =
            cx.new(|cx| CheatList::new(library.clone(), trainers.clone(), runs.clone(), hotkeys.clone(), picker.clone(), window, cx));
        let cues = cx.new(|cx| Cues::new(&runs, &trainers, &settings, cx));
        let updates = cx.new(|cx| Updates::new(settings.clone(), runs.clone(), &paths, cx));
        cx.observe(&updates, |_, _, cx| cx.notify()).detach();
        let update_notice = cx.new(|cx| UpdateNotice::new(updates.clone(), signed_out.clone(), window, cx));
        trouble_notice::listen(window, cx);
        let update_panel = cx.new(|cx| UpdatePanel::new(updates.clone(), settings.clone(), cx));
        let scroll = gpui_kit::ScrollHandle::new();
        let resources_view = cx.new(|cx| ResourcesView::new(resources.clone(), hotkeys.clone(), sync.clone(), scroll.clone(), cx));
        let tabs = Tabs {
            scroll: scroll.clone(),
            overlay: TabView::new(cx.new(|cx| OverlaySettings::new(hotkeys.clone(), settings.clone(), cx)), OverlaySettings::listed),
            hotkeys: TabView::new(cx.new(|cx| HotkeySettings::new(hotkeys.clone(), cx)), HotkeySettings::listed),
            sounds: TabView::new(cx.new(|cx| SoundsView::new(settings.clone(), cues.clone(), cx)), SoundsView::listed),
            resources: TabView::new(resources_view.clone(), ResourcesView::listed),
            sync: TabView::new(cx.new(|cx| SyncView::new(sync, cx)), SyncView::listed),
            plugins: TabView::new(cx.new(|cx| PluginsView::new(plugins.clone(), scroll, cx)), PluginsView::listed),
            about: TabView::new(cx.new(|_| AboutView::new(update_panel.into())), || [UpdatePanel::listed(), AboutView::listed()].concat()),
            tables: cx.new(|cx| TablesList::new(library.clone(), cx)).into(),
        };
        let settings_view = cx.new(|cx| SettingsView::new(settings.clone(), folders, switches, tabs, setup, window, cx));
        let games = Games::new(library.clone(), game, Box::new(list::history(trainers.clone())));
        let search = cx.new(|_| Search::new(vec![Box::new(games), SettingsView::finds(settings_view.downgrade())]));
        // The sync's chip beside the map, and the Resources row that names it, lead to its tab.
        cx.subscribe_in(&chip, window, |page, _, _: &OpenSync, window, cx| page.open_at(SettingsLink::SYNC, window, cx)).detach();
        cx.subscribe_in(&resources_view, window, |page, _, _: &OpenSync, window, cx| page.open_at(SettingsLink::SYNC, window, cx)).detach();
        let table_select = {
            let page = cx.weak_entity();
            let open_sources: OpenSources = Rc::new(move |window, cx| {
                page.update(cx, |page, cx| page.open_at(SettingsLink::Tables, window, cx)).ok();
            });
            cx.new(|cx| TableSelect::new(library.clone(), trainers.clone(), runs.clone(), open_sources, cx))
        };
        let remote_view = serve.map(|serve| {
            let owners = (library.clone(), trainers.clone(), runs.clone());
            let remote = cx.new(|cx| Remote::new(serve, settings.clone(), owners, maps.clone(), &paths, cx));
            cx.new(|cx| RemoteView::new(remote, settings.clone(), window, cx))
        });
        // A dialog over Settings would leave it mounted beneath.
        cx.subscribe_in(&update_notice, window, |page, _, _: &Opened, window, cx| {
            page.settings_view.update(cx, |view, cx| view.close(window, cx));
        })
        .detach();
        let bridge = Bridge {
            library: library.clone(),
            trainers: trainers.clone(),
            map: map.clone(),
            remote: remote_view.is_some(),
            clear: Box::new({
                let page = cx.weak_entity();
                move |window: &mut Window, cx: &mut App| _ = page.update(cx, |page, cx| page.clear(window, cx))
            }),
        };
        let help = cx.new(|cx| Help::new(bridge, settings.clone(), window, cx));
        let marks = list::marks(trainers.clone(), runs.clone());
        let touring = {
            let help = help.clone();
            move |cx: &App| help.read(cx).touring(cx)
        };
        let sidebar = cx.new(|cx| {
            // What `marks` and `touring` read: a cheat's value or key leaves the list alone.
            cx.subscribe(&trainers, |sidebar: &mut Sidebar, _, _: &GameMarksChanged, cx| sidebar.remark(cx)).detach();
            cx.subscribe(&runs, |sidebar: &mut Sidebar, _, event: &RunEvent, cx| {
                if event.changes_state() {
                    sidebar.remark(cx);
                }
            })
            .detach();
            cx.observe(&help, |sidebar: &mut Sidebar, _, cx| sidebar.reshape(cx)).detach();
            Sidebar::new(library.clone(), settings.clone(), picker.clone(), marks, touring, actions, window, cx)
        });
        let pane = cx.new(|cx| {
            let (library, trainers, runs, hotkeys, settings) =
                (library.clone(), trainers.clone(), runs.clone(), hotkeys.clone(), settings.clone());
            Pane::new(
                library,
                trainers,
                runs,
                hotkeys,
                settings,
                &maps,
                map.clone(),
                cheat_list.clone(),
                hero.clone(),
                table_select,
                &sidebar,
                cx,
            )
        });
        // Held by the subscription: nothing else calls it.
        let code_notice = cx.new(|cx| CodeNotice::new(library.clone(), runs.clone(), window, cx));
        cx.subscribe_in(&update_notice, window, move |page, _, _: &Settled, window, cx| {
            page.help.update(cx, |help, cx| help.onboard(window, cx));
            code_notice.update(cx, |notice, cx| notice.settle(window, cx));
        })
        .detach();
        cx.subscribe(&settings_view, move |page, _, &Looked(tab), cx| {
            setup_notice.update(cx, |notice, _| notice.inline(tab == Some(SettingsTab::Sources)));
            match tab {
                Some(SettingsTab::Resources) => page.resources.update(cx, |resources, cx| resources.measure(cx)),
                Some(SettingsTab::Plugins) => plugins.update(cx, |plugins, cx| plugins.refresh(cx)),
                _ => {}
            }
        })
        .detach();
        let hud = cx.new(|cx| {
            let (library, trainers, runs, hotkeys) = (library.clone(), trainers.clone(), runs.clone(), hotkeys.clone());
            Hud::new(
                layer.clone(),
                library,
                trainers,
                runs,
                ask.clone(),
                hotkeys,
                maps.clone(),
                map.clone(),
                cheat_list.clone(),
                picker.clone(),
                in_game,
                &settings,
                &paths,
                window,
                cx,
            )
        });
        cx.observe(&layer, |_, _, cx| cx.notify()).detach();
        cx.subscribe_in(&hud, window, |page, _, _: &Entered, window, cx| {
            page.help.update(cx, |help, cx| help.exit(cx));
            page.clear(window, cx);
        })
        .detach();
        cx.observe_keystrokes(Self::keys).detach();
        let tray = cx.new(|cx| TrayIcon::new(library.clone(), runs.clone(), layer.clone(), settings.clone(), window, cx));
        Self {
            hotkeys,
            sidebar,
            picker,
            search,
            account,
            library,
            trainers,
            runs,
            settings_view,
            remote_view,
            help,
            drops,
            elevated: elevation.elevated,
            _tray: tray,
            layer,
            hud,
            log,
            maps,
            map,
            resources,
            cheat_list,
            hero,
            pane,
            updates,
            signed_out,
            first_run,
            first_run_view,
            _update_notice: update_notice,
            _hosted: hosted,
            _cues: cues,
            _sources: sources,
            _import_dialog: import_dialog,
        }
    }

    /// Over a game a dialog of the window would hide behind it.
    fn open_at(&mut self, link: SettingsLink, window: &mut Window, cx: &mut Context<Self>) {
        if !self.layer.read(cx).is_over() {
            self.settings_view.update(cx, |view, cx| view.open_at(link, window, cx));
        }
    }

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
        &self.layer
    }

    /// The open map shows over the page; over a game it is in a dock.
    pub fn map_modal(&self, cx: &App) -> bool {
        !self.layer.read(cx).is_over() && self.maps.read(cx).is_open(cx)
    }

    /// Fills the page anew after a source's caches were cleared. The session stays: it is not a cache, but it
    /// is asked for again.
    fn reload(&mut self, cx: &mut Context<Self>) {
        log::info!("caches cleared");
        self.library.update(cx, |library, cx| library.reload(cx));
        self.account.update(cx, |account, cx| account.reload(cx));
        // The run keeps what it leaves on first, from the trainers about to go.
        self.runs.update(cx, |runs, cx| runs.stop(cx));
        self.trainers.update(cx, |trainers, cx| trainers.clear(cx));
        cx.notify();
    }
}

impl Render for Page {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        if self.layer.read(cx).is_over() {
            return self.hud.clone().into_any_element();
        }
        // Only the window's buttons: what the rest of the page does waits for Finish.
        if self.first_run.read(cx).is_up() {
            return v_flex()
                .relative()
                .size_full()
                .child(bare_header(window, cx))
                .child(div().flex_1().min_h_0().child(self.first_run_view.clone()))
                .child(pulse(cx))
                .into_any_element();
        }
        v_flex()
            .relative()
            .size_full()
            .child(header(
                search_box(&self.search, cx),
                self.account.read(cx),
                &self.signed_out,
                &self.settings_view,
                self.remote_view.as_ref(),
                &self.help,
                self.elevated,
                window,
                cx,
            ))
            .child(
                h_flex()
                    .flex_1()
                    .min_h_0()
                    .items_start()
                    .child(
                        self.sidebar.clone().cached(StyleRefinement::default().w(px(self.sidebar.read(cx).width(cx))).h_full().flex_none()),
                    )
                    .child(self.pane.clone().cached(StyleRefinement::default().flex_1().min_w_0().h_full()))
                    // After the pane, whose hitboxes would cover it.
                    .children(sidebar_edge(&self.sidebar, cx))
                    .when(self.log.read(cx).is_open(), |body| {
                        body.child(div().occlude().absolute().top_0().left_0().size_full().child(self.log.clone()))
                    }),
            )
            .child(status_bar(
                &self.log,
                &self.updates,
                self.runs.read(cx),
                self.library.read(cx),
                self.trainers.read(cx),
                self.hotkeys.read(cx),
                cx,
            ))
            .child(pulse(cx))
            .into_any_element()
    }
}
