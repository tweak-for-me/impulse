#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod host;
mod plugins;

use std::{
    env,
    ffi::OsString,
    path::{Path, PathBuf},
    sync::{Arc, OnceLock},
};

use client::{
    Capabilities, Registry,
    engines::{Built, Engines, Slot},
    library::GameId,
    storage::{self, Paths},
};
use gpui_kit::{App, AppContext as _, TitlebarOptions, WindowOptions, px, size};
use model::SourceId;
use shell::{CloudSync, Elevation, Pending, Provided, Root};
use tables::Tables;
use wand::Wand;

use self::{host::Hosted, plugins::Host};

/// A restart as administrator names the game to launch: `--launch <game id>`.
const LAUNCH: &str = "--launch";

/// Without the hosted game's own, which may hold any flag.
fn own_args() -> impl Iterator<Item = OsString> {
    env::args_os().skip(1).take_while(|arg| arg != host::GAME)
}

/// The game a start continues, by the flag that names it.
fn launched() -> Option<Pending> {
    let game = |flag| {
        let mut args = own_args();
        args.find(|arg| arg == flag)?;
        GameId::parse(args.next()?.to_str()?)
    };
    game(LAUNCH).map(Pending::Game).or_else(|| game(host::BESIDE).map(Pending::UnderWay))
}

fn main() {
    if own_args().any(|arg| arg == host::QUIT) {
        return tray::quit();
    }
    let hosted = Hosted::parse();
    // One Impulse at a time: a second start shows the first, which may sit in the tray. An update's restart
    // waits for the one it replaces instead. A debug build claims nothing, so it runs beside an installed one.
    if !cfg!(debug_assertions) && !tray::claim(updater::restarted(own_args())) {
        // The first Impulse is up: the game must not be lost with this one.
        if let Some(hosted) = hosted {
            hosted.hand_over();
        }
        return;
    }
    let data_dir = PathBuf::from(env::var_os("LOCALAPPDATA").expect("LOCALAPPDATA is set on Windows")).join("Impulse");
    journal::init(&data_dir);
    if let Ok(exe) = env::current_exe() {
        updater::cleanup(&exe);
    }
    let paths = Paths::new(data_dir.clone());
    // The v1 files have unqualified ids from the original single source.
    storage::migrate(&paths, &SourceId::new(Wand::SOURCE).expect("a valid source id"));
    let registry = Arc::new(Registry::default());
    let elevation = elevation(hosted, &paths);
    let prefs = shell::PrefsFile::open(&paths);
    // Built here, before the window, when on (a first start: after the user's choice): Wand's browser bridge takes a
    // moment to come up.
    // Wand's trainer and a table may serve one game together; no other pair is known.
    let together = vec![(Wand::engine().id, Tables::engine().id)];
    let engines = Engines::start(&paths, registry.clone(), vec![wand(&data_dir), tables(&paths)], together, !prefs.first_start());
    let drive = Arc::new(::drive::Drive::open(paths.drive()));
    let cloud = CloudSync { store: drive.clone(), account: drive };
    let provided = Provided { serve: serve(), elevation, cloud, engines, prefs, overlay: overlay(paths.overlay_dll()) };
    let store = ::plugins::Store::new(paths.plugins(), paths.plugin_lock(), paths.plugin_cache());
    let plugins = Arc::new(client::plugins::Plugins::new(Arc::new(Host(store)), registry.clone()));
    plugins.start();
    // Read here so `shell::init` does no disk I/O.
    let fonts = client::locales::fonts(&paths.locales());
    gpui_kit::application().with_assets(shell::Assets).run(move |cx| {
        gpui_kit::init(cx);
        shell::init(&data_dir, registry.clone(), fonts, cx);
        let options = window_options(&data_dir, cx);
        let opened =
            gpui_kit::open_window(options, cx, move |window, cx| cx.new(|cx| Root::new(registry, plugins, data_dir, provided, window, cx)));
        cx.spawn(async move |_| opened.await.expect("failed to open window")).detach();
        // GPUI's Windows platform keeps running after the last window closes.
        cx.on_window_closed(|cx, _| {
            if cx.windows().is_empty() {
                journal::closing();
                cx.quit();
            }
        })
        .detach();
        cx.activate(true);
    });
}

