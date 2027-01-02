//! How the page is made: the slices' owners, the startup notices, the views over them, then what an event of one asks
//! of another.

use std::{rc::Rc, sync::Arc};

use client::{Registry, storage::Paths};
use gpui_kit::{App, Context, Entity, ScrollHandle, Window, prelude::*};
use model::{SourceId, market::Kind};
use tweak_ui::{Role, widgets::toast};

use super::{
    Page, Provided, artwork, commands,
    hero::Hero,
    list,
    notices::{Notices, Opened, Settled, SignedOut, ToSource},
    owners::Owners,
    pane::Pane,
    tables::{OpenSources, TableSelect},
};
use crate::{
    about::AboutView,
    cheats::{self, CheatList},
    drop::{Covered, Drops},
    first_run::{FirstRunView, Parts},
    help::{Bridge, Help, OpenSettings},
    home::Home,
    hotkeys::HotkeySettings,
    library::{Games, TablesList},
    log_view::{LogEvent, LogView},
    map::{MapEvent, MapView, PinControls},
    overlay::{Entered, Hud, OverlaySettings, Slices, pin_caps},
    plugins::PluginsView,
    remote::RemoteView,
    resources::{ResourcesEvent, ResourcesView},
    search::Search,
    settings::{FolderSet, Looked, SettingsLink, SettingsTab, SettingsView, SourcesOwned, SourcesView, Tabs},
    sounds::SoundsView,
    sync::{FilesCame, OpenSync, SyncChip, SyncView},
    systray::TrayIcon,
    trainer::{ReleaseReset, SessionLost},
    ui::{Run, key, redraw_on, say, text::t},
    uninstall::{self, AskUninstall},
    update::UpdatePanel,
};

impl Page {
    pub fn new(
        registry: Arc<Registry>,
        plugins: Arc<client::plugins::Plugins>,
        paths: Paths,
        mut provided: Provided,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let (elevated, hosted) = (provided.elevation.elevated, provided.elevation.hosted.take());
        let owners = Owners::new(registry, plugins, paths, provided, window, cx);
        let notices = Notices::new(&owners, hosted, window, cx);
        let Owners { settings, library, trainers, runs, hotkeys, ask, picker, layer, .. } = &owners;

        library.update(cx, |library, cx| library.bind_tables(runs, window, cx));
        cx.subscribe(library, |page, _, _: &crate::library::BrowseFinders, cx| {
            page.owners.plugins.update(cx, |plugins, cx| plugins.browse(Kind::Tables, cx));
        })
        .detach();
        let artwork = artwork::Backdrop::new(&owners.paths, library, window, cx);
        let first_run = first_run(&owners, sign_in(notices.signed_out.clone()), window, cx);
        let log = cx.new(|cx| LogView::new(window, cx));
        let drops = {
            let page = cx.weak_entity();
            let covered: Covered = Box::new(move |window, cx| page.upgrade().is_none_or(|page| page.read(cx).covered(window, cx)));
            cx.new(|cx| Drops::new(library.clone(), runs.clone(), picker.clone(), owners.plugins.clone(), covered, cx))
        };
        let (mut actions, searched) = commands::actions(library.clone(), trainers.clone(), runs.clone(), ask.clone());
        let extra = super::extensions::menu(&mut actions, cx.weak_entity());
        let hero = cx.new(|cx| Hero::new(&owners, extra, cx));
        let map = map(&owners, window, cx);
        let listed = cheats::Owners {
            library: library.clone(),
            trainers: trainers.clone(),
            runs: runs.clone(),
            hotkeys: hotkeys.clone(),
            picker: picker.clone(),
            settings: settings.clone(),
        };
        let cheat_list = cx.new(|cx| CheatList::new(listed, window, cx));
        let settings_view = settings_view(&owners, sign_in(notices.signed_out.clone()), window, cx);
        let games = Games::new(library.clone(), searched, Box::new(list::history(trainers.clone())));
        let help = help(&owners, map.clone(), window, cx);
        let finds: Vec<Box<dyn crate::search::Provider>> = vec![
            Box::new(games),
            SettingsView::finds(settings_view.downgrade()),
            Help::finds(help.downgrade()),
            Box::new(super::extensions::Commands(cx.weak_entity())),
        ];
        let search = cx.new(|_| Search::new(finds));
        let table_select = {
            let page = cx.weak_entity();
            let open_sources: OpenSources = Rc::new(move |source, window, cx| {
                _ = page.update(cx, |page, cx| {
                    page.open_source(source, window, cx);
                    page.open_at(SettingsLink::Row(SettingsTab::Sources, TablesList::ANCHOR, None), window, cx);
                });
            });
            cx.new(|cx| TableSelect::new(library.clone(), trainers.clone(), runs.clone(), open_sources, cx))
        };
        let home = {
            let (page, settings) = (cx.weak_entity(), settings_view.clone());
            let covered: Covered = Box::new(move |window, cx| page.upgrade().is_none_or(|page| page.read(cx).covered(window, cx)));
            let settings: Run = Rc::new(move |window, cx| settings.update(cx, |view, cx| view.open(window, cx)));
            cx.new(|cx| Home::new(library.clone(), runs.clone(), layer.clone(), settings, covered, window, cx))
        };
        let remote_view = owners.remote.clone().map(|remote| cx.new(|cx| RemoteView::new(remote, settings.clone(), window, cx)));
        let sidebar = list::sidebar(&owners, &help, actions, window, cx);
        let pane = cx.new(|cx| Pane::new(&owners, map.clone(), cheat_list.clone(), hero.clone(), table_select, &sidebar, cx));
        let hud = hud(&owners, map.clone(), cheat_list.clone(), window, cx);
        let tray = cx.new(|cx| TrayIcon::new(library.clone(), runs.clone(), layer.clone(), settings.clone(), window, cx));
        let mut page = Self {
            extensions: Default::default(),
            home,
            owners,
            notices,
            artwork,
            first_run,
            log,
            drops,
            hero,
            map,
            cheat_list,
            settings_view,
            search,
            remote_view,
            help,
            sidebar,
            pane,
            hud,
            elevated,
            _tray: tray,
        };
        page.watch(window, cx);
        page.bind_extensions(window, cx);
        page
    }

