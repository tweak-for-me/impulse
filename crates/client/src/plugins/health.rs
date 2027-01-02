//! What goes wrong in the running plugins, for this start: the plugin stays out of the way of the rest, and the user
//! can tell its author.

use std::{
    collections::{HashMap, VecDeque},
    fmt::Write,
    sync::Arc,
};

use futures::channel::mpsc::UnboundedSender;
use model::{
    Installed, Mistake, SourceId, Value, Wrong, clean,
    extensions::{Lifetime, Told},
};
use parking_lot::Mutex;

use super::{Event, Plugins, draft::Watched};
use crate::storage::now;

/// Faults kept per plugin.
const KEPT: usize = 32;

/// A call of a plugin that failed by the plugin's own doing.
#[derive(Clone, Debug, PartialEq)]
pub struct Fault {
    /// Ms since 1970.
    pub at: u64,
    /// The part's id.
    pub part: String,
    /// The game that was open then.
    pub game: Option<Arc<str>>,
    pub location: String,
    /// In the plugin's or the sandbox's words, English.
    pub message: String,
    /// The one after which Impulse stopped the plugin.
    pub stopped: bool,
}

#[derive(Clone, Debug, Default)]
pub struct Health {
    /// The last 32, the latest first.
    pub faults: Vec<Fault>,
    /// When it was stopped for failing `FAULTS` times in a row, ms since 1970. Turned on again, it starts anew.
    pub stopped: Option<u64>,
    /// When each part last answered well, by its id: the age of the view that stays.
    pub good: HashMap<String, u64>,
}

#[derive(Default)]
struct Record {
    /// Whose calls count: a retired one may still have something to say.
    generation: u64,
    faults: VecDeque<Fault>,
    stopped: Option<u64>,
    good: HashMap<String, u64>,
}

/// Shared with the plugins' workers, which tell it what happens.
pub(super) struct Watch {
    records: Mutex<HashMap<SourceId, Record>>,
    game: Mutex<Option<Arc<str>>>,
    pub draft: Mutex<Option<Watched>>,
    events: UnboundedSender<Event>,
}

/// A position suitable for the clipboard, without its containing folder.
pub fn location(mistake: &Mistake) -> String {
    let file = clean(mistake.file.rsplit(['/', '\\']).next().unwrap_or_default());
    match mistake.at {
        Some((line, col)) => format!("{file}:{line}:{col}"),
        None => file,
    }
}

impl Watch {
    pub fn new(events: UnboundedSender<Event>) -> Self {
        Self { records: Mutex::default(), game: Mutex::default(), draft: Mutex::default(), events }
    }

    pub fn tell(&self, event: Event) {
        let _ = self.events.unbounded_send(event);
    }

    /// Listens to a plugin that starts: its failures so far stay, its stop does not.
    pub fn attend(self: &Arc<Self>, id: &SourceId, life: &Lifetime) {
        {
            let mut records = self.records.lock();
            let record = records.entry(id.clone()).or_default();
            (record.generation, record.stopped) = (life.generation, None);
        }
        let (watch, id, generation) = (self.clone(), id.clone(), life.generation);
        life.listen(move |told| watch.told(&id, generation, told));
    }

    fn told(&self, id: &SourceId, generation: u64, told: Told) {
        if self.draft.lock().as_mut().is_some_and(|draft| draft.told(id, generation, &told)) {
            self.tell(Event::Draft);
        }
        let mut records = self.records.lock();
        let Some(record) = records.get_mut(id).filter(|record| record.generation == generation) else { return };
        match told {
            Told::Ran { part, .. } => {
                // No text is made for a part that is known: this runs with every call.
                match record.good.get_mut(&part) {
                    Some(at) => *at = now(),
                    None => drop(record.good.insert(part, now())),
                }
                return;
            }
            Told::Said(..) => return,
            Told::Fault { part, mistake } => {
                let location = location(&mistake);
                let message = if let Wrong::Said(why) = mistake.what { clean(&why) } else { String::new() };
                record.faults.truncate(KEPT - 1);
                let game = self.game.lock().clone();
                record.faults.push_front(Fault { at: now(), part, game, location, message, stopped: false });
            }
            Told::Stopped => {
                record.stopped = Some(now());
                if let Some(last) = record.faults.front_mut() {
                    last.stopped = true;
                }
                self.tell(Event::Active);
            }
        }
        self.tell(Event::Health(id.clone()));
    }

    /// They may quote what a setting said before: a report hides only what it says now.
    pub fn forget_faults(&self, id: &SourceId) {
        if let Some(record) = self.records.lock().get_mut(id) {
            record.faults.clear();
        }
    }

    pub fn forget(&self, id: &SourceId) {
        self.records.lock().remove(id);
    }
}

impl Plugins {
    /// How `id` fares since Impulse started.
    pub fn health(&self, id: &SourceId) -> Health {
        self.watch.records.lock().get(id).map_or_else(Health::default, |record| Health {
            faults: record.faults.iter().cloned().collect(),
            stopped: record.stopped,
            good: record.good.clone(),
        })
    }

    /// The game a fault from now on is told with: the one opened or running.
    pub fn playing(&self, game: Option<&str>) {
        *self.watch.game.lock() = game.map(Into::into);
    }

    /// What to send the author, in English: versions, parts and messages. No path, no game, and none of the user's own
    /// words a setting holds.
    pub fn report(&self, plugin: &Installed) -> String {
        let health = self.health(&plugin.id);
        let here = self.here();
        let mut text = format!("{} {} ({})\n", plugin.name, plugin.version, plugin.id.plugin_id().unwrap_or_default());
        let _ = writeln!(text, "Impulse {}, {:?}, files {:.12}", here.version, here.system, plugin.digest);
        if let Some(failure) = &plugin.failure {
            let _ = writeln!(text, "Now: {:?}", failure.kind);
        }
        let secrets: Vec<_> = plugin
            .values
            .iter()
            .filter_map(|value| match value {
                Value::Text(text) if !text.trim().is_empty() => Some(text.as_str()),
                _ => None,
            })
            .collect();
        for fault in health.faults.iter().rev() {
            let mut message = secrets.iter().fold(fault.message.clone(), |message, secret| message.replace(secret, "..."));
            if let Some(game) = fault.game.as_deref().filter(|game| !game.is_empty()) {
                message = message.replace(game, "...");
            }
            // Free-form exceptions may include local paths with spaces. Do not try to guess where one ends.
            if message.contains('\\') || message.replace("://", "").contains('/') {
                message = "...".into();
            }
            let part = plugin.parts.iter().find(|part| part.id == fault.part);
            let title = part.map_or(String::new(), |part| format!(" \"{}\"", part.title));
            let stop = if fault.stopped { " (stopped)" } else { "" };
            let _ = writeln!(text, "- {}: {}{title}{stop}: {message}", fault.location, fault.part);
        }
        text
    }
}
