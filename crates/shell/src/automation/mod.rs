//! What one plugin sees of the app and does in it: the owners' state projected as it changes, what they committed, and
//! their own admission of each operation. One per plugin that asks, following no owner its grants do not need.

mod handles;
mod read;
#[cfg(test)]
mod tests;

use std::{
    collections::VecDeque,
    mem,
    sync::Arc,
    time::{Duration, Instant},
};

use client::{library::GameId, map::Pinned};
use gpui_kit::{App, Context, Entity, EntityId, EventEmitter, Subscription};
use model::{
    automation::{Operation, PERMISSIONS, PIN_FOUND, RUN_ENDED, RUN_LIVE},
    panels::{STORAGE, Snapshot},
};
use serde_json::{Value, json};

use crate::{
    library::{Library, LibraryEvent},
    map::{Found, MapChange, Maps},
    run::{RunEvent, RunFact, Runs, Tracked},
    settings::Settings,
    trainer::{GameMarksChanged, TrainerEvent, Trainers},
};
use handles::{Handles, Target};
use read::Topic;

/// The snapshot is another one: once per burst, never for a change that shows in no granted topic.
pub struct Changed(Vec<&'static str>);

impl Changed {
    /// What a plugin keeps calls none of it again: its own answer wrote it.
    pub fn affects(&self, inputs: Option<&[String]>) -> bool {
        self.0.iter().filter(|topic| **topic != STORAGE).any(|topic| inputs.is_none_or(|inputs| inputs.iter().any(|name| name == topic)))
    }
}

/// Something an owner committed; the snapshot already has it.
pub struct Fact {
    pub name: &'static str,
    pub data: Value,
}

/// What only the page can do: it knows what it shows, and has the questions a launch may need.
pub enum Asked {
    Open(GameId),
    Play(GameId),
    /// The window, from the home over it.
    Desktop,
}

impl EventEmitter<Asked> for Topics {}
impl EventEmitter<Changed> for Topics {}
impl EventEmitter<Fact> for Topics {}

pub struct Topics {
    library: Entity<Library>,
    trainers: Entity<Trainers>,
    runs: Entity<Runs>,
    maps: Entity<Maps>,
    settings: Entity<Settings>,
    grants: Vec<&'static str>,
    recent: VecDeque<Instant>,
    handles: Handles,
    /// The granted topics alone.
    state: Arc<Snapshot>,
    dirty: Vec<Topic>,
    /// Whom the player's place is heard from. No lease: nobody is asked for it here.
    player: Option<(EntityId, [Subscription; 2])>,
}

/// Permissions we have; a newer plugin may ask for others.
fn known(permissions: &[String]) -> Vec<&'static str> {
    PERMISSIONS.iter().copied().filter(|known| permissions.iter().any(|asked| asked == known)).collect()
}

impl Topics {
    pub fn new(
        library: Entity<Library>,
        trainers: Entity<Trainers>,
        runs: Entity<Runs>,
        maps: Entity<Maps>,
        settings: Entity<Settings>,
        permissions: &[String],
        cx: &mut Context<Self>,
    ) -> Self {
        let mut topics = Self {
            library,
            trainers,
            runs,
            maps,
            settings,
            grants: known(permissions),
            recent: VecDeque::new(),
            handles: Handles::default(),
            state: Arc::default(),
            dirty: Vec::new(),
            player: None,
        };
        topics.follow(cx);
        topics.mark(&Topic::ALL);
        topics.read_dirty(cx);
        topics
    }

    /// All mounts of a generation share one rate limit. Initial mounts are bounded by the manifest instead.
    pub fn admit_message(&mut self, now: Instant) -> bool {
        while self.recent.front().is_some_and(|at| now.duration_since(*at) >= Duration::from_secs(1)) {
            self.recent.pop_front();
        }
        if self.recent.len() >= 16 {
            return false;
        }
        self.recent.push_back(now);
        true
    }

