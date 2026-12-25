//! Whose overlay goes into a game: its source's, or our own, an experiment off by default.

use std::sync::Arc;

use client::Registry;
use model::{Canvas, Failure, FailureKind, Process, Ref};

/// Our own overlay's way into a game; blocking. `Architecture`: a 32-bit game and no DLL for it, nothing went in.
pub type Enter = Arc<dyn Fn(&Process) -> Result<Canvas, Failure> + Send + Sync>;

/// Blocking: off the UI thread.
pub(super) type Way = Box<dyn FnOnce() -> Result<Canvas, Failure> + Send>;

pub(super) struct Backends {
    registry: Arc<Registry>,
    own: Option<Enter>,
    /// Ours, or not, for each game asked about: two overlays never share one, whatever the setting says by then.
    chosen: Vec<(Process, bool)>,
}

impl Backends {
    pub fn new(registry: Arc<Registry>, own: Option<Enter>) -> Self {
        Self { registry, own, chosen: Vec::new() }
    }

    pub fn has_own(&self) -> bool {
        self.own.is_some()
    }

    /// The way into `process`, whose catalog names it `game`. `own`: ours is wanted, for a game not asked about before.
    /// `None`: no overlay draws in it.
    pub fn choose(&mut self, process: &Process, game: Option<Ref>, own: bool) -> Option<Way> {
        let known = self.chosen.iter().find(|(known, _)| known == process).map(|(_, own)| *own);
        let own = known.unwrap_or_else(|| {
            self.chosen.push((process.clone(), own));
            own
        });
        let (registry, process) = (self.registry.clone(), process.clone());
        let source = game.map(|game| {
            let process = process.clone();
            move || registry.enter(&game, &process)
        });
        match self.own.clone().filter(|_| own) {
            Some(own) => Some(Box::new(move || match (own(&process), source) {
                (Err(Failure { kind: FailureKind::Architecture { .. }, .. }), Some(source)) => source(),
                (answer, _) => answer,
            })),
            None => source.map(|source| Box::new(source) as Way),
        }
    }
}

#[cfg(test)]
mod tests {
    use std::sync::atomic::{AtomicU32, Ordering::Relaxed};

    use super::*;

    fn process(pid: u32) -> Process {
        Process { pid, path: "game.exe".into(), created: 1 }
    }

    fn game() -> Option<Ref> {
        Ref::parse("a:g")
    }

    fn backends(kind: FailureKind) -> (Backends, Arc<AtomicU32>) {
        let asked = Arc::new(AtomicU32::new(0));
        let count = asked.clone();
        let own: Enter = Arc::new(move |_| {
            count.fetch_add(1, Relaxed);
            Err(Failure::new(kind))
        });
        (Backends::new(Arc::default(), Some(own)), asked)
    }

    #[test]
    fn a_game_keeps_the_overlay_chosen_for_it_first() {
        let (mut backends, asked) = backends(FailureKind::Refused);
        let mut ours = |pid, wanted| {
            let before = asked.load(Relaxed);
            assert!(backends.choose(&process(pid), game(), wanted).unwrap()().is_err());
            asked.load(Relaxed) > before
        };
        assert!(!ours(1, false));
        assert!(ours(2, true));
        assert!(!ours(1, true), "the source's went in, and another game came between");
        assert!(ours(2, false), "ours went in");
    }

    #[test]
    fn a_32_bit_game_goes_to_its_source_and_a_refusal_does_not() {
        for (kind, then) in
            [(FailureKind::Architecture { needs_x64: true }, FailureKind::Unsupported), (FailureKind::Refused, FailureKind::Refused)]
        {
            let (mut backends, asked) = backends(kind);
            let answer = backends.choose(&process(1), game(), true).unwrap()();
            assert_eq!((asked.load(Relaxed), answer.err().map(|failure| failure.kind)), (1, Some(then)));
        }
    }

    #[test]
    fn a_game_no_catalog_names_has_only_ours() {
        let (mut backends, _) = backends(FailureKind::Refused);
        assert!(backends.choose(&process(1), None, false).is_none());
        assert!(backends.choose(&process(2), None, true).is_some());
    }
}
