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

use std::time::{Duration, SystemTime, UNIX_EPOCH};

pub use provider::Wand;

const SOURCE: &str = "wand";

fn source() -> model::SourceId {
    model::SourceId::new(SOURCE).expect("a valid source id")
}

/// Wand's own runtime runs its trainers.
const ENGINE: &str = "wand";

fn engine() -> model::EngineId {
    model::EngineId::new(ENGINE).expect("a valid engine id")
}

/// How long after 1970 it is now.
fn now() -> Duration {
    SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default()
}

/// An id from a remote answer that reaches a request's path or a file's name.
fn safe_id(id: &str) -> bool {
    !id.is_empty() && id.len() <= 64 && id.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
}

/// A `null` field reads as its default.
fn or_default<'de, D: serde::Deserializer<'de>, T: serde::Deserialize<'de> + Default>(d: D) -> Result<T, D::Error> {
    Ok(<Option<T> as serde::Deserialize>::deserialize(d)?.unwrap_or_default())
}
