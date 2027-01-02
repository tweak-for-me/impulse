//! Cheat tables, run by the user's own Cheat Engine: hidden, driven from here, never shipped with the app.

mod cheat_engine;
mod engine;
mod index;
mod mapping;
mod run;
mod sheet;
mod source;
mod table;
mod texts;

use std::{fmt::Write, path::PathBuf};

pub use engine::sweep;
pub use source::Tables;

fn source() -> model::SourceId {
    model::SourceId::new("tables").expect("a valid source id")
}

/// The user's Cheat Engine runs its tables.
fn engine() -> model::EngineId {
    model::EngineId::new("cheat-engine").expect("a valid engine id")
}

/// A file removed once dropped.
struct Temporary(PathBuf);

impl Drop for Temporary {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.0);
    }
}

/// Logged under `what`, then the user's failure.
fn failed(what: &str, error: anyhow::Error) -> model::Failure {
    log::warn!("{what}: {error:#}");
    error.into()
}

/// 32 hex digits from the system's random source.
fn random() -> String {
    let mut bytes = [0u8; 16];
    getrandom::fill(&mut bytes).expect("the system's random source");
    hex(&bytes)
}

/// Two lowercase hex digits a byte.
fn hex(bytes: &[u8]) -> String {
    let mut out = String::with_capacity(bytes.len() * 2);
    for byte in bytes {
        let _ = write!(out, "{byte:02x}");
    }
    out
}
