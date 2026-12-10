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

pub use source::Tables;

const SOURCE: &str = "tables";

fn source() -> model::SourceId {
    model::SourceId::new(SOURCE).expect("a valid source id")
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
    bytes.iter().map(|byte| format!("{byte:02x}")).collect()
}
