//! What a call may spend, by what waits on it.

use std::{
    sync::{Arc, Weak},
    time::{Duration, Instant},
};

use model::extensions::{Lifetime, Told};

#[derive(Clone)]
pub struct Deadline {
    pub at: Instant,
    owner: Option<(Weak<()>, Arc<Lifetime>)>,
}

impl Deadline {
    pub fn until(at: Instant, caller: &Arc<()>, life: Arc<Lifetime>) -> Self {
        Self { at, owner: Some((Arc::downgrade(caller), life)) }
    }

    /// Tells whoever watches the plugin.
    pub fn tell(&self, told: Told) {
        if let Some((_, life)) = &self.owner {
            life.tell(told);
        }
    }

    pub fn cancelled(&self) -> bool {
        self.owner.as_ref().is_some_and(|(caller, life)| caller.strong_count() == 0 || !life.live())
    }
}

impl From<Instant> for Deadline {
    fn from(at: Instant) -> Self {
        Self { at, owner: None }
    }
}

/// The largest reply, and the largest body a request brings back.
pub const ANSWER: usize = 16 << 20;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Budget {
    /// A decision the app makes itself when none comes in time.
    Rule,
    /// A press or a view the user waits on.
    Interactive,
    /// An answer the guest fetches: a source's, a search's, or the work a screen asked for.
    Source,
    Maps,
    /// Scheduled work no one waits on.
    Background,
}

/// What a call may ask of the host besides computing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Reach {
    Nothing,
    /// The plugin's own files and storage.
    Own,
    Network,
}

pub struct Limits {
    pub fuel: u64,
    /// The largest reply, and the largest body the service gives back.
    pub answer: usize,
    /// Time of its own after which a missed deadline is the guest's fault.
    pub share: Duration,
    pub reach: Reach,
}

/// wasmi charges each turn of the interpreter's loop for all its branches: a script's step takes 1/500 of a module's time.
const SCRIPT: u64 = 500;

impl Limits {
    pub fn script(self) -> Self {
        Self { fuel: self.fuel * SCRIPT, ..self }
    }
}

impl Budget {
    pub fn limits(self) -> Limits {
        match self {
            Self::Rule => Limits { fuel: 100_000_000, answer: 64 << 10, share: Duration::from_millis(60), reach: Reach::Nothing },
            Self::Interactive => Limits { fuel: 1_000_000_000, answer: 4 << 20, share: Duration::from_secs(1), reach: Reach::Own },
            // About 8 times what parsing a 1.4 MB map takes.
            Self::Maps | Self::Source | Self::Background => {
                Limits { fuel: 2_000_000_000, answer: ANSWER, share: Duration::from_secs(10), reach: Reach::Network }
            }
        }
    }
}
