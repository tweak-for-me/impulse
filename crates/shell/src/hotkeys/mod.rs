//! Every hotkey: the app's own (`Global`) and the live run's chords, binding one by pressing its keys or buttons, the saved
//! choices and the hotkeys that fire on the same press (`clash`). All go through the app's one hook (`Input`); a capture
//! hides what it takes from every app.

mod arm;
mod caps;
mod capture;
mod clash;
mod extras;
mod global_cap;
mod menu;
mod native;
mod scope;
mod settings;
mod values;

use std::{
    cell::Cell,
    collections::{HashMap, HashSet},
    slice,
    sync::Arc,
};

use client::{
    bindings::{Choice, Flags, Global, Scope as Layer, Store, Target},
    library::GameId,
    profile::Collection,
    storage::Paths,
    trainer::{Keys, Sheet},
};
use futures::channel::mpsc;
use gpui_kit::{App, Context, Entity, EventEmitter, Task, Window};
use i18n::Arg;
use model::{Key, Ref};

use crate::{
    input::Input,
    library::{Library, LibraryEvent},
    run::{RunEvent, Runs},
    trainer::{TrainerEvent, Trainers},
    ui::{
        assets::Icon,
        key, say_undo,
        text::{Texts, tf},
    },
};

use arm::Press;
pub use caps::{collection_cap, remark, slot, slot_target, value_cap};
use capture::Capturing;
use clash::Clash;
pub use extras::{ExtraKey, ExtraPressed};
pub use global_cap::{GlobalCap, key_text};
pub use native::{caption, hint, pin_action, setting};
pub use scope::hotkeys_scope;
pub use settings::HotkeySettings;

/// Native keys changed. Rebinding them ends holds, so a runtime shortcut never emits this.
pub struct GlobalsChanged;

/// The user changed a key here: the sync carries it.
pub struct KeysEdited;

pub struct Hotkeys {
    store: Store,
    extras: HashMap<Arc<str>, extras::Row>,
    extra_presses: Option<Task<()>>,
    trainers: Entity<Trainers>,
    runs: Entity<Runs>,
    input: Entity<Input>,
    /// Where the bound chords send: one for the app's life, so a release owed by keys bound before still arrives.
    presses: mpsc::UnboundedSender<Press>,
    _presses: Task<()>,
    /// Counts the arming: a press made under an earlier one is not taken.
    revision: u64,
    armed: Vec<(crate::run::RunId, Arc<[crate::input::Bound]>)>,
    capture: Option<Capturing>,
    clashes: HashMap<Target, Clash>,
    /// How many keys of each trainer held clash.
    clash_counts: HashMap<Ref, usize>,
    /// The keys of the sheets held that act otherwise than a plain key.
    flags: HashMap<Target, Flags>,
    marks: values::Marks,
    /// The hotkey whose menu is open.
    menu: Option<Target>,
}

impl EventEmitter<GlobalsChanged> for Hotkeys {}
impl EventEmitter<KeysEdited> for Hotkeys {}

impl Hotkeys {
    pub fn new(
        paths: &Paths,
        library: &Entity<Library>,
        trainers: Entity<Trainers>,
        runs: Entity<Runs>,
        input: Entity<Input>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        cx.subscribe(&runs, Self::run_event).detach();
        cx.subscribe(&trainers, Self::trainer_event).detach();
        cx.subscribe(library, Self::library_event).detach();
        // A capture hides keys from every app: it must not outlive the user's attention.
        cx.observe_window_activation(window, |hotkeys, window, cx| {
            if !window.is_window_active() {
                hotkeys.cancel(cx);
            }
        })
        .detach();
        cx.observe_global::<Texts>(Self::relate).detach();
        let (presses, _presses) = arm::presses(cx);
        let mut hotkeys = Self {
            store: Store::load(paths),
            extras: HashMap::new(),
            extra_presses: None,
            trainers,
            runs,
            input,
            presses,
            _presses,
            revision: 0,
            armed: Vec::new(),
            capture: None,
            clashes: HashMap::new(),
            clash_counts: HashMap::new(),
            flags: HashMap::new(),
            marks: HashMap::new(),
            menu: None,
        };
        hotkeys.relate(cx);
        hotkeys
    }

    fn run_event(&mut self, _: Entity<Runs>, event: &RunEvent, cx: &mut Context<Self>) {
        if matches!(event, RunEvent::Live | RunEvent::Stopping | RunEvent::Ended) {
            self.follow(cx);
            self.relate(cx);
        }
    }

