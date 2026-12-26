//! The live game's overlay in the IN-GAME mode: the canvas our overlay's DLL gives in the game (`Enter`), asked for when
//! a run goes live and dropped when it ends. The in-game HUD (`Layer`) and `Glance` draw their layers on it; whatever
//! fails leaves them over the game.

#[cfg(test)]
mod tests;

use std::{
    cell::{Cell, RefCell},
    rc::{Rc, Weak},
    time::{Duration, Instant},
};

use blocking::unblock;
use client::profile::OverlayMode;
use futures::StreamExt;
use gpui_kit::{App, AsyncApp, Context, CursorStyle, Entity, EventEmitter, MirrorFence, MirrorFrame, ScrollCursor, Task, WeakEntity};
use i18n::Key;
use model::{Canvas, CanvasEvent, Cursor, Failure, FailureKind, Fence, Layers, Process, Rect, Texture};
use overlay_window::place;

use super::dll::{Dll, DllEvent};
use crate::{
    run::{GameEvent, Runs},
    settings::Settings,
    trainer::{TrainerEvent, Trainers},
    ui::key,
};

/// The HUD's layer, the whole game's frame with the input, then Glance's panes'.
pub(super) const HUD_LAYER: u32 = 0;
pub(super) const GLANCE_LAYER: u32 = 1;
pub(super) const NEARBY_LAYER: u32 = 2;
pub(super) const TOASTS_LAYER: u32 = 3;
pub(super) const TRACKING_LAYER: u32 = 4;
/// Every layer: a shot hides them all.
const LAYERS: [u32; 5] = [HUD_LAYER, GLANCE_LAYER, NEARBY_LAYER, TOASTS_LAYER, TRACKING_LAYER];
// Past it the overlay enters anyway: a small windowed game.
const MAIN_WINDOW_WITHIN: Duration = Duration::from_secs(60);
const MAIN_WINDOW_POLL: Duration = Duration::from_millis(500);
/// A canvas not ready by then never will be: the overlay sees no frame of the game.
const READY_WITHIN: Duration = Duration::from_secs(10);

#[derive(Clone, Copy)]
pub(super) enum InGameEvent {
    /// What the current canvas says.
    Canvas(CanvasEvent),
    /// The canvas was dropped or ended.
    Gone,
    /// The canvas was refused or did not get ready in time (`stalled`).
    Stalled,
    /// The live game's overlay was turned off or on (`off`).
    Off,
}

/// The modes to choose from here.
pub fn modes() -> impl Iterator<Item = (Key, OverlayMode)> {
    MODES.into_iter().filter(|(_, mode)| mode.here() == *mode)
}

const MODES: [(Key, OverlayMode); 3] =
    [(key::OFF, OverlayMode::Off), (key::OVERLAY_MODE_OVER, OverlayMode::Over), (key::OVERLAY_MODE_IN_GAME, OverlayMode::InGame)];

pub struct InGame {
    dll: Entity<Dll>,
    runs: Entity<Runs>,
    settings: Entity<Settings>,
    trainers: Entity<Trainers>,
    // The live game's MODE as last resolved (`mode`): IN-GAME asks for the canvas, OFF has none.
    mode: OverlayMode,
    // Bumped whenever the canvas is dropped or asked for again: an answer or an event of an older one is ignored.
    generation: u64,
    // One ask at a time: an older one landing later would take the game's canvas from the newer.
    asking: bool,
    // The overlay went into it, bound to its window already: no wait for one.
    entered: Option<Process>,
    // Frame callbacks hold a `Weak`, so dropping this closes the layers whatever they do.
    layers: Option<Rc<dyn Layers>>,
    ready: bool,
    // When the canvas came, or `None` refused or ended: what `stalled` judges.
    landed: Option<Option<Instant>>,
    size: Option<(u32, u32)>,
    reader: Option<Task<()>>,
    // The canvas's: a shot of an older canvas never touches the current one.
    veil: Option<Rc<Veil>>,
}

