//! Autofind rules decide only for the eligible visits in one batch.

use futures::future::BoxFuture;
use serde::{Deserialize, Serialize};

pub const MAX_BATCH: usize = 128;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Observation {
    /// Stable layer ids, when present.
    pub category: Option<String>,
    pub group: Option<String>,
    pub metres: f64,
    pub exact: bool,
    /// The user's radius in metres and time continuously inside it.
    pub within: u8,
    pub elapsed_ms: u64,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Verdict {
    Native,
    Find,
    Skip,
    /// Find after this long continuously inside the given radius (at most the user's).
    When {
        within: f64,
        dwell_ms: u32,
    },
}

pub trait Rule: Send + Sync {
    fn current(&self) -> bool;

    /// Nonblocking, one verdict per observation in order. No worker or failed call: `None`, never queue.
    fn decide(&self, locale: crate::Locale, observations: Vec<Observation>) -> BoxFuture<'static, Option<Vec<Verdict>>>;
}