    pub fn snapshot(&self, _: &App) -> Arc<Snapshot> {
        self.state.clone()
    }

    /// What the plugin has in its storage, for its screens.
    pub fn keep(&mut self, kept: Arc<Value>, cx: &mut Context<Self>) {
        if self.state.get(STORAGE).is_none_or(|old| !std::ptr::eq(old, &*kept)) {
            Arc::make_mut(&mut self.state).share(STORAGE, kept);
            cx.emit(Changed(vec![STORAGE]));
        }
    }

    /// A queued press keeps its targets, but sees the settings committed by preceding presses.
    pub fn for_press(&mut self, mut original: Arc<Snapshot>, cx: &App) -> Arc<Snapshot> {
        let key = Topic::Settings.key();
        if let Some(previous) = original.get(key) {
            let current = self.read(Topic::Settings, cx);
            if previous != &current {
                Arc::make_mut(&mut original).set(key, current);
            }
        }
        original
    }

    /// Hands the operation to its owner. `false`: not granted, its target is gone, or the owner refused it.
    pub fn admit(&mut self, operation: &Operation, cx: &mut Context<Self>) -> bool {
        self.granted(operation.permission()) && operation.validate().is_ok() && self.apply(*operation, cx)
    }

    fn apply(&self, operation: Operation, cx: &mut Context<Self>) -> bool {
        match operation {
            Operation::SetCollection { run, collection, on } => {
                let Some(&Target::Run(run)) = self.handles.get(run) else { return false };
                let Some(Target::Collection(trainer, collection)) = self.handles.get(collection) else { return false };
                // Another trainer's collection may have the same id.
                let its = self.runs.read(cx).live_sheets(cx).any(|(live, sheet)| live == run && sheet.trainer == *trainer);
                its && self.runs.update(cx, |runs, cx| runs.switch_collection(run, *collection, Some(on), cx))
            }
            Operation::SetValue { run, cheat, value } => {
                let Some(&Target::Run(run)) = self.handles.get(run) else { return false };
                self.runs.update(cx, |runs, cx| runs.set_state(run, cheat as usize, value, cx))
            }
            Operation::SelectGame { game } | Operation::Play { game } => {
                let Some(Target::Game(game)) = self.handles.get(game) else { return false };
                if self.library.read(cx).game(game).is_none() || self.trainers.read(cx).game_profile(game).hidden {
                    return false;
                }
                let asked = if matches!(operation, Operation::Play { .. }) { Asked::Play } else { Asked::Open };
                cx.emit(asked(game.clone()));
                true
            }
            Operation::LookAgain => {
                self.library.update(cx, |library, cx| library.relist(cx));
                true
            }
            Operation::Desktop => {
                cx.emit(Asked::Desktop);
                true
            }
            Operation::SetFavorite { game, on } => {
                let Some(Target::Game(game)) = self.handles.get(game) else { return false };
                if self.library.read(cx).game(game).is_none() {
                    return false;
                }
                if self.trainers.read(cx).game_profile(game).favorite != on {
                    self.trainers.update(cx, |trainers, cx| trainers.toggle_favorite(game, cx));
                }
                true
            }
            Operation::SetFound { pin, on } => {
                let Some((map, pin)) = self.handles.pin(pin) else { return false };
                self.maps.update(cx, |maps, cx| maps.mark_pin(map, pin, on, cx))
            }
            Operation::SetSetting { setting, on } => {
                if self.settings.read(cx).prefs().is_on(setting) != on {
                    self.settings.update(cx, |settings, cx| settings.edit(|prefs| prefs.set_switch(setting, on), cx));
                }
                true
            }
        }
    }

    fn granted(&self, permission: &str) -> bool {
        self.grants.contains(&permission)
    }

    fn shows(&self, topics: &[Topic]) -> bool {
        topics.iter().any(|topic| self.granted(topic.permission()))
    }

