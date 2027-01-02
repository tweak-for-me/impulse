//! The app's logic without GPUI: the sources' registry, the library, a trainer's sheet, runs, hotkey choices, map
//! state, the remote panel's protocol and devices, and the files that keep them. `shell`'s model entities hold these
//! and run their async work.

pub mod api;
pub mod bindings;
pub mod camera;
pub mod engines;
pub mod library;
pub mod locales;
pub mod looks;
pub mod map;
pub mod media;
pub mod plugins;
pub mod profile;
mod registry;
pub mod remote;
pub mod run;
pub mod search;
pub mod storage;
pub mod sync;
pub mod trainer;

pub use agent::wine;
pub use registry::{Change, Registry, discovery};

pub enum Load<T> {
    Pending,
    Ready(T),
    Failed(model::Failure),
}

impl<T> Load<T> {
    /// The value once it is there.
    pub fn ready(&self) -> Option<&T> {
        match self {
            Self::Ready(value) => Some(value),
            Self::Pending | Self::Failed(_) => None,
        }
    }

    pub(crate) fn ready_mut(&mut self) -> Option<&mut T> {
        match self {
            Self::Ready(value) => Some(value),
            Self::Pending | Self::Failed(_) => None,
        }
    }
}