/// A canvas's layers hidden while shots of the game are taken (`shots`); each running mirror's last frame shows its
/// layer again after the last.
struct Veil {
    layers: Weak<dyn Layers>,
    shots: Cell<u32>,
    mirrors: RefCell<[Weak<Mirrored>; LAYERS.len()]>,
}

/// A shot of the game under way: its canvas's layers show again once the last is dropped, whatever ended it.
pub(super) struct Veiled(Rc<Veil>);

impl Drop for Veiled {
    fn drop(&mut self) {
        let Veiled(veil) = self;
        veil.shots.set(veil.shots.get() - 1);
        if veil.shots.get() == 0 {
            for mirror in veil.mirrors.borrow().iter().filter_map(Weak::upgrade) {
                mirror.show();
            }
        }
    }
}

/// The frame and its first-show callback live exactly as long as the active mirror.
struct Mirrored {
    layer: u32,
    veil: Rc<Veil>,
    at: Cell<(i32, i32)>,
    last: Cell<Option<Texture>>,
    previous: Option<((i32, i32), Texture)>,
    first: Cell<Option<Box<dyn FnOnce()>>>,
}

impl Mirrored {
    fn new(veil: &Rc<Veil>, layer: u32, at: (i32, i32), first: impl FnOnce() + 'static) -> Rc<Self> {
        // A shot may end after a repack starts but before the first replacement draw.
        let previous = veil.mirrors.borrow()[layer as usize].upgrade().and_then(|old| old.frame());
        let mirror = Rc::new(Self {
            layer,
            veil: veil.clone(),
            at: Cell::new(at),
            last: Cell::new(None),
            previous,
            first: Cell::new(Some(Box::new(first))),
        });
        veil.mirrors.borrow_mut()[layer as usize] = Rc::downgrade(&mirror);
        mirror
    }

    fn frame(&self) -> Option<((i32, i32), Texture)> {
        self.last.get().map(|texture| (self.at.get(), texture)).or(self.previous)
    }

    fn show(&self) {
        if self.veil.shots.get() != 0 || !std::ptr::eq(self.veil.mirrors.borrow()[self.layer as usize].as_ptr(), self) {
            return;
        }
        let (Some(layers), Some(((x, y), frame))) = (self.veil.layers.upgrade(), self.frame()) else { return };
        layers.show(self.layer, Rect { x, y, width: frame.width, height: frame.height }, frame);
        if self.last.get().is_some()
            && let Some(first) = self.first.take()
        {
            first();
        }
    }
}

impl EventEmitter<InGameEvent> for InGame {}

impl InGame {
    pub fn new(
        dll: Entity<Dll>,
        runs: &Entity<Runs>,
        settings: &Entity<Settings>,
        trainers: &Entity<Trainers>,
        cx: &mut Context<Self>,
    ) -> Self {
        cx.observe(settings, |in_game, _, cx| in_game.rewant(cx)).detach();
        cx.subscribe(trainers, |in_game, _, event: &TrainerEvent, cx| {
            if matches!(event, TrainerEvent::Changed(game) if in_game.runs.read(cx).live_game() == Some(game)) {
                in_game.rewant(cx);
            }
        })
        .detach();
        cx.subscribe(runs, |in_game, _, event: &GameEvent, cx| {
            in_game.remode(cx);
            match event {
                GameEvent::Live => in_game.enter(cx),
                GameEvent::Left => in_game.leave(cx),
            }
        })
        .detach();
        // A game that has a DLL keeps its own.
        cx.subscribe(&dll, |in_game, _, event: &DllEvent, cx| match event {
            DllEvent::Came { first: true } if in_game.layers.is_none() => in_game.enter(cx),
            DllEvent::Failed if in_game.layers.is_none() && !in_game.asking => in_game.missing(cx),
            DllEvent::Came { .. } | DllEvent::Failed => {}
        })
        .detach();
        let (runs, settings, trainers) = (runs.clone(), settings.clone(), trainers.clone());
        let reader = None;
        let mut in_game = Self {
            dll,
            runs,
            settings,
            trainers,
            mode: OverlayMode::Over,
            generation: 0,
            asking: false,
            entered: None,
            layers: None,
            ready: false,
            landed: None,
            size: None,
            reader,
            veil: None,
        };
        in_game.remode(cx);
        in_game
    }

