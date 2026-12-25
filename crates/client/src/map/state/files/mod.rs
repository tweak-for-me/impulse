//! The folder of one map's state: who may write it, which map it is, what an older build kept, its delete.

mod erase;
mod gate;
mod ident;
mod legacy;

pub use erase::kept;
pub use gate::{Claim, claim, wait};
pub(super) use ident::Ident;
pub(crate) use ident::last_look;
pub use ident::{Known, known};
pub(super) use legacy::{Parts, take_over};
