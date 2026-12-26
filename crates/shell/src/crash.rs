//! GPUI does not catch UI panics. Give all live sessions a chance to clean up before the process ends.

use std::{
    panic,
    sync::{Arc, OnceLock, Weak, mpsc},
    thread::{self, ThreadId},
    time::{Duration, Instant},
};

use gpui_kit::{App, Entity};
use model::Session;
use parking_lot::Mutex;

use crate::run::{RunEvent, Runs};

// The process ends after this at most.
const WAIT: Duration = Duration::from_secs(2);

static UI: OnceLock<ThreadId> = OnceLock::new();
static LIVE: Mutex<Vec<Weak<dyn Session>>> = Mutex::new(Vec::new());

/// On the UI thread, after the journal's hook, which logs the panic first.
pub fn install() {
    if UI.set(thread::current().id()).is_err() {
        return;
    }
    let previous = panic::take_hook();
    panic::set_hook(Box::new(move |info| {
        previous(info);
        // A panic elsewhere may be caught, and Impulse goes on.
        if UI.get() == Some(&thread::current().id()) {
            stop();
        }
    }));
}

pub fn watch(runs: &Entity<Runs>, cx: &mut App) {
    cx.subscribe(runs, |runs, event: &RunEvent, cx| {
        if event.changes_state() {
            follow(runs.read(cx).live_slots().map(|slot| &slot.run.session));
        }
    })
    .detach();
}

fn follow<'a>(sessions: impl IntoIterator<Item = &'a Arc<dyn Session>>) {
    let mut live = LIVE.lock();
    // One still stopping is live no more, but its mods may be on until its last holder lets it go.
    live.retain(|session| session.strong_count() > 0);
    for session in sessions.into_iter().map(Arc::downgrade) {
        if !live.iter().any(|kept| kept.ptr_eq(&session)) {
            live.push(session);
        }
    }
}

fn stop() {
    // A panic can hold a lock the UI or one of the sessions needs.
    let Some(sessions) = LIVE.try_lock().map(|live| live.clone()) else { return };
    let deadline = Instant::now() + WAIT;
    let (done, stopped) = mpsc::channel();
    for session in sessions.iter().filter_map(Weak::upgrade) {
        let done = done.clone();
        if let Err(e) = thread::Builder::new().spawn(move || done.send(futures::executor::block_on(session.stop()))) {
            log::warn!("cannot start trainer cleanup: {e}");
        }
    }
    drop(done);
    loop {
        match stopped.recv_timeout(deadline.saturating_duration_since(Instant::now())) {
            Ok(Ok(())) => log::info!("trainer stopped"),
            Ok(Err(e)) => log::warn!("stopping the trainer: {e:#}"),
            Err(mpsc::RecvTimeoutError::Disconnected) => break,
            Err(mpsc::RecvTimeoutError::Timeout) => {
                log::warn!("trainer cleanup did not finish in time");
                break;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use std::sync::atomic::{AtomicBool, Ordering};

    use model::Failure;

    type Result<T> = std::result::Result<T, Failure>;
    use futures::{FutureExt, future::BoxFuture};

    use super::*;

    #[derive(Default)]
    struct Fake {
        stopped: AtomicBool,
        waiting: Option<Mutex<mpsc::Receiver<()>>>,
        signal: Option<mpsc::Sender<()>>,
    }

    impl Session for Fake {
        fn set<'a>(&'a self, _: &'a str, _: f64) -> BoxFuture<'a, Result<()>> {
            async { Ok(()) }.boxed()
        }

        fn stop(&self) -> BoxFuture<'_, Result<()>> {
            if let Some(waiting) = &self.waiting {
                waiting.lock().recv_timeout(WAIT).unwrap();
            }
            if let Some(signal) = &self.signal {
                signal.send(()).unwrap();
            }
            self.stopped.store(true, Ordering::SeqCst);
            async { Ok(()) }.boxed()
        }

        fn position(&self) -> BoxFuture<'_, Result<[f64; 3]>> {
            async { Ok([0.; 3]) }.boxed()
        }

        fn teleport(&self, _: [f64; 3], _: &(dyn Fn() -> bool + Sync)) -> BoxFuture<'_, Result<()>> {
            async { Ok(()) }.boxed()
        }
    }

    #[test]
    fn only_a_ui_panic_stops_every_trainer_a_stopping_one_too_even_when_the_first_waits_on_the_second() {
        install();
        let (signal, waiting) = mpsc::channel();
        let fake = Arc::new(Fake { waiting: Some(Mutex::new(waiting)), ..Fake::default() });
        let session: Arc<dyn Session> = fake.clone();
        let other = Arc::new(Fake { signal: Some(signal), ..Fake::default() });
        let sibling: Arc<dyn Session> = other.clone();
        let gone: Arc<dyn Session> = Arc::new(Fake::default());
        follow([&session, &sibling, &gone]);
        drop(gone);
        follow([&sibling]);
        assert_eq!(LIVE.lock().len(), 2);
        thread::spawn(|| panic::catch_unwind(|| panic!("caught elsewhere"))).join().unwrap().unwrap_err();
        assert!(!fake.stopped.load(Ordering::SeqCst));
        panic::catch_unwind(|| panic!("on the UI thread")).unwrap_err();
        assert!(fake.stopped.load(Ordering::SeqCst));
        assert!(other.stopped.load(Ordering::SeqCst));
    }
}
