//! A real note goes over a stand-in's window, into its canvas and back. No account, source or run.

use std::{
    cell::Cell,
    env,
    process::{Child, Command},
    sync::Arc,
    time::Instant,
};

use anyhow::{Context as _, ensure};
use client::{Registry, storage::Paths};
use gpui_kit::{Empty, WindowOptions, prelude::*};
use model::{Canvas, Cursor, Failure, Layers, OverlayDll, Process, Rect, Texture, World};

use super::super::*;
use crate::{
    Assets,
    account::Account,
    engines::Engines,
    first_run::FirstRun,
    hotkeys::Hotkeys,
    input::Input,
    library::Library,
    overlay::{Dll, camera::GameCamera, over::window_of},
    run::Runs,
    setup::Setup,
    sources::Sources,
    trainer::Trainers,
    ui::text::Texts,
    update::Updates,
};

/// Run alone on an interactive Windows desktop. DEMO: the path of impulse-overlay's demo.exe.
#[test]
#[ignore]
fn a_note_goes_over_the_game_and_into_it_and_back() {
    let result = Rc::new(Cell::new(None));
    let done = result.clone();
    let temp = tempfile::tempdir().unwrap();
    let paths = Paths::new(temp.path());
    gpui_kit::application().with_assets(Assets).run(move |cx| {
        gpui_kit::init(cx);
        crate::ui::fonts::init(Vec::new(), cx);
        cx.set_global(Texts::new(i18n::Language::english(), &[], &[]));
        cx.spawn(async move |cx| {
            done.set(Some(routes(paths, cx).await));
            cx.update(|cx| cx.quit());
        })
        .detach();
    });
    result.take().unwrap().unwrap();
}

struct Stand(Child);

impl Drop for Stand {
    fn drop(&mut self) {
        let _ = self.0.kill();
    }
}

#[derive(Default)]
struct Shown(Cell<Option<Rect>>);

impl Layers for Shown {
    fn show(&self, layer: u32, rect: Rect, _: Texture) {
        assert_eq!(layer, TOASTS_LAYER);
        self.0.set(Some(rect));
    }
    fn hide(&self, _: u32) {
        self.0.set(None);
    }
    fn interact(&self, _: u32, _: bool) {}
    fn block(&self, _: bool) {}
    fn hide_button(&self, _: u8) {}
    fn cursor(&self, _: u32, _: Cursor) {}
    fn world(&self, _: &[String], _: bool) -> Result<World, Failure> {
        unreachable!("no pins in the world")
    }
}

struct NoDll;

impl OverlayDll for NoDll {
    fn enter(&self, _: &Process, _: Option<model::looks::BodyCode>) -> Result<Canvas, Failure> {
        unreachable!("no game runs")
    }
    fn over(&self, _: &Process, _: &[String], _: bool) -> Result<World, Failure> {
        unreachable!("no game runs")
    }
    fn release(&self) -> Option<String> {
        None
    }
    fn renew(&self) -> Result<bool, Failure> {
        Ok(false)
    }
}

const DOCKS: &[&Spec] = &[&TOASTS_DOCK];

type Made = (Entity<Layer>, Entity<InGame>, Entity<Glance>);

async fn made(paths: Paths, cx: &mut AsyncApp) -> Result<Made> {
    let options = WindowOptions { show: false, focus: false, ..Default::default() };
    let made = Rc::new(Cell::new(None));
    let out = made.clone();
    cx.open_window(options, move |window, cx| {
        let registry = Arc::new(Registry::default());
        let used = client::engines::Engines::start(&paths, registry.clone(), Vec::new(), Vec::new(), true);
        let sources = cx.new(|cx| Sources::new(&registry, cx));
        let settings = cx.new(|cx| Settings::new(crate::PrefsFile::open(&paths), &paths, registry.clone(), &sources, Arc::new(NoDll), cx));
        let engines = cx.new(|_| Engines::new(used.clone()));
        let first_run = cx.new(|cx| FirstRun::new(false, engines.clone(), cx));
        let setup = cx.new(|cx| Setup::new(registry.clone(), &sources, cx));
        let library = cx.new(|cx| Library::new(registry.clone(), &paths, settings.clone(), &sources, engines, window, cx));
        let account = cx.new(|cx| Account::new(registry.clone(), &library, &setup, &sources, cx));
        let trainers = cx.new(|cx| Trainers::new(registry.clone(), &paths, library.clone(), &account, &sources, cx));
        let runs = cx.new(|cx| Runs::new(library.clone(), trainers.clone(), used, None, |_, _| Ok(false), None, cx));
        let maps = cx.new(|cx| Maps::new(registry.clone(), &paths, library.clone(), runs.clone(), trainers.clone(), &sources, cx));
        let input = cx.new(|cx| Input::new(&runs, cx));
        let hotkeys = cx.new(|cx| Hotkeys::new(&paths, &library, trainers.clone(), runs.clone(), input.clone(), window, cx));
        let updates = cx.new(|cx| Updates::new(settings.clone(), runs.clone(), &paths, cx));
        let dll = cx.new(|cx| Dll::new(Arc::new(NoDll), &updates, first_run, cx));
        let in_game = cx.new(|cx| InGame::new(dll, &runs, &settings, &trainers, cx));
        let layer = cx.new(|cx| Layer::new(&hotkeys, &runs, &settings, input, in_game.clone(), window, cx));
        let docks = cx.new(|_| Docks::load(&paths, DOCKS));
        let notes = cx.new(|cx| Notes::new(&layer, &docks, &TOASTS_DOCK, &maps, &runs, &settings, cx));
        let camera = cx.new(|cx| GameCamera::new(&layer, (&runs, &trainers), &notes, &paths, cx));
        let world = cx.new(|cx| WorldPins::new(&layer, &maps, (&runs, &trainers), &settings, &camera, &notes, cx));
        let glance = cx.new(|cx| Glance::new(&layer, docks, maps, notes, &world, &settings, cx));
        out.set(Some((layer, in_game, glance)));
        cx.new(|_| Empty)
    })
    .await?;
    made.take().context("no window")
}