    fn trainer_event(&mut self, trainers: Entity<Trainers>, event: &TrainerEvent, cx: &mut Context<Self>) {
        let game = match event {
            TrainerEvent::Installed(game) => game,
            TrainerEvent::Uncollected { trainer, id, keyed } => {
                if self.active_cap() == Some(&Target::Collection { trainer: trainer.clone(), id: *id }) {
                    self.cancel(cx);
                }
                // Arming lets go of a mod held on by its key.
                if *keyed {
                    self.refire(slice::from_ref(trainer), cx);
                }
                return;
            }
            // Its name is in the clashes.
            TrainerEvent::Collected(_) if self.clashes.keys().any(|target| matches!(target, Target::Collection { .. })) => {
                return self.relate(cx);
            }
            TrainerEvent::HotkeysSwitched(game) if self.runs.read(cx).live_game() == Some(game) => return self.arm(cx),
            _ => return,
        };
        let Some(sheet) = trainers.read(cx).sheet(game) else { return };
        let (keys, trainer) = (self.laid(sheet), sheet.trainer.clone());
        // Its cap may be gone, and with it the click that ends the capture.
        if self.capturing().is_some_and(|target| target.trainer() == Some(&trainer)) {
            self.cancel(cx);
        }
        trainers.update(cx, |trainers, cx| trainers.bind(game, keys, cx));
        self.relate(cx);
    }

    fn library_event(&mut self, _: Entity<Library>, event: &LibraryEvent, cx: &mut Context<Self>) {
        match event {
            LibraryEvent::Opened | LibraryEvent::Retrained(_) => self.cancel(cx),
            LibraryEvent::Deleted(id) => {
                self.cancel(cx);
                let scope = Layer::Trainer(id.clone());
                self.store.reset(&scope);
                self.changed(&scope, cx);
            }
            _ => {}
        }
    }

    fn laid(&self, sheet: &Sheet) -> Keys {
        sheet
            .cheats()
            .iter()
            .map(|cheat| (self.store.slots(&sheet.trainer, cheat), self.store.value_keys(&sheet.trainer, &cheat.id)))
            .unzip()
    }

    /// `global`'s key; the overlay's own always has one.
    pub fn global(&self, global: Global) -> Option<Key> {
        self.store.global(global)
    }

    /// What else fires on `target`'s press.
    pub fn clash(&self, target: &Target) -> Option<&Clash> {
        self.clashes.get(target)
    }

    /// How many of `trainer`'s keys fire with another.
    pub fn clash_count(&self, trainer: &Ref) -> usize {
        self.clash_counts.get(trainer).copied().unwrap_or_default()
    }

    pub fn enabled(&self) -> bool {
        self.store.enabled()
    }

    /// Whether `game`'s hotkeys fire: its own switch, else the app's.
    pub fn enabled_for(&self, game: &GameId, cx: &App) -> bool {
        self.trainers.read(cx).game_profile(game).hotkeys.unwrap_or(self.store.enabled())
    }

    pub fn game_only(&self) -> bool {
        self.store.game_only()
    }

    pub fn is_armed(&self) -> bool {
        !self.armed.is_empty()
    }

    /// Whether a key of `game`'s trainer differs from its default.
    pub fn chose(&self, game: &GameId, cx: &App) -> bool {
        self.trainer(game, cx).is_some_and(|trainer| {
            let keyed = self.trainers.read(cx).profiles().trainer(&trainer).keyed().next().is_some();
            keyed || self.store.chose(&Layer::Trainer(trainer))
        })
    }

    /// Whether a key of any trainer differs from its default.
    pub fn customized(&self, cx: &App) -> bool {
        self.store.customized() || self.trainers.read(cx).profiles().keyed()
    }

    pub fn set_enabled(&mut self, on: bool, cx: &mut Context<Self>) {
        self.store.set_enabled(on);
        self.arm(cx);
    }

    pub fn set_game_only(&mut self, on: bool, cx: &mut Context<Self>) {
        self.store.set_game_only(on);
        self.arm(cx);
    }

    /// The trainer of `game`'s sheet, held now.
    fn trainer(&self, game: &GameId, cx: &App) -> Option<Ref> {
        self.trainers.read(cx).sheet(game).map(|sheet| sheet.trainer.clone())
    }

    /// How `target`, a cheat's key, acts: hidden from the game, on only while held.
    pub fn flags(&self, target: &Target) -> Flags {
        self.flags.get(target).copied().unwrap_or_default()
    }

    /// Makes `target`, a toggle's key, turn it on only while held, or toggle it again.
    pub fn set_holds(&mut self, target: &Target, hold: bool, cx: &mut Context<Self>) {
        if let Target::Cheat { trainer, cheat, slot } = target {
            self.store.set_holds(trainer, cheat, *slot, hold);
            self.changed(&Layer::Trainer(trainer.clone()), cx);
        }
    }

