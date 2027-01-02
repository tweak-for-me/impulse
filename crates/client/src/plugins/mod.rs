//! The user's plugins: what runs, where its parts stand, how it fares, and where it comes from. One facade, whose
//! registrations follow committed changes of the store. A call that reads a file or the network says it blocks.

pub mod draft;
mod health;
mod market;
mod places;
mod start;
#[cfg(test)]
mod tests;

use std::{
    path::Path,
    sync::{
        Arc, OnceLock,
        atomic::{AtomicBool, AtomicUsize},
    },
};

use futures::channel::mpsc;
use model::{
    Approval, Failure, Installed, PluginHost, PluginOrigin, SourceId, Value,
    extensions::{Active, Opened},
};
use parking_lot::{Mutex, RwLock};

use self::{health::Watch, market::Market, places::Layout};
pub use self::{
    health::{Fault, Health, location as fault_location},
    market::{
        Address, Catalog, Changes, Contact, Documents, Elsewhere, Entry, Found, From, Here, Look, Overview, Package, Problem, Readme,
        Repository, Row, Runs, Search, Seen, Standing, Step, TurnedOff, Update, UpdateStep, between, changes,
    },
    places::Placed,
    start::{Starting, Suspended},
};
use crate::{
    Registry,
    storage::{Paths, Stored},
};

/// What changed: read it anew.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Event {
    /// Which plugins run, or where their parts stand.
    Active,
    /// The overview, and so the catalog.
    Market,
    /// A plugin failed or was stopped.
    Health(SourceId),
    /// The watched folder.
    Draft,
}

pub struct Plugins {
    host: Arc<dyn PluginHost>,
    registry: Arc<Registry>,
    paths: Paths,
    safe: AtomicBool,
    suspended: Mutex<Option<Suspended>>,
    /// How many times this run marked a start.
    starts: Arc<AtomicUsize>,
    /// Held by every change of what is installed or runs.
    order: Mutex<()>,
    layout: OnceLock<RwLock<Stored<Layout>>>,
    active: RwLock<Vec<Arc<Active>>>,
    market: Market,
    watch: Arc<Watch>,
    events: Mutex<Option<mpsc::UnboundedReceiver<Event>>>,
}

impl Plugins {
    pub fn new(host: Arc<dyn PluginHost>, registry: Arc<Registry>, paths: &Paths) -> Self {
        Self::over(host, registry, paths, Arc::new(market::Internet), Here::now())
    }

    fn over(host: Arc<dyn PluginHost>, registry: Arc<Registry>, paths: &Paths, web: Arc<dyn market::Web>, here: Here) -> Self {
        let (changes, events) = mpsc::unbounded();
        Self {
            market: Market::new(host.clone(), web, here, paths, &registry),
            host,
            registry,
            paths: paths.clone(),
            safe: AtomicBool::new(false),
            suspended: Mutex::default(),
            starts: Arc::default(),
            order: Mutex::default(),
            layout: OnceLock::new(),
            active: RwLock::default(),
            watch: Arc::new(Watch::new(changes)),
            events: Mutex::new(Some(events)),
        }
    }

    /// The one stream of what changes; `None` once taken.
    pub fn listen(&self) -> Option<mpsc::UnboundedReceiver<Event>> {
        self.events.lock().take()
    }

    fn tell(&self, event: Event) {
        self.watch.tell(event);
    }

    /// The plugins that run.
    pub fn active(&self) -> Vec<Arc<Active>> {
        self.active.read().iter().filter(|a| a.life.live()).cloned().collect()
    }

    /// Those that failed too often and run no more.
    pub fn stopped(&self) -> Vec<SourceId> {
        self.active.read().iter().filter(|a| !a.life.live() && a.life.current()).map(|a| a.id.clone()).collect()
    }

    /// What installing the folder or the .zip at `pick` would grant, or all that is wrong with it (blocking). Nothing of it
    /// is installed: the script is only read by its engine.
    pub fn inspect(&self, pick: &Path) -> Result<Approval, Problem> {
        self.market.inspect(pick, None)
    }

