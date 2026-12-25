//! The host the overlay DLL dials: a hidden window of ours with the title the DLL looks for, on a thread of its own,
//! one per app. Every message to the DLL goes from that thread, never from a `Layers` call or inside the DLL's own send.

mod link;
mod window;

use std::{
    sync::{LazyLock, mpsc::sync_channel},
    thread,
};

use anyhow::{Context, Result};
use futures::{StreamExt, channel::mpsc};
use model::{Canvas, Cursor, FailureKind, Layers, Process, Rect, Texture};
use parking_lot::Mutex;

pub use super::state::Load;
use super::state::{Bound, State};
use window::wake;

static STATE: LazyLock<Mutex<State>> = LazyLock::new(Mutex::default);
static STARTING: Mutex<()> = Mutex::new(());

/// Blocking. Starts the host once; `Refused` while another (Wand's) holds the title.
pub fn start() -> Result<()> {
    let _one = STARTING.lock();
    let ours = STATE.lock().window;
    window::alone(ours)?;
    // A resting host wakes on `bind` only: a failed `enter` leaves it resting.
    if ours != 0 {
        return Ok(());
    }
    let (ready, started) = sync_channel(1);
    thread::Builder::new().name("overlay host".into()).spawn(move || window::run(&ready)).context("cannot start the overlay host")?;
    started.recv().context("the overlay host ended")?
}

/// `Some(Ok(()))`: the DLL is in `process`, `Some(Err(kind))`: its load failed, `None`: not tried.
pub fn loaded(process: &Process) -> Option<std::result::Result<(), FailureKind>> {
    let state = STATE.lock();
    let (_, load) = state.mapped.get(&process.pid).filter(|(known, _)| known == process)?;
    Some(match load {
        Load::Failed(kind) => Err(*kind),
        Load::Running | Load::Kept { .. } => Ok(()),
    })
}

/// Recorded before the load starts, as the DLL dials in from inside it.
pub fn record(process: &Process, load: Load) {
    STATE.lock().record(process, load);
}

/// Retires `process` once it exits, releasing its image lock and waking the host to rest if idle.
pub fn retire(process: &Process) {
    let mut state = STATE.lock();
    if state.retire(process) {
        wake(&mut state);
    }
}

/// Blocking. Lets go of every recorded game that ended, also one whose link and canvas closed before it did.
pub fn sweep() {
    let pids: Vec<u32> = {
        let state = STATE.lock();
        state.mapped.keys().chain(state.clients.keys()).copied().collect()
    };
    pids.into_iter().for_each(retire_if_gone);
}

/// Lets go of a game that ended: its DLL's image unlocks and its pid may come again as another process.
fn retire_if_gone(pid: u32) {
    let candidates: Vec<Process> = {
        let state = STATE.lock();
        state.mapped.get(&pid).map(|(p, _)| p).into_iter().chain(state.clients.get(&pid).and_then(|c| c.process())).cloned().collect()
    };
    if candidates.is_empty() {
        return;
    }
    let live = agent::of(pid);
    let mut state = STATE.lock();
    let changed = candidates.into_iter().filter(|p| live.as_ref() != Some(p)).fold(false, |acc, p| acc | state.retire(&p));
    if changed {
        wake(&mut state);
    }
}

/// The canvas for `process`, in place of an earlier one, whose events end; `Refused` if another host took the title.
pub fn bind(process: &Process) -> Result<Canvas> {
    let (events, received) = mpsc::unbounded();
    let serial = window::bind(process, events)?;
    Ok(Canvas { layers: Box::new(Handle { pid: process.pid, serial }), events: received.boxed() })
}

struct Handle {
    pid: u32,
    serial: u64,
}

impl Handle {
    fn edit(&self, edit: impl FnOnce(&mut Bound)) {
        let mut state = STATE.lock();
        let Some(bound) = state.canvases.get_mut(&self.pid).filter(|bound| bound.serial == self.serial) else { return };
        edit(bound);
        wake(&mut state);
    }
}

impl Layers for Handle {
    fn show(&self, layer: u32, rect: Rect, frame: Texture) {
        self.edit(|bound| bound.want(layer, Some((rect, frame))));
    }

    fn hide(&self, layer: u32) {
        self.edit(|bound| bound.want(layer, None));
    }

    fn interact(&self, layer: u32, on: bool) {
        self.edit(|bound| bound.interact(layer, on));
    }

    fn block(&self, on: bool) {
        self.edit(|bound| bound.block = on);
    }

    fn cursor(&self, layer: u32, cursor: Cursor) {
        self.edit(|bound| bound.cursor(layer, cursor));
    }
}

impl Drop for Handle {
    fn drop(&mut self) {
        self.edit(|bound| bound.closing = true);
    }
}

#[cfg(test)]
pub fn linked_to(pid: u32) -> bool {
    STATE.lock().clients.contains_key(&pid)
}
