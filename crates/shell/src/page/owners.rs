//! The slices' entities the page's views share, each made after those it listens to.

use std::sync::Arc;

use client::{Registry, storage::Paths};
use gpui_kit::{App, Entity, Window, prelude::*};

use super::Provided;
use crate::{
    account::Account,
    agreements::Agreements,
    crash,
    engines::Engines,
    first_run::FirstRun,
    hotkeys::Hotkeys,
    input::Input,
    library::{GamePicker, Library},
    map::Maps,
    overlay::{Dll, InGame, Layer},
    plugins::Plugins,
    remote::Remote,
    resources::Resources,
    run::{Ask, Elevation, Runs},
    settings::{Folders, Settings},
    setup::Setup,
    sounds::Cues,
    sources::Sources,
    sync::Syncer,
    trainer::Trainers,
    update::Updates,
};

pub(super) struct Owners {
    pub registry: Arc<Registry>,
    pub paths: Paths,
    pub settings: Entity<Settings>,
    pub engines: Entity<Engines>,
    /// Up on a first start, over the whole window until Finish.
    pub first_run: Entity<FirstRun>,
    pub agreements: Entity<Agreements>,
    pub setup: Entity<Setup>,
    pub folders: Entity<Folders>,
    pub library: Entity<Library>,
    pub account: Entity<Account>,
    pub trainers: Entity<Trainers>,
    pub runs: Entity<Runs>,
    pub maps: Entity<Maps>,
    pub resources: Entity<Resources>,
    pub plugins: Entity<Plugins>,
    pub hotkeys: Entity<Hotkeys>,
    pub sync: Entity<Syncer>,
    pub ask: Entity<Ask>,
    pub picker: Entity<GamePicker>,
    pub overlay_dll: Entity<Dll>,
    pub in_game: Entity<InGame>,
    pub layer: Entity<Layer>,
    pub cues: Entity<Cues>,
    pub updates: Entity<Updates>,
    /// None in a build without the remote panel's server.
    pub remote: Option<Entity<Remote>>,
    _sources: Entity<Sources>,
}

impl Owners {
    pub fn new(
        registry: Arc<Registry>,
        plugins: Arc<client::plugins::Plugins>,
        paths: Paths,
        provided: Provided,
        window: &mut Window,
        cx: &mut App,
    ) -> Self {
        let Provided { serve, elevation, cloud, engines: used, prefs, overlay } = provided;
        let sources = cx.new(|cx| Sources::new(&registry, cx));
        let settings = cx.new(|cx| Settings::new(prefs, &paths, registry.clone(), &sources, overlay.clone(), cx));
        let engines = cx.new(|_| Engines::new(used.clone()));
        let first_start = settings.read(cx).first_start();
        let first_run = cx.new(|cx| FirstRun::new(first_start, engines.clone(), cx));
        // Before whatever asks a source: it opens the accounts agreed to.
        let agreements =
            cx.new(|cx| Agreements::new(settings.clone(), registry.clone(), &sources, engines.clone(), first_run.clone(), window, cx));
        let setup = cx.new(|cx| Setup::new(registry.clone(), &sources, cx));
        let folders = cx.new(|cx| Folders::new(registry.clone(), &setup, &sources, cx));
        let library = cx.new(|cx| Library::new(registry.clone(), &paths, settings.clone(), &sources, engines.clone(), window, cx));
        let account = cx.new(|cx| Account::new(registry.clone(), &library, &setup, &sources, cx));
        let trainers = cx.new(|cx| Trainers::new(registry.clone(), &paths, library.clone(), &account, &sources, cx));
        let Elevation { resume, restart, hand_over, .. } = elevation;
        let runs = cx.new(|cx| Runs::new(library.clone(), trainers.clone(), used, resume, restart, hand_over, cx));
        crash::watch(&runs, cx);
        let maps = cx.new(|cx| Maps::new(registry.clone(), &paths, library.clone(), runs.clone(), trainers.clone(), &sources, cx));
        let resources = cx.new(|cx| Resources::new(registry.clone(), &paths, &sources, maps.clone(), cx));
        let plugins = cx.new(|_| Plugins::new(plugins, settings.clone()));
        let input = cx.new(|cx| Input::new(&runs, cx));
        let hotkeys = cx.new(|cx| Hotkeys::new(&paths, &library, trainers.clone(), runs.clone(), input.clone(), window, cx));
        let sync = cx.new(|cx| Syncer::new(cloud.store, cloud.account, maps.clone(), hotkeys.clone(), settings.clone(), &paths, cx));
        let ask = cx.new(|cx| Ask::new(runs.clone(), settings.clone(), window, cx));
        let picker = cx.new(|_| GamePicker::new(library.clone()));
        let updates = cx.new(|cx| Updates::new(settings.clone(), runs.clone(), &paths, cx));
        let overlay_dll = cx.new(|cx| Dll::new(overlay, &updates, first_run.clone(), cx));
        let in_game = cx.new(|cx| InGame::new(overlay_dll.clone(), &runs, &settings, &trainers, cx));
        let layer = cx.new(|cx| Layer::new(&hotkeys, &runs, &settings, input, in_game.clone(), window, cx));
        let cues = cx.new(|cx| Cues::new(&runs, &trainers, &settings, cx));
        let remote = serve.map(|serve| {
            let owners = (library.clone(), trainers.clone(), runs.clone(), maps.clone());
            cx.new(|cx| Remote::new(serve, settings.clone(), owners, &paths, cx))
        });
        Self {
            registry,
            paths,
            settings,
            engines,
            first_run,
            agreements,
            setup,
            folders,
            library,
            account,
            trainers,
            runs,
            maps,
            resources,
            plugins,
            hotkeys,
            sync,
            ask,
            picker,
            overlay_dll,
            in_game,
            layer,
            cues,
            updates,
            remote,
            _sources: sources,
        }
    }
}