    /// The live game's overlay: its own mode, else the app's.
    fn mode(&self, cx: &App) -> OverlayMode {
        let own = self.runs.read(cx).live_game().and_then(|game| self.trainers.read(cx).game_profile(game).overlay());
        Self::preferred(own, self.settings.read(cx))
    }

    /// The mode selected for a game, before any runtime fallback.
    pub fn preferred(own: Option<OverlayMode>, settings: &Settings) -> OverlayMode {
        own.unwrap_or(settings.prefs().overlay()).here()
    }

    /// The live game's overlay is OFF: no canvas, no keys, no HUD.
    pub fn off(&self) -> bool {
        self.mode == OverlayMode::Off
    }

    /// OFF for the live game from now on.
    pub(super) fn turn_off(&self, cx: &mut Context<Self>) {
        if let Some(game) = self.runs.read(cx).live_game().cloned() {
            self.trainers.update(cx, |trainers, cx| trainers.set_overlay(&game, Some(OverlayMode::Off), cx));
        }
    }

    /// Resolves the live game's mode again and tells OFF's change: whether IN-GAME's changed.
    fn remode(&mut self, cx: &mut Context<Self>) -> bool {
        let (was, now) = (self.mode, self.mode(cx));
        self.mode = now;
        self.dll.update(cx, |dll, _| dll.want(now == OverlayMode::InGame));
        if (was == OverlayMode::Off) != (now == OverlayMode::Off) {
            cx.emit(InGameEvent::Off);
        }
        (was == OverlayMode::InGame) != (now == OverlayMode::InGame)
    }

    fn rewant(&mut self, cx: &mut Context<Self>) {
        if self.remode(cx) {
            self.enter(cx);
        }
    }

    /// The canvas was refused, or it ended, or it came and did not get ready with its size in time.
    pub(super) fn stalled(&self) -> bool {
        match self.landed {
            Some(Some(at)) => self.size().is_none() && at.elapsed() >= READY_WITHIN,
            Some(None) => true,
            None => false,
        }
    }

    /// IN-GAME and the canvas still on its way: the overlay goes into the game once it comes. Under Wine it is the only
    /// way in, so it never stops coming.
    pub(super) fn coming(&self) -> bool {
        self.mode == OverlayMode::InGame
            && self.size().is_none()
            && (client::wine() || !self.stalled() && (self.asking || self.landed.is_some()))
    }

    /// The game's frame as the overlay draws in it, once ready and known.
    pub(super) fn size(&self) -> Option<(u32, u32)> {
        self.size.filter(|_| self.ready)
    }

    pub(super) fn dll(&self) -> &Entity<Dll> {
        &self.dll
    }

    pub(super) fn layers(&self) -> Option<&dyn Layers> {
        self.layers.as_deref()
    }

    /// A window's frame callback: each frame goes into the game as `layer` at `at` in its frame; `first` runs
    /// after the first one.
    pub(super) fn frames(&self, layer: u32, at: (i32, i32), first: impl FnOnce() + 'static) -> Option<Box<dyn FnMut(MirrorFrame)>> {
        let mirror = Mirrored::new(self.veil.as_ref()?, layer, at, first);
        Some(Box::new(move |MirrorFrame { handle, width, height, adapter, ready }| {
            let ready = ready.map(|MirrorFence { handle, value }| Fence { handle, value });
            mirror.last.set(Some(Texture { handle, width, height, adapter, ready }));
            mirror.show();
        }))
    }

    /// A dock moved without changing its pixels.
    pub(super) fn place(&self, layer: u32, at: (i32, i32)) {
        if let Some(veil) = &self.veil
            && let Some(mirror) = veil.mirrors.borrow()[layer as usize].upgrade()
            && mirror.at.replace(at) != at
        {
            mirror.show();
        }
    }