/// The title bar marks it; a restart as administrator carries the game whose launch it continues.
fn elevation(hosted: Option<Hosted>, paths: &Paths) -> Elevation {
    Elevation {
        elevated: agent::elevated(),
        resume: launched(),
        hosted: hosted.map(|hosted| shell::Hosted { exe: hosted.exe.clone(), start: Box::new(|cx| hosted.start(cx)) }),
        hand_over: own_args().any(|arg| arg == host::LIBRARY).then(|| host::hand_over(paths.launch())),
        restart: |game| updater::restart_elevated(&env::current_exe()?, &[LAUNCH, game.as_str()]),
    }
}

/// The remote panel's server on the LAN address.
#[cfg(feature = "remote")]
fn serve() -> Option<shell::Serve> {
    Some(shell::Serve {
        bind: |side, chosen| {
            let server = remote::Server::bind(chosen)?;
            Ok((server.address(), Box::pin(server.serve(side))))
        },
        networks: remote::networks,
    })
}

#[cfg(not(feature = "remote"))]
fn serve() -> Option<shell::Serve> {
    None
}

/// Where the window was last time, else centered.
fn window_options(data_dir: &Path, cx: &mut App) -> WindowOptions {
    let (window_bounds, display_id) = shell::window_placement(data_dir, size(px(1280.), px(800.)), cx);
    WindowOptions {
        window_bounds: Some(window_bounds),
        display_id,
        titlebar: Some(TitlebarOptions { title: Some("Impulse".into()), appears_transparent: true, ..Default::default() }),
        window_min_size: Some(size(px(1024.), px(640.))),
        // `Root` shows it once drawn.
        show: false,
        ..Default::default()
    }
}

/// There only with its DLL beside the executable.
fn overlay(copies: PathBuf) -> Option<shell::Enter> {
    let exe = env::current_exe().ok()?;
    let overlay = ::overlay::Overlay::find(exe.parent()?, copies)?;
    Some(Arc::new(move |process| overlay.enter(process)))
}

/// Made anew each time it is turned on; its bridge's thread stays for the next.
fn wand(data_dir: &Path) -> Slot {
    let data_dir = data_dir.to_owned();
    let make = move || {
        let wand = Arc::new(Wand::new(data_dir.clone()));
        let capabilities = Capabilities {
            accounts: Some(wand.clone()),
            games: Some(wand.clone()),
            trainers: Some(wand.clone()),
            maps: Some(wand.clone()),
            account_maps: Some(wand.clone()),
            folders: Some(wand.clone()),
            downloads: Some(wand.clone()),
            setup: Some(wand.clone()),
            caches: Some(wand.clone()),
            ..Capabilities::default()
        };
        Built { capabilities, retire: Some(Box::new(move || wand.retire())) }
    };
    Slot { engine: Wand::engine(), available: true, make: Box::new(make) }
}

/// Made the first time it is turned on, then kept: its index has one owner, off or on.
fn tables(paths: &Paths) -> Slot {
    let (dir, made) = (paths.tables(), OnceLock::new());
    let make = move || {
        let tables: &Arc<Tables> = made.get_or_init(|| Arc::new(Tables::new(&dir)));
        let capabilities = Capabilities {
            trainers: Some(tables.clone()),
            imports: Some(tables.clone()),
            setup: Some(tables.clone()),
            folders: Some(tables.clone()),
            ..Capabilities::default()
        };
        Built { capabilities, retire: None }
    };
    Slot { engine: Tables::engine(), available: true, make: Box::new(make) }
}