    /// Installs the folder or the .zip the user picked and approved, and turns it on (blocking).
    pub fn install(&self, pick: &Path, approval: &Approval) -> Result<(), Problem> {
        self.admit(pick, approval, &PluginOrigin::File { name: file_name(pick) }, None)?;
        self.touch();
        Ok(())
    }

    fn admit(&self, pick: &Path, approval: &Approval, origin: &PluginOrigin, over: Option<&Installed>) -> Result<(), Problem> {
        Problem::room(self.paths.root(), approval.size)?;
        let _order = self.order.lock();
        let done = self.install_ordered(pick, approval, origin, over);
        self.recheck_watch();
        Ok(done?)
    }

    fn install_ordered(&self, pick: &Path, approval: &Approval, origin: &PluginOrigin, over: Option<&Installed>) -> Result<(), Failure> {
        if self.host.install(pick, approval, origin, over)? { self.activate(&approval.id) } else { Ok(()) }
    }

    pub fn set_enabled(&self, id: &SourceId, on: bool) -> Result<(), Failure> {
        self.change(|| {
            self.host.set_enabled(id, on)?;
            if on {
                return self.activate(id);
            }
            self.publish(id, None);
            Ok(())
        })
    }

    pub fn clear_storage(&self, id: &SourceId) -> Result<(), Failure> {
        self.change(|| self.host.clear_storage(id))
    }

    /// `keep`: its settings and saved data wait for a later install (blocking).
    pub fn remove(&self, id: &SourceId, keep: bool) -> Result<(), Failure> {
        self.change(|| {
            self.host.remove(id, keep)?;
            self.vacate(id);
            self.publish(id, None);
            self.watch.forget(id);
            Ok(())
        })
    }

    pub fn set_value(&self, id: &SourceId, setting: &str, value: Value) -> Result<(), Failure> {
        let text = matches!(value, Value::Text(_));
        self.change(|| {
            let running = self.host.set_value(id, setting, value)?;
            let done = if running { self.activate(id) } else { Ok(()) };
            if text {
                self.watch.forget_faults(id);
            }
            done
        })
    }

    /// The files of an installed plugin that are not as the user approved them (blocking): it does not start with them.
    pub fn changed(&self, id: &SourceId) -> Vec<String> {
        self.host.changed(id)
    }

    fn change<R>(&self, change: impl FnOnce() -> Result<R, Failure>) -> Result<R, Failure> {
        let done = {
            let _order = self.order.lock();
            let done = change();
            self.recheck_watch();
            done
        };
        self.touch();
        done
    }

    fn activate(&self, id: &SourceId) -> Result<(), Failure> {
        if self.safe_mode() {
            return Ok(());
        }
        let opened = self.host.open(id).inspect_err(|_| self.publish(id, None))?;
        if !opened.active.items.is_empty() {
            self.load_layout();
        }
        self.publish(id, Some(opened));
        Ok(())
    }

    /// Puts what `id` runs as in the place of what ran before.
    fn publish(&self, id: &SourceId, opened: Option<Opened>) {
        let mut active = self.active.write();
        if let Some(index) = active.iter().position(|old| old.id == *id) {
            active.remove(index).life.retire();
        }
        let capabilities = opened.map(|opened| {
            self.watch.attend(id, &opened.active.life);
            active.push(opened.active);
            active.sort_by(|a, b| a.id.as_str().cmp(b.id.as_str()));
            opened.capabilities
        });
        match capabilities.filter(|capabilities| capabilities.sources().next().is_some()) {
            Some(capabilities) => self.registry.add(capabilities),
            None => self.registry.remove(id),
        }
        drop(active);
        self.tell(Event::Active);
    }
}

fn file_name(path: &Path) -> String {
    path.file_name().map(|name| model::clean(&name.to_string_lossy())).unwrap_or_default()
}
