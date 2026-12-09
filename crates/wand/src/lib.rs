//! Everything WeMod/Wand: its API through the browser bridge, the session handed off from Wand,
//! the catalog, trainer metadata and DLLs, Wand's install, and the Tophat host.

mod binary;
mod browser;
mod catalog;
mod install;
mod locale;
mod map;
mod overlay;
mod provider;
mod proxy;
mod run;
mod session;
mod store;
mod texts;
mod tophat;
mod trainer;
mod transport;

use std::sync::{Mutex, MutexGuard, PoisonError};

pub use provider::Wand;

const SOURCE: &str = "wand";

fn source() -> model::SourceId {
    model::SourceId::new(SOURCE).expect("a valid source id")
}

/// An id from a remote answer that reaches a request's path or a file's name.
fn safe_id(id: &str) -> bool {
    !id.is_empty() && id.len() <= 64 && id.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
}

/// The value behind `mutex`, also once a thread panicked while holding it: a run or the bridge goes on.
fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

/// A `null` field reads as its default.
fn or_default<'de, D: serde::Deserializer<'de>, T: serde::Deserialize<'de> + Default>(d: D) -> Result<T, D::Error> {
    Ok(<Option<T> as serde::Deserialize>::deserialize(d)?.unwrap_or_default())
}