/// Until `is`, for two seconds at most: how long it took.
async fn until(what: &str, cx: &mut AsyncApp, mut is: impl FnMut(&mut App) -> bool) -> Result<()> {
    let start = Instant::now();
    while !cx.update(&mut is) {
        ensure!(start.elapsed() < Duration::from_secs(2), "not {what}");
        cx.background_executor().timer(Duration::from_millis(4)).await;
    }
    println!("{what}: {:.0?}", start.elapsed());
    Ok(())
}

async fn routes(paths: Paths, cx: &mut AsyncApp) -> Result<()> {
    let demo = env::var("DEMO").context("DEMO is not set")?;
    let stand = Stand(Command::new(demo).args(["game", "d3d11", "20"]).spawn()?);
    let mut game = None;
    until("the game is up", cx, |_| {
        // Its small window opens first.
        game = window_of(stand.0.id()).filter(|&game| place::area(game).is_some_and(|area| area.width >= 400));
        game.is_some()
    })
    .await?;
    let game = game.context("no game")?;
    let (layer, in_game, glance) = made(paths, cx).await?;
    let over = |cx: &App| glance.read(cx).over.as_ref().map(|over| over.borrow().handle());
    let place_of = |cx: &App| glance.read(cx).atlas.as_ref()?.layout()?.slots().last().map(|(_, slot)| slot.place);
    let shows = |cx: &App| glance.read(cx).over.as_ref().is_some_and(|over| !over.borrow().shown.is_empty());

    // The first time in front greets with the note.
    layer.update(cx, |_, cx| cx.emit(Playing::Front(game)));
    let first = |cx: &App| glance.read(cx).atlas.as_ref().is_some_and(|atlas| atlas.sent());
    until("the note is over the game", cx, |cx| first(cx) && shows(cx)).await?;
    let window = cx.update(|cx| over(cx)).context("no window over the game")?;
    let note = cx.update(|cx| place_of(cx)).context("no place")?;

    let area = place::area(game).context("no area")?;
    ensure!(place::area(window) == Some(area), "not over the game");
    place::at(game, Area { left: area.left + 60, top: area.top + 40, ..area });
    until("it follows the game", cx, |_| place::area(game) != Some(area) && place::area(window) == place::area(game)).await?;

    // As if the game had another window now, in the same place.
    glance.update(cx, |glance, _| {
        glance.over.as_ref().unwrap().borrow_mut().game = HWND::default();
        glance.wake();
    });
    until("a new window shows the note", cx, |cx| over(cx).is_some_and(|new| new != window) && shows(cx)).await?;
    ensure!(!foreground::is_window(window), "the window over the last one stays");
    let window = cx.update(|cx| over(cx)).context("no window over the game")?;

    let shown = Rc::new(Shown::default());
    let canvas = (shown.clone() as Rc<dyn Layers>, (area.width, area.height));
    in_game.update(cx, |in_game, cx| in_game.stand_in(Some(canvas), cx));
    until("the note is in the game", cx, |cx| shown.0.get().is_some() && over(cx).is_none()).await?;
    ensure!(!foreground::is_window(window), "the window over the game stays");
    let rect = shown.0.get().context("no layer")?;
    ensure!((rect.x, rect.y, rect.width, rect.height) == (note.left, note.top, note.width, note.height), "elsewhere in the game");

    in_game.update(cx, |in_game, cx| in_game.stand_in(None, cx));
    let left = in_game.update(cx, |in_game, _| (in_game.size(), in_game.take_other_gpu(), in_game.take_other_gpu()));
    ensure!(left == (None, true, false), "the other GPU is not told once: {left:?}");
    until("the note is over it again", cx, |cx| first(cx) && shows(cx)).await?;
    let window = cx.update(|cx| over(cx)).context("no window over the game")?;

    layer.update(cx, |_, cx| cx.emit(Playing::Away));
    until("nothing is left", cx, |cx| over(cx).is_none() && glance.read(cx).atlas.is_none()).await?;
    ensure!(!foreground::is_window(window), "the second window stays");
    Ok(())
}