    fn follow(&mut self, cx: &mut Context<Self>) {
        if self.shows(&[Topic::Run, Topic::Sheet, Topic::Values, Topic::Player]) {
            cx.subscribe(&self.runs, Self::run_event).detach();
            self.follow_player(cx);
        }
        if self.granted(RUN_LIVE) || self.granted(RUN_ENDED) || self.shows(&[Topic::Run, Topic::Sheet, Topic::Values]) {
            cx.subscribe(&self.runs, Self::run_fact).detach();
        }
        if self.shows(&[Topic::Game, Topic::Games, Topic::Sheet, Topic::Values]) {
            cx.subscribe(&self.library, Self::library_event).detach();
        }
        if self.shows(&[Topic::Game, Topic::Games]) {
            cx.subscribe(&self.trainers, |topics, _, _: &GameMarksChanged, cx| topics.touch(&[Topic::Game, Topic::Games], cx)).detach();
            // Each keeps when it was played, and for how long.
            cx.subscribe(&self.runs, |topics, _, event: &RunEvent, cx| {
                if event.changes_state() {
                    topics.touch(&[Topic::Game, Topic::Games], cx);
                }
            })
            .detach();
        }
        if self.shows(&[Topic::Sheet, Topic::Values]) {
            cx.subscribe(&self.trainers, Self::trainer_event).detach();
        }
        if self.shows(&[Topic::Map]) {
            cx.subscribe(&self.maps, Self::map_changed).detach();
        }
        if self.granted(PIN_FOUND) {
            Maps::on_found(&self.maps, Self::found, cx).detach();
        }
        if self.shows(&[Topic::Settings]) {
            cx.observe(&self.settings, |topics, _, cx| topics.touch(&[Topic::Settings], cx)).detach();
        }
    }

    fn run_event(&mut self, _: Entity<Runs>, event: &RunEvent, cx: &mut Context<Self>) {
        if event.changes_state() {
            self.touch(&[Topic::Run, Topic::Sheet, Topic::Values], cx);
        }
        if event.changes_state() || matches!(event, RunEvent::Located) {
            self.follow_player(cx);
        }
    }

    fn follow_player(&mut self, cx: &mut Context<Self>) {
        if !self.shows(&[Topic::Player]) {
            return;
        }
        let tracker = self.runs.read(cx).live_run().and_then(|(_, run)| run.location_tracker().cloned());
        if tracker.as_ref().map(Entity::entity_id) == self.player.as_ref().map(|(tracker, _)| *tracker) {
            return;
        }
        self.player = tracker.map(|tracker| {
            let moved = cx.subscribe(&tracker, |topics, _, _: &Tracked, cx| topics.touch(&[Topic::Player], cx));
            // Its notify tells whether anyone still asks.
            let asked = cx.observe(&tracker, |topics, _, cx| topics.touch(&[Topic::Player], cx));
            (tracker.entity_id(), [moved, asked])
        });
        self.touch(&[Topic::Player], cx);
    }

    fn library_event(&mut self, _: Entity<Library>, event: &LibraryEvent, cx: &mut Context<Self>) {
        match event {
            LibraryEvent::Opened => self.touch(&[Topic::Game, Topic::Sheet, Topic::Values], cx),
            LibraryEvent::Listed | LibraryEvent::Switched | LibraryEvent::Retrained(_) => {
                self.touch(&[Topic::Game, Topic::Games, Topic::Sheet, Topic::Values], cx);
            }
            LibraryEvent::Linked | LibraryEvent::Importing | LibraryEvent::ImportChanged | LibraryEvent::Deleted(_) => {}
        }
    }

