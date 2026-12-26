//! Our releases: what a feed of them offers and a download checked against its digest; for Impulse itself also the swap
//! of the running executable and the sections of `CHANGELOG.md`. No GPUI: blocking calls, run off the UI thread.

mod changelog;
mod feed;
mod install;

pub use semver::Version;

pub use changelog::{Section, base, sections};
pub use feed::{Channel, Check, Fetched, File, Limited, Listed, Release, ask, check, newer};
pub use install::{cleanup, download, restart, restart_elevated, restarted, swap};

pub fn current() -> Version {
    Version::parse(env!("CARGO_PKG_VERSION")).expect("the workspace version is semver")
}