    fn watch(&self, window: &mut Window, cx: &mut Context<Self>) {
        let Owners { settings, first_run, folders, trainers, runs, maps, resources, hotkeys, sync, layer, updates, .. } = &self.owners;
        redraw_on(&[settings, trainers, runs, maps, hotkeys, updates, layer, &self.home], cx);
        cx.observe_in(first_run, window, |page, _, window, cx| page.refresh_artwork(window, cx)).detach();
        cx.subscribe(folders, |page, _, _: &FolderSet, cx| page.owners.setup.update(cx, |setup, cx| setup.read(cx))).detach();
        cx.subscribe_in(trainers, window, |_, _, _: &ReleaseReset, window, cx| {
            say(toast(t(cx, key::LIBRARY_VERSION_RESET)).role(Role::Info), window, cx);
        })
        .detach();
        cx.subscribe(trainers, |page, _, _: &SessionLost, cx| page.owners.account.update(cx, |account, cx| account.recheck(cx))).detach();
        cx.subscribe(sync, |page, _, _: &FilesCame, cx| page.owners.maps.update(cx, |maps, cx| maps.files_came(cx))).detach();
        cx.subscribe(resources, |page, _, event: &ResourcesEvent, cx| match event {
            // Only a source the page reads from reloads it: a plugin's answer cache must not stop a live trainer.
            ResourcesEvent::Cleared(sources) if sources.iter().any(|source| page.owners.registry.plays(source)) => page.reload(cx),
            ResourcesEvent::Cleared(_) => {}
            ResourcesEvent::MediaEvicted => page.map.update(cx, |map, cx| map.media_evicted(cx)),
        })
        .detach();
        cx.subscribe(&self.log, |_, _, _: &LogEvent, cx| cx.notify()).detach();
        cx.subscribe_in(&self.map, window, |page, map, event: &MapEvent, window, cx| match event {
            MapEvent::Up => page.help.update(cx, |help, cx| help.map_tour(false, window, cx)),
            MapEvent::Tour => page.help.update(cx, |help, cx| help.map_tour(true, window, cx)),
            MapEvent::Download(region) => {
                let limit = page.owners.resources.read(cx).limit();
                map.update(cx, |map, cx| map.pin_media(region.as_deref(), limit, cx))
            }
            // Over a game the map is a dock, and Escape's last step leaves the overlay.
            MapEvent::Close if page.owners.layer.read(cx).is_over() => page.owners.layer.read(cx).leave(),
            MapEvent::Close => map.update(cx, |map, cx| map.hide(window, cx)),
        })
        .detach();
        // A dialog over Settings would leave it mounted beneath.
        cx.subscribe_in(&self.notices.update, window, |page, _, _: &Opened, window, cx| {
            page.settings_view.update(cx, |view, cx| view.close(window, cx));
        })
        .detach();
        cx.subscribe_in(&self.notices.update, window, |page, _, _: &Settled, window, cx| {
            page.help.update(cx, |help, cx| help.onboard(window, cx));
            page.notices.code.update(cx, |notice, cx| notice.settle(window, cx));
        })
        .detach();
        cx.subscribe_in(&self.notices.sign_in, window, |page, _, ToSource(source), window, cx| page.open_source(source, window, cx))
            .detach();
        cx.subscribe(&self.settings_view, |page, _, &Looked(tab), cx| {
            page.leave_finders(cx);
            page.notices.setup.update(cx, |notice, _| notice.inline(tab == Some(SettingsTab::Sources)));
            match tab {
                Some(SettingsTab::Resources) => page.owners.resources.update(cx, |resources, cx| resources.measure(cx)),
                Some(SettingsTab::Plugins) => page.owners.plugins.update(cx, |plugins, cx| plugins.refresh(cx)),
                _ => {}
            }
        })
        .detach();
        cx.subscribe_in(&self.hud, window, |page, _, _: &Entered, window, cx| {
            page.help.update(cx, |help, cx| help.exit(cx));
            page.clear(window, cx);
        })
        .detach();
        cx.observe_keystrokes(Self::keys).detach();
    }