    /// Hides the canvas's layers for a shot of the game; none without a canvas.
    pub(super) fn veil(&self) -> Option<Veiled> {
        let (layers, veil) = (self.layers.as_ref()?, self.veil.as_ref()?);
        veil.shots.set(veil.shots.get() + 1);
        // Every layer: one whose mirror is being replaced still shows its old frame.
        for layer in LAYERS {
            layers.hide(layer);
        }
        Some(Veiled(veil.clone()))
    }

    /// A window's cursor callback: the cursor it wants shows over `layer` in the game.
    pub(super) fn cursors(&self, layer: u32) -> Option<Box<dyn FnMut(CursorStyle)>> {
        let layers = Rc::downgrade(self.layers.as_ref()?);
        Some(Box::new(move |style| {
            if let Some(layers) = layers.upgrade() {
                layers.cursor(layer, cursor(style));
            }
        }))
    }

    /// Asks for a canvas in the live game, off the UI thread, in the IN-GAME mode.
    fn enter(&mut self, cx: &mut Context<Self>) {
        self.leave(cx);
        // The ask under way asks again when it lands.
        if !self.asking {
            self.ask(cx);
        }
    }

    fn ask(&mut self, cx: &mut Context<Self>) {
        if self.mode != OverlayMode::InGame {
            return;
        }
        // It asks again once the DLL is here; meanwhile the overlay goes over the game.
        if self.dll.read(cx).release().is_none() {
            return self.dll.update(cx, |dll, cx| dll.need(cx));
        }
        let Some(process) = self.runs.read(cx).process().cloned() else { return };
        let files = self.dll.read(cx).files();
        self.asking = true;
        let bound = self.entered.as_ref() == Some(&process);
        let (generation, pid) = (self.generation, process.pid);
        cx.spawn(async move |in_game, cx| {
            // The overlay binds to a window once, as it loads: a game still loading must show its own first.
            let until = Instant::now() + MAIN_WINDOW_WITHIN;
            let stale = |in_game: &WeakEntity<Self>, cx: &mut AsyncApp| {
                in_game.update(cx, |in_game, _| in_game.generation != generation).unwrap_or(true)
            };
            while !bound && !unblock(move || main_window(pid)).await && Instant::now() < until && !stale(&in_game, cx) {
                cx.background_executor().timer(MAIN_WINDOW_POLL).await;
            }
            let game = process.clone();
            let answer = if stale(&in_game, cx) { None } else { Some(unblock(move || files.enter(&game)).await) };
            in_game.update(cx, |in_game, cx| in_game.answered(generation, process, answer, cx)).ok();
        })
        .detach();
    }

    /// No DLL came for the canvas asked for: the HUD stays over the game.
    fn missing(&mut self, cx: &mut Context<Self>) {
        if self.mode == OverlayMode::InGame && self.runs.read(cx).process().is_some() {
            self.arrived(self.generation, Err(Failure::new(FailureKind::SetupNeeded)), cx);
        }
    }

    /// `answer` to the ask of `generation`, `None` when it was given up: a late one is asked again.
    fn answered(&mut self, generation: u64, process: Process, answer: Option<Result<Canvas, Failure>>, cx: &mut Context<Self>) {
        self.asking = false;
        let Some(answer) = answer.filter(|_| generation == self.generation) else { return self.ask(cx) };
        match &answer {
            Ok(_) => self.entered = Some(process),
            Err(failure) if failure.kind == FailureKind::SetupNeeded => self.dll.update(cx, |dll, cx| dll.lost(cx)),
            Err(_) => {}
        }
        self.arrived(generation, answer, cx);
    }

    /// The run is going or gone, another one is live or the mode changed: the canvas goes, a late answer with it.
    fn leave(&mut self, cx: &mut Context<Self>) {
        self.reader = None;
        self.drop_canvas(cx);
    }

    fn drop_canvas(&mut self, cx: &mut Context<Self>) {
        self.generation += 1;
        let had = self.layers.take().is_some();
        (self.ready, self.landed, self.size, self.veil) = (false, None, None, None);
        if had {
            cx.emit(InGameEvent::Gone);
        }
    }

