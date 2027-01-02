//! The app's one keyboard and mouse hook: every hotkey (the trainer's chords, the overlay's keys) judged by where the
//! user is as it is pressed, the capture of a new chord, and the keys typed into the HUD inside the game.

mod judge;

use std::{
    io,
    sync::{
        Arc,
        atomic::{AtomicU8, AtomicU32, Ordering::Relaxed},
        mpsc as sync,
    },
};

use blocking::unblock;
use foreground::Held;
use futures::channel::mpsc;
use gpui_kit::{Context, Entity, Task};
use keyhook::{Binding, Hook, Step};
use model::{Modifiers, Trigger};

use crate::run::{GameEvent, Runs};
use judge::Judge;

/// Where a binding acts, judged as it is pressed.
#[derive(Clone, Copy, PartialEq)]
pub enum Scope {
    /// The live game in front, with no HUD up.
    Game,
    Anywhere,
    /// The live game in front or the HUD up; the key is hidden from every app when it acts.
    Hud,
}

/// The overlay as the keys see it.
#[derive(Clone, Copy, PartialEq, Default)]
pub enum Hud {
    #[default]
    Off,
    Over,
    /// Inside the game's frame and ready: the game keeps the focus, so the HUD's keys come from here.
    Inside,
}

/// What a binding does; it runs on the hook thread, so it only forwards to a channel.
pub type Action = Arc<dyn Fn() + Send + Sync>;

/// A key bound, and where it acts. `hide`: its press is hidden from every app while the live game is in front; a `Hud`
/// key's always is. `release` runs when the combination is no longer held.
#[derive(Clone)]
pub struct Bound {
    pub trigger: Trigger,
    pub scope: Scope,
    pub hide: bool,
    pub action: Action,
    pub release: Option<Action>,
}

impl Bound {
    pub fn hud(trigger: Trigger, action: Action, release: Option<Action>) -> Self {
        Self { trigger, scope: Scope::Hud, hide: false, action, release }
    }
}

/// A key typed into the HUD inside the game, with the modifiers held as it went down.
#[derive(Clone, Copy)]
pub struct HudKey {
    pub vk: u8,
    pub scan: u16,
    pub held: Held,
}

pub struct Input {
    shared: Arc<Shared>,
    trainers: Vec<Arc<[Bound]>>,
    overlay: Option<Vec<Bound>>,
    extras: Vec<Bound>,
    capture: Option<mpsc::UnboundedSender<Step>>,
    // The hook thread sends to `typing`; the HUD takes `typed` once.
    typing: mpsc::UnboundedSender<HudKey>,
    typed: Option<mpsc::UnboundedReceiver<HudKey>>,
    // The same way, for who shows keys.
    holding: mpsc::UnboundedSender<Modifiers>,
    held: Option<mpsc::UnboundedReceiver<Modifiers>>,
    hook: Option<Running>,
    starting: Option<Starting>,
}

struct Starting {
    mouse: bool,
    configs: sync::Sender<Config>,
    _task: Task<()>,
}

struct Running {
    hook: Hook,
    mouse: bool,
    configs: sync::Sender<Config>,
}

/// Read by the hook thread as keys come: a press is judged when it happens, a change restarts nothing.
#[derive(Default)]
struct Shared {
    // The live game's process; 0 for none.
    live: AtomicU32,
    hud: AtomicU8,
}

impl Shared {
    fn hud(&self) -> Hud {
        match self.hud.load(Relaxed) {
            1 => Hud::Over,
            2 => Hud::Inside,
            _ => Hud::Off,
        }
    }
}

/// What the hook thread acts on; it takes a new one at the next key and keeps the keys held.
struct Config {
    bound: Vec<(Trigger, Binding<Bound>)>,
    capture: Option<mpsc::UnboundedSender<Step>>,
}

impl Input {
    pub fn new(runs: &Entity<Runs>, cx: &mut Context<Self>) -> Self {
        cx.subscribe(runs, |input, runs, _: &GameEvent, cx| {
            input.shared.live.store(runs.read(cx).pid().unwrap_or(0), Relaxed);
            input.sync(cx);
        })
        .detach();
        Self::idle()
    }

    fn idle() -> Self {
        let (typing, typed) = mpsc::unbounded();
        let (holding, held) = mpsc::unbounded();
        Self {
            shared: Arc::default(),
            trainers: Vec::new(),
            overlay: None,
            extras: Vec::new(),
            capture: None,
            typing,
            typed: Some(typed),
            holding,
            held: Some(held),
            hook: None,
            starting: None,
        }
    }

    /// `None` turns off both slices of app keys.
    pub fn bind_overlay(&mut self, bound: Option<Vec<Bound>>, cx: &mut Context<Self>) {
        self.overlay = bound;
        self.sync(cx);
    }

    pub fn app_keys_enabled(&self) -> bool {
        self.overlay.is_some()
    }

