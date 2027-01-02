//! What the app keeps and works out about a map: the user's state of it, the packs shared over it, the player's heading.

pub mod autofind;
mod content;
pub mod geometry;
pub mod heading;
pub mod listing;
pub mod media;
pub mod nearby;
pub mod note;
pub mod own;
pub mod pack;
mod place;
pub mod player;
pub mod route;
pub mod screen;
pub mod state;
pub mod unused;
pub mod world;

pub use content::Content;
pub(crate) use place::PinRef;
pub use place::{Destination, Located, Pinned, Place, ProgressTally, plane};
