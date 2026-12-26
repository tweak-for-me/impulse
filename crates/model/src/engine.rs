//! What runs trainers, as the user turns it on or off: apart from the providers that bring them.

use crate::{EngineId, SourceId, Text};

/// Inert: a slot of `client::engines` builds what it names only while it is on.
#[derive(Clone, Debug)]
pub struct Engine {
    pub id: EngineId,
    /// The source its capabilities register as.
    pub source: SourceId,
    /// Its texts are the app's (`SourceId::app()`): they show while its source is off and its domain gone.
    pub name: Text,
    /// Whose program is behind it: its tab in Settings.
    pub provider: Text,
    /// Its short name, on a game's badge.
    pub tag: Text,
    /// What it gives and what it needs, in a line.
    pub hint: Text,
    /// What it gives, for a choice between engines.
    pub about: Text,
    /// What it needs, a line each.
    pub needs: Vec<Text>,
}