    pub fn bind_extras(&mut self, bound: Vec<Bound>, cx: &mut Context<Self>) {
        if bound.is_empty() && self.extras.is_empty() {
            return;
        }
        self.extras = bound;
        if self.app_keys_enabled() {
            self.sync(cx);
        }
    }

    pub fn bind_trainers(&mut self, bound: impl Iterator<Item = Arc<[Bound]>>, cx: &mut Context<Self>) {
        let next: Vec<_> = bound.collect();
        if self.trainers.len() == next.len() && self.trainers.iter().zip(&next).all(|(old, new)| Arc::ptr_eq(old, new)) {
            return;
        }
        self.trainers = next;
        self.sync(cx);
    }

    fn bindings(&self) -> impl Iterator<Item = &Bound> {
        let app = self.overlay.iter().flat_map(move |native| native.iter().chain(&self.extras));
        self.trainers.iter().flat_map(|keys| keys.iter()).chain(app)
    }

    pub fn set_hud(&mut self, hud: Hud, cx: &mut Context<Self>) {
        if hud != self.shared.hud() {
            self.shared.hud.store(hud as u8, Relaxed);
            self.sync(cx);
        }
    }

    /// The keys typed into the HUD inside the game, given once: to the HUD.
    pub fn typed_keys(&mut self) -> Option<mpsc::UnboundedReceiver<HudKey>> {
        self.typed.take()
    }

    /// The modifiers held, told as they change while the hook runs; given once.
    pub fn held_modifiers(&mut self) -> Option<mpsc::UnboundedReceiver<Modifiers>> {
        self.held.take()
    }

    /// Every key and button goes to the capture until `end_capture`, and nothing fires. The steps end when the hook
    /// cannot start.
    pub fn capture(&mut self, cx: &mut Context<Self>) -> mpsc::UnboundedReceiver<Step> {
        let (steps, received) = mpsc::unbounded();
        self.capture = Some(steps);
        self.sync(cx);
        received
    }

    pub fn end_capture(&mut self, cx: &mut Context<Self>) {
        if self.capture.take().is_some() {
            self.sync(cx);
        }
    }

    fn wanted(&self) -> bool {
        self.shared.live.load(Relaxed) != 0 || self.shared.hud() != Hud::Off || self.capture.is_some()
    }

    /// The hook runs while a run is live, the HUD is up (its key closes it) or a capture is on; the mouse's only
    /// while a chord or the capture needs it.
    fn sync(&mut self, cx: &mut Context<Self>) {
        if !self.wanted() {
            return self.stop();
        }
        let (config, mouse) = (self.config(), self.mouse());
        if let Some(running) = &mut self.hook {
            let _ = running.configs.send(config);
            if running.mouse != mouse {
                match running.hook.set_mouse(mouse) {
                    Ok(()) => running.mouse = mouse,
                    Err(e) => log::warn!("mouse hotkeys: {e}"),
                }
            }
            return;
        }
        if let Some(starting) = &mut self.starting {
            let _ = starting.configs.send(config);
            starting.mouse = mouse;
            return;
        }
        self.start(config, mouse, cx);
    }

    /// A hook on its way is dropped as it comes.
    fn stop(&mut self) {
        self.starting = None;
        if self.hook.take().is_some() {
            // Their ups are seen by nobody.
            let _ = self.holding.unbounded_send(Modifiers::default());
        }
    }

    fn mouse(&self) -> bool {
        self.capture.is_some() || self.bindings().any(|bound| bound.trigger.uses_mouse())
    }

    /// Every owner's bindings and the capture, for the hook thread.
    fn config(&self) -> Config {
        let bound = self.bindings().map(|bound| (bound.trigger, Binding { action: bound.clone(), block: bound.scope == Scope::Hud }));
        Config { bound: bound.collect(), capture: self.capture.clone() }
    }

    /// Starts the hook off this thread; it is taken in with the mouse as asked by then.
    fn start(&mut self, config: Config, mouse: bool, cx: &mut Context<Self>) {
        let (configs, received) = sync::channel();
        let _ = configs.send(config);
        let mut judge = Judge::new(self.shared.clone(), received, self.typing.clone(), self.holding.clone());
        let task = cx.spawn(async move |input, cx| {
            let hook = unblock(move || Hook::start(mouse, client::wine(), move |stroke| judge.stroke(stroke))).await;
            let _ = input.update(cx, |input, _| input.started(hook, mouse));
        });
        self.starting = Some(Starting { mouse, configs, _task: task });
    }

    /// `mouse`: as the hook was started with.
    fn started(&mut self, hook: io::Result<Hook>, mouse: bool) {
        let Some(starting) = self.starting.take() else { return };
        let hook = match hook {
            Ok(hook) => hook,
            Err(e) => {
                log::warn!("hotkeys are off: {e}");
                self.capture = None;
                return;
            }
        };
        if starting.mouse != mouse
            && let Err(e) = hook.set_mouse(starting.mouse)
        {
            log::warn!("mouse hotkeys: {e}");
        }
        self.hook = Some(Running { hook, mouse: starting.mouse, configs: starting.configs });
    }
}