    /// Hides a press of `target`, a trainer's key, from the game, or lets it through.
    pub fn set_blocks(&mut self, target: &Target, block: bool, cx: &mut Context<Self>) {
        if self.key_collection(target, |collection| collection.block = block, cx) {
            return;
        }
        if let Some(trainer) = target.trainer() {
            self.store.set_blocks(target, block);
            self.changed(&Layer::Trainer(trainer.clone()), cx);
        }
    }

    /// Every key of `game`'s trainer back to the trainer's own, or off (`unset`).
    pub fn renew_game(&mut self, game: &GameId, unset: bool, cx: &mut Context<Self>) {
        if let Some(trainer) = self.trainer(game, cx) {
            self.renew(&Layer::Trainer(trainer), unset, cx);
        }
    }

    /// Every key of `scope` back to its default, or off (`unset`); the overlay's own keeps one.
    pub fn renew(&mut self, scope: &Layer, unset: bool, cx: &mut Context<Self>) {
        self.cancel(cx);
        match unset {
            false => self.store.reset(scope),
            true => self.store.unset(scope),
        }
        match scope {
            Layer::Trainer(trainer) => self.trainers.update(cx, |trainers, cx| trainers.unkey_collections(Some(trainer), cx)),
            Layer::Global => self.bind_extras(cx),
        }
        self.changed(scope, cx);
    }

    /// Every trainer's keys back to their defaults, in the sheets held and in the live run.
    pub fn reset_trainers(&mut self, cx: &mut Context<Self>) {
        self.cancel(cx);
        self.store.reset_trainers();
        self.trainers.update(cx, |trainers, cx| trainers.unkey_collections(None, cx));
        self.rebound_all(cx);
        cx.emit(KeysEdited);
    }

    /// Takes in the other PCs' hotkeys (`client::bindings::Store::merge`) and answers this PC's.
    pub fn merge(&mut self, documents: &[Vec<u8>], cx: &mut Context<Self>) -> anyhow::Result<Vec<u8>> {
        if let Some(changed) = self.store.merge_layers(documents)? {
            if changed.native || changed.trainers {
                self.cancel(cx);
            }
            if changed.native {
                cx.emit(GlobalsChanged);
            }
            if changed.extras {
                self.bind_extras(cx);
            }
            if changed.trainers {
                self.rebound_all(cx);
            } else if changed.native || changed.extras {
                self.relate(cx);
            }
        }
        Ok(self.store.document())
    }

    /// `rebound` for every sheet held, the app's keys read again with them.
    fn rebound_all(&mut self, cx: &mut Context<Self>) {
        let mut held: Vec<Ref> = Vec::new();
        for sheet in self.sheets_with_live(cx).0 {
            if !held.contains(&sheet.trainer) {
                held.push(sheet.trainer.clone());
            }
        }
        self.rebound(&held, cx);
    }

    /// A collection keeps its key in the trainer profile.
    pub fn choose(&mut self, target: &Target, choice: Choice, cx: &mut Context<Self>) {
        let chord = if let Choice::Bound(chord) = choice { Some(chord) } else { None };
        if self.key_collection(target, |collection| collection.bind(chord), cx) {
            return;
        }
        if !self.store.choose(target, choice) {
            return;
        }
        if matches!(target, Target::Extra(_)) {
            self.bind_extras(cx);
            self.relate(cx);
            cx.emit(KeysEdited);
        } else {
            let scope = target.trainer().map_or(Layer::Global, |trainer| Layer::Trainer(trainer.clone()));
            self.changed(&scope, cx);
        }
    }

    /// Changes the hotkey of the collection `target` is; `false` for any other key.
    fn key_collection(&mut self, target: &Target, change: impl FnOnce(&mut Collection), cx: &mut Context<Self>) -> bool {
        let Target::Collection { trainer, id } = target else { return false };
        self.trainers.update(cx, |trainers, cx| trainers.key_collection(trainer, *id, change, cx));
        self.refire(slice::from_ref(trainer), cx);
        true
    }

    fn changed(&mut self, scope: &Layer, cx: &mut Context<Self>) {
        match scope {
            Layer::Global => {
                cx.emit(GlobalsChanged);
                self.relate(cx);
            }
            Layer::Trainer(trainer) => self.rebound(slice::from_ref(trainer), cx),
        }
        cx.emit(KeysEdited);
    }

    /// Whether `game`'s trainer holds numpad keys `adapt_numpad` can move.
    pub fn adaptable(&self, game: &GameId, cx: &App) -> bool {
        self.trainers.read(cx).sheet(game).is_some_and(|sheet| self.store.adaptable(sheet.cheats(), &sheet.hotkeys))
    }