    /// Over a game a dialog of the window would hide behind it.
    pub(super) fn open_at(&mut self, link: SettingsLink, window: &mut Window, cx: &mut Context<Self>) {
        if !self.owners.layer.read(cx).is_over() {
            self.settings_view.update(cx, |view, cx| view.open_at(link, window, cx));
        }
    }

    fn open_source(&mut self, source: &SourceId, window: &mut Window, cx: &mut Context<Self>) {
        if !self.owners.layer.read(cx).is_over() {
            self.settings_view.update(cx, |view, cx| view.open_source(source, window, cx));
        }
    }
}

/// Opens the sign-in.
fn sign_in(signed_out: Entity<SignedOut>) -> Run {
    Rc::new(move |window, cx| signed_out.update(cx, |notice, cx| notice.open(window, cx)))
}

fn first_run(owners: &Owners, sign_in: Run, window: &mut Window, cx: &mut App) -> Entity<FirstRunView> {
    let parts = Parts {
        settings: owners.settings.clone(),
        registry: owners.registry.clone(),
        engines: owners.engines.clone(),
        setup: owners.setup.clone(),
        folders: owners.folders.clone(),
        account: owners.account.clone(),
        sign_in,
    };
    cx.new(|cx| FirstRunView::new(owners.first_run.clone(), parts, window, cx))
}

/// The map with the sync's chip beside it, which leads to the sync's tab.
fn map(owners: &Owners, window: &mut Window, cx: &mut Context<Page>) -> Entity<MapView> {
    let Owners { paths, library, maps, hotkeys, sync, .. } = owners;
    let chip = cx.new(|cx| SyncChip::new(sync.clone(), cx));
    cx.subscribe_in(&chip, window, |page, _, _: &OpenSync, window, cx| page.open_at(SettingsLink::SYNC, window, cx)).detach();
    let pins = PinControls { caps: pin_caps(hotkeys, cx), settings: &owners.settings, trainers: &owners.trainers, hotkeys };
    cx.new(|cx| MapView::new(maps.clone(), library, paths, pins, chip.into(), window, cx))
}

