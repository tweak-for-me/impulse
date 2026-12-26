//! Hotkeys, ported from Easymic's `Core/Hotkeys` without its input router: matching, capture and the
//! keyboard and mouse hook, for every hotkey of the app. A trigger is a `model::Trigger`: a chord or a key.

mod capture;
mod hook;
mod keys;
mod lag;
mod matcher;
mod mouse;
mod system;

pub use capture::{Capture, Outcome, Step};
pub use hook::{Hook, caps_lock, foreground_pid};
pub use keys::Stroke;
pub use matcher::{Binding, Matcher};
pub use system::is_system_key;
