#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod host;
mod plugins;

use std::{env, path::PathBuf, sync::Arc};

use client::{
    Capabilities, Registry,
    library::GameId,
    storage::{self, Paths},
};
use gpui_kit::{AppContext as _, TitlebarOptions, WindowOptions, px, size};
use model::{Ref, SourceId};
use shell::{CloudSync, Elevation, Pending, Provided, Root};
use tables::Tables;
use wand::Wand;

use self::{host::Hosted, plugins::Host};

/// A restart as administrator names the game to launch: `--launch <game id>`.
const LAUNCH: &str = "--launch";

fn launched() -> Option<Pending> {
    let mut args = env::args().skip(1);
    args.find(|arg| arg == LAUNCH)?;
    Some(Pending::Game(GameId::of(&Ref::parse(&args.next()?)?)))
}

fn main() {
    let hosted = Hosted::parse();
    // One Impulse at a time: a second start shows the first, which may sit in the tray. An update's restart
    // waits for the one it replaces instead. A debug build claims nothing, so it runs beside an installed one.
    if !cfg!(debug_assertions) && !tray::claim(updater::restarted()) {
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
    // Built before the window: its browser bridge takes a moment to come up.
    let wand = Arc::new(Wand::new(data_dir.clone()));
    let registry = Arc::new(Registry::default());
    // The title bar marks it; a restart as administrator carries the game whose launch it continues.
    let elevation = Elevation {
        elevated: agent::elevated(),
        resume: launched(),
        hosted: hosted.map(|hosted| shell::Hosted { exe: hosted.exe.clone(), start: Box::new(|cx| hosted.start(cx)) }),
        restart: |game| updater::restart_elevated(&env::current_exe()?, &[LAUNCH, game.as_str()]),
    };
    registry.add(Capabilities {
        accounts: Some(wand.clone()),
        games: Some(wand.clone()),
        trainers: Some(wand.clone()),
        maps: Some(wand.clone()),
        account_maps: Some(wand.clone()),
        folders: Some(wand.clone()),
        overlays: Some(wand.clone()),
        downloads: Some(wand.clone()),
        setup: Some(wand.clone()),
        caches: Some(wand),
        ..Capabilities::default()
    });
    let drive = Arc::new(::drive::Drive::open(paths.drive()));
    let cloud = CloudSync { store: drive.clone(), account: drive };
    let tables = Arc::new(Tables::new(&paths.tables()));
    registry.add(Capabilities {
        trainers: Some(tables.clone()),
        imports: Some(tables.clone()),
        setup: Some(tables.clone()),
        folders: Some(tables),
        ..Capabilities::default()
    });
    let store = ::plugins::Store::new(paths.plugins(), paths.plugin_lock(), paths.plugin_cache());
    let plugins = Arc::new(client::plugins::Plugins::new(Arc::new(Host(store)), registry.clone()));
    plugins.start();
    // Read here so `shell::init` does no disk I/O.
    let fonts = client::locales::fonts(&paths.locales());
    gpui_kit::application().with_assets(shell::Assets).run(move |cx| {
        gpui_kit::init(cx);
        shell::init(&data_dir, registry.clone(), fonts, cx);
        // Where the window was last time, else centered.
        let (window_bounds, display_id) = shell::window_placement(&data_dir, size(px(1280.), px(800.)), cx);
        let options = WindowOptions {
            window_bounds: Some(window_bounds),
            display_id,
            titlebar: Some(TitlebarOptions { title: Some("Impulse".into()), appears_transparent: true, ..Default::default() }),
            window_min_size: Some(size(px(1024.), px(640.))),
            // `Root` shows it once drawn.
            show: false,
            ..Default::default()
        };
        // The remote panel's server on the LAN address.
        #[cfg(feature = "remote")]
        let serve: Option<shell::Serve> = Some(|side| {
            let server = remote::Server::bind()?;
            Ok((server.address(), Box::pin(server.serve(side))))
        });
        #[cfg(not(feature = "remote"))]
        let serve = None;
        gpui_kit::open_window(options, cx, |window, cx| {
            cx.new(|cx| Root::new(registry, plugins, data_dir, Provided { serve, elevation, cloud }, window, cx))
        })
        .expect("failed to open window");
        // gpui-pre-windows keeps running after the last window closes.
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