/// Settings with the tabs the other slices draw.
fn settings_view(owners: &Owners, sign_in: Run, window: &mut Window, cx: &mut Context<Page>) -> Entity<SettingsView> {
    let Owners { settings, library, resources, plugins, hotkeys, sync, cues, updates, overlay_dll, .. } = owners;
    let scroll = ScrollHandle::new();
    let updates = cx.new(|cx| UpdatePanel::new(updates.clone(), settings.clone(), cx));
    let resources = cx.new(|cx| ResourcesView::new(resources.clone(), hotkeys.clone(), sync.clone(), scroll.clone(), cx));
    // Its row that names the sync leads to the sync's tab.
    cx.subscribe_in(&resources, window, |page, _, _: &OpenSync, window, cx| page.open_at(SettingsLink::SYNC, window, cx)).detach();
    cx.subscribe_in(&resources, window, |page, _, _: &AskUninstall, window, cx| {
        let Owners { runs, sync, updates, paths, .. } = &page.owners;
        uninstall::open(runs.clone(), sync.clone(), updates.clone(), paths.root().to_owned(), window, cx);
    })
    .detach();
    let extensions = cx.new(|cx| PluginsView::new(plugins.clone(), scroll.clone(), window, cx));
    let tabs = Tabs::new(
        scroll.clone(),
        [
            SettingsTab::Overlay.page(
                cx.new(|cx| OverlaySettings::new(hotkeys.clone(), settings.clone(), overlay_dll.clone(), cx)),
                OverlaySettings::listed,
            ),
            SettingsTab::Hotkeys.page(cx.new(|cx| HotkeySettings::new(hotkeys.clone(), cx)), HotkeySettings::listed),
            SettingsTab::Sounds.page(cx.new(|cx| SoundsView::new(settings.clone(), cues.clone(), cx)), SoundsView::listed),
            SettingsTab::Resources.page(resources, ResourcesView::listed),
            SettingsTab::Sync.page(cx.new(|cx| SyncView::new(sync.clone(), cx)), SyncView::listed),
            SettingsTab::Plugins
                .page(extensions.clone(), PluginsView::listed)
                .strip(move |cx| PluginsView::strip(&extensions, cx).into_any_element()),
            SettingsTab::About.page(cx.new(|_| AboutView::new(updates.into())), || [UpdatePanel::listed(), AboutView::listed()].concat()),
        ],
    );
    let sources = SourcesOwned {
        registry: owners.registry.clone(),
        engines: owners.engines.clone(),
        setup: owners.setup.clone(),
        folders: owners.folders.clone(),
        account: owners.account.clone(),
        sign_in,
        tables: cx.new(|cx| TablesList::new(library.clone(), &scroll, cx)).into(),
    };
    let sources = cx.new(|cx| SourcesView::new(sources, window, cx));
    cx.new(|cx| SettingsView::new(settings.clone(), plugins.clone(), sources, tabs, window, cx))
}

fn hud(owners: &Owners, map: Entity<MapView>, cheat_list: Entity<CheatList>, window: &mut Window, cx: &mut App) -> Entity<Hud> {
    let slices = Slices {
        layer: owners.layer.clone(),
        library: owners.library.clone(),
        trainers: owners.trainers.clone(),
        runs: owners.runs.clone(),
        ask: owners.ask.clone(),
        hotkeys: owners.hotkeys.clone(),
        maps: owners.maps.clone(),
        map,
        cheat_list,
        in_game: owners.in_game.clone(),
        settings: owners.settings.clone(),
    };
    cx.new(|cx| Hud::new(slices, &owners.picker, &owners.paths, window, cx))
}

fn help(owners: &Owners, map: Entity<MapView>, window: &mut Window, cx: &mut Context<Page>) -> Entity<Help> {
    let page = cx.weak_entity();
    let open: OpenSettings = {
        let page = page.clone();
        Box::new(move |tab, window, cx| _ = page.update(cx, |page, cx| page.open_at(SettingsLink::Tab(tab), window, cx)))
    };
    let bridge = Bridge {
        library: owners.library.clone(),
        trainers: owners.trainers.clone(),
        map,
        remote: owners.remote.is_some(),
        clear: Box::new(move |window: &mut Window, cx: &mut App| _ = page.update(cx, |page, cx| page.clear(window, cx))),
    };
    cx.new(|cx| Help::new(bridge, open, owners.settings.clone(), window, cx))
}