    /// Moves the numpad keys of `game`'s trainer to the main block, for a keyboard without a numpad.
    pub fn adapt_numpad(&mut self, game: &GameId, window: &mut Window, cx: &mut Context<Self>) {
        self.cancel(cx);
        let Some(sheet) = self.trainers.read(cx).sheet(game) else { return };
        let trainer = sheet.trainer.clone();
        let adapted = self.store.adapt_numpad(&trainer, sheet.cheats(), &sheet.hotkeys);
        self.changed(&Layer::Trainer(trainer.clone()), cx);
        let Some(adapted) = adapted else { return };
        let said = tf(cx, key::CHEATS_NUMPAD_MOVED, &[("count", Arg::Num(adapted.moved as f64))]);
        let (hotkeys, adapted) = (cx.weak_entity(), Cell::new(Some(adapted)));
        say_undo(said, Icon::Keyboard, window, cx, move |cx| {
            let Some(adapted) = adapted.take() else { return };
            hotkeys
                .update(cx, |hotkeys, cx| {
                    if let Some(trainer) = hotkeys.store.undo(adapted) {
                        hotkeys.changed(&Layer::Trainer(trainer), cx);
                    }
                })
                .ok();
        });
    }

    /// Lays the store's choices over the sheets of `held`, then `refire`.
    fn rebound(&mut self, held: &[Ref], cx: &mut Context<Self>) {
        let trainers = self.trainers.clone();
        trainers.update(cx, |trainers, cx| {
            for trainer in held {
                trainers.rebind(trainer, |sheet, _| self.laid(sheet), cx);
            }
        });
        self.refire(held, cx);
    }

    /// Relates the keys once, then binds the live run's anew when it is one of `held`: arming drops a press still queued.
    fn refire(&mut self, held: &[Ref], cx: &mut Context<Self>) {
        self.relate(cx);
        let rearm = self.runs.read(cx).live_sheets(cx).any(|(_, sheet)| held.contains(&sheet.trainer));
        if rearm {
            self.arm(cx);
        }
    }

    /// The sheets whose keys show: those held, and every live run's, a hidden tab's too; then the live ones alone.
    fn sheets_with_live<'a>(&self, cx: &'a App) -> (Vec<&'a Sheet>, Vec<&'a Sheet>) {
        let trainers = self.trainers.read(cx);
        let live: Vec<&Sheet> = self.runs.read(cx).live_sheets(cx).map(|(_, sheet)| sheet).collect();
        let mut seen = HashSet::new();
        let sheets = live.iter().copied().chain(trainers.sheets()).filter(|sheet| seen.insert(&sheet.trainer)).collect();
        (sheets, live)
    }

    /// Finds the hotkeys that fire with another again, among the app's own and the sheets held.
    fn relate(&mut self, cx: &mut Context<Self>) {
        let (sheets, live) = self.sheets_with_live(cx);
        let profiles = self.trainers.read(cx).profiles();
        self.clashes = clash::relate(self, profiles, &sheets, &live, cx);
        let store = &self.store;
        let slots = sheets.iter().flat_map(|sheet| {
            let cheats = sheet.cheats().iter().zip(&sheet.hotkeys);
            cheats.flat_map(|(cheat, slots)| (0..slots.len()).map(|slot| (&sheet.trainer, &cheat.id, slot)))
        });
        let flagged = slots.filter_map(|(trainer, cheat, slot)| {
            let flags = store.flags(trainer, cheat, slot);
            flags.any().then(|| (Target::Cheat { trainer: trainer.clone(), cheat: cheat.clone(), slot }, flags))
        });
        let blocked = sheets.iter().flat_map(|sheet| {
            let cheats = sheet.cheats().iter().zip(&sheet.value_keys);
            cheats.flat_map(move |(cheat, keys)| {
                let blocked = keys.iter().filter(|key| key.block);
                blocked.map(|key| {
                    (
                        Target::Value { trainer: sheet.trainer.clone(), cheat: cheat.id.clone(), id: key.id },
                        Flags { block: true, ..Flags::default() },
                    )
                })
            })
        });
        let collections = sheets.iter().flat_map(|sheet| {
            let blocked = profiles.trainer(&sheet.trainer).collections.iter().filter(|collection| collection.block);
            blocked.map(|collection| {
                let target = Target::Collection { trainer: sheet.trainer.clone(), id: collection.id };
                (target, Flags { block: true, ..Flags::default() })
            })
        });
        self.flags = flagged.chain(blocked).chain(collections).collect();
        self.marks = values::marks(&self.clashes, &self.flags, &sheets);
        self.clash_counts.clear();
        for trainer in self.clashes.keys().filter_map(Target::trainer) {
            *self.clash_counts.entry(trainer.clone()).or_default() += 1;
        }
        cx.notify();
    }
}