    fn arrived(&mut self, generation: u64, answer: Result<Canvas, Failure>, cx: &mut Context<Self>) {
        let Canvas { layers, mut events } = match answer {
            Ok(canvas) => canvas,
            // No DLL for this game, or another app draws in it: the HUD stays over the game.
            Err(failure) => {
                self.landed = Some(None);
                cx.emit(InGameEvent::Stalled);
                return log::debug!("no in-game overlay: {:?}", failure.kind);
            }
        };
        self.landed = Some(Some(Instant::now()));
        cx.spawn(async move |in_game, cx| {
            cx.background_executor().timer(READY_WITHIN).await;
            in_game
                .update(cx, |in_game, cx| {
                    if generation == in_game.generation && in_game.stalled() {
                        cx.emit(InGameEvent::Stalled);
                    }
                })
                .ok();
        })
        .detach();
        let layers: Rc<dyn Layers> = layers.into();
        self.veil = Some(Rc::new(Veil { layers: Rc::downgrade(&layers), shots: Cell::new(0), mirrors: RefCell::default() }));
        self.layers = Some(layers);
        self.reader = Some(cx.spawn(async move |in_game, cx| {
            while let Some(event) = events.next().await {
                if in_game.update(cx, |in_game, cx| in_game.canvas_event(generation, event, cx)).is_err() {
                    return;
                }
            }
            in_game.update(cx, |in_game, cx| in_game.canvas_ended(generation, cx)).ok();
        }));
    }

    fn canvas_event(&mut self, generation: u64, event: CanvasEvent, cx: &mut Context<Self>) {
        if generation != self.generation {
            return;
        }
        match event {
            CanvasEvent::Ready => {
                log::debug!("in-game overlay: the canvas is ready");
                self.ready = true
            }
            CanvasEvent::Resized { width, height } => {
                log::debug!("in-game overlay: the canvas is {width}x{height}");
                self.size = Some((width, height))
            }
            CanvasEvent::Input { .. } => {}
        }
        cx.emit(InGameEvent::Canvas(event));
    }

    /// The overlay can no longer draw: back over the game.
    fn canvas_ended(&mut self, generation: u64, cx: &mut Context<Self>) {
        if generation == self.generation {
            log::debug!("the in-game overlay ended");
            self.drop_canvas(cx);
            // No other comes unasked: under Wine the hotkey must say so.
            self.landed = Some(None);
        }
    }
}

/// The window the overlay would bind to, the game's in front, else its first visible one, is of a game's size: not a
/// splash screen nor the hidden window an Unreal game holds in front while it loads.
fn main_window(pid: u32) -> bool {
    let window = foreground::window().filter(|&window| foreground::owner(window) == pid).or_else(|| foreground::first_window_of(pid));
    window.and_then(place::area).is_some_and(|area| area.width >= 640 && area.height >= 480)
}

/// As GPUI shows it on Windows.
fn cursor(style: CursorStyle) -> Cursor {
    match style {
        CursorStyle::IBeam | CursorStyle::IBeamCursorForVerticalLayout => Cursor::Text,
        CursorStyle::Crosshair => Cursor::Cross,
        CursorStyle::PointingHand | CursorStyle::DragLink => Cursor::Hand,
        CursorStyle::ResizeLeft | CursorStyle::ResizeRight | CursorStyle::ResizeLeftRight | CursorStyle::ResizeColumn => {
            Cursor::ResizeLeftRight
        }
        CursorStyle::ResizeUp | CursorStyle::ResizeDown | CursorStyle::ResizeUpDown | CursorStyle::ResizeRow => Cursor::ResizeUpDown,
        // Ours are not the system's, which are all a game's window can take.
        CursorStyle::Scroll(ScrollCursor::LeftRight | ScrollCursor::Left | ScrollCursor::Right) => Cursor::ResizeLeftRight,
        CursorStyle::Scroll(_) => Cursor::ResizeUpDown,
        CursorStyle::ResizeUpLeftDownRight => Cursor::ResizeFalling,
        CursorStyle::ResizeUpRightDownLeft => Cursor::ResizeRising,
        CursorStyle::OperationNotAllowed => Cursor::NotAllowed,
        _ => Cursor::Arrow,
    }
}