    fn trainer_event(&mut self, _: Entity<Trainers>, event: &TrainerEvent, cx: &mut Context<Self>) {
        let (game, dirty) = match event {
            TrainerEvent::Installed(game) | TrainerEvent::Changed(game) => (game, &[Topic::Sheet, Topic::Values][..]),
            TrainerEvent::Collected(game) => (game, &[Topic::Sheet][..]),
            TrainerEvent::Set { game, .. } | TrainerEvent::Sent { game, .. } => (game, &[Topic::Values][..]),
            TrainerEvent::Uncollected { trainer, id, .. } => return self.handles.forget(&Target::Collection(trainer.clone(), *id)),
            TrainerEvent::Rebound(_) | TrainerEvent::HotkeysSwitched(_) => return,
        };
        if self.library.read(cx).open_id() == Some(game) {
            self.touch(dirty, cx);
        }
    }

    fn map_changed(&mut self, _: Entity<Maps>, change: &MapChange, cx: &mut Context<Self>) {
        if matches!(change, MapChange::Offers | MapChange::Content | MapChange::Progress) {
            self.touch(&[Topic::Map], cx);
        }
    }

    fn run_fact(&mut self, _: Entity<Runs>, fact: &RunFact, cx: &mut Context<Self>) {
        self.mark(&[Topic::Run, Topic::Sheet, Topic::Values]);
        let (event, run, game, failed) = match fact {
            RunFact::Live { run, game } => (RUN_LIVE, *run, game, None),
            RunFact::Ended { run, game, failed } => (RUN_ENDED, *run, game, Some(*failed)),
        };
        self.tell(event, cx, |handles| {
            let mut data = json!({ "run": handles.of(Target::Run(run)), "game": handles.of(Target::Game(game.clone())) });
            if let Some(failed) = failed {
                data["failed"] = failed.into();
            }
            data
        });
        if event == RUN_ENDED {
            self.handles.forget(&Target::Run(run));
        }
    }

    fn found(&mut self, found: &Found, cx: &mut Context<Self>) {
        self.mark(&[Topic::Map]);
        self.tell(PIN_FOUND, cx, |handles| {
            let told = found.pins.iter().map(|(pin, name)| {
                // The name of the user's own pin is theirs, not the map's.
                let name = matches!(pin, Pinned::Map(_)).then_some(name);
                json!({ "pin": handles.of_pin(&found.copy, pin), "name": name })
            });
            let told: Vec<Value> = told.collect();
            json!({ "map": handles.of(Target::Map(found.map.clone())), "count": found.count, "pins": told })
        });
    }

    fn tell(&mut self, event: &'static str, cx: &mut Context<Self>, data: impl FnOnce(&mut Handles) -> Value) {
        self.refresh(cx);
        if self.granted(event) {
            cx.emit(Fact { name: event.trim_start_matches("event."), data: data(&mut self.handles) });
        }
    }

    fn mark(&mut self, topics: &[Topic]) {
        for &topic in topics {
            if self.granted(topic.permission()) && !self.dirty.contains(&topic) {
                self.dirty.push(topic);
            }
        }
    }

    /// A burst of changes is read once, after the current update.
    fn touch(&mut self, topics: &[Topic], cx: &mut Context<Self>) {
        let idle = self.dirty.is_empty();
        self.mark(topics);
        if idle && !self.dirty.is_empty() {
            let topics = cx.weak_entity();
            cx.defer(move |cx| {
                topics.update(cx, |topics, cx| topics.refresh(cx)).ok();
            });
        }
    }

    fn refresh(&mut self, cx: &mut Context<Self>) {
        let changed = self.read_dirty(cx);
        if !changed.0.is_empty() {
            cx.emit(changed);
        }
    }

    /// Whether any of it shows.
    fn read_dirty(&mut self, cx: &App) -> Changed {
        let mut changed = Changed(Vec::new());
        for topic in mem::take(&mut self.dirty) {
            let value = self.read(topic, cx);
            if self.state.get(topic.key()) != Some(&value) {
                Arc::make_mut(&mut self.state).set(topic.key(), value);
                changed.0.push(topic.key());
            }
        }
        changed
    }
}
