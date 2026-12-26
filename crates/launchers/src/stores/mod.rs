//! One module per launcher: the installs it records, the start of its games, a game's page in it.

pub(crate) mod amazon;
pub(crate) mod ea;
pub(crate) mod epic;
pub(crate) mod gog;
pub(crate) mod rockstar;
pub(crate) mod standalone;
pub(crate) mod steam;
pub(crate) mod ubisoft;
pub(crate) mod xbox;

use std::path::PathBuf;

use model::{Install, Origin, StoreId};

/// A store as the app shows it; each module declares its own (`STORE`).
#[derive(Debug, PartialEq)]
pub struct Store {
    /// What its ids start with.
    pub(crate) prefix: &'static str,
    pub name: &'static str,
    /// Its mark's asset path (`store_icon`).
    pub icon: &'static str,
    pub(crate) mark: &'static [u8],
}

/// Marks are Simple Icons' (CC0); GOG's is its letter alone, as the whole one blurs in a menu row.
macro_rules! store {
    ($prefix:literal, $name:literal) => {
        $crate::stores::Store {
            prefix: $prefix,
            name: $name,
            icon: concat!("stores/", $prefix, ".svg"),
            mark: include_bytes!(concat!(env!("CARGO_MANIFEST_DIR"), "/assets/", $prefix, ".svg")),
        }
    };
}
pub(crate) use store;

const ITCH: Store = store!("itch", "ITCH");
pub(crate) const BATTLENET: Store = store!("battlenet", "BATTLENET");

/// In the order they are listed.
pub(crate) static STORES: [&Store; 10] = [
    &steam::STORE,
    &epic::STORE,
    &gog::STORE,
    &xbox::STORE,
    &ubisoft::STORE,
    &ea::STORE,
    &rockstar::STORE,
    &BATTLENET,
    &amazon::STORE,
    &ITCH,
];

impl Store {
    /// The one whose ids start with `prefix`, when we know it.
    pub fn of(prefix: &str) -> Option<&'static Self> {
        STORES.into_iter().find(|store| store.prefix.eq_ignore_ascii_case(prefix))
    }
}

/// A store id's prefix as the app prints it.
pub fn store_name(prefix: &str) -> String {
    Store::of(prefix).map_or_else(|| prefix.to_uppercase(), |store| store.name.into())
}

/// The mark behind a `Store::icon`.
pub fn store_icon(path: &str) -> Option<&'static [u8]> {
    STORES.iter().find(|store| store.icon == path).map(|store| store.mark)
}

/// A launcher's install of `id` at `location`, a game until told otherwise; `None` for an id with no store.
pub(crate) fn found(id: &str, location: PathBuf) -> Option<Install> {
    Some(Install::new(Origin::Launcher(StoreId::parse(id)?), location))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stores_print_by_the_name_users_know() {
        assert_eq!(["uwp", "origin", "UPLAY", "gog", "standalone"].map(store_name), ["XBOX", "EA", "UBISOFT", "GOG", "STANDALONE"]);
    }

    #[test]
    fn each_mark_is_found_by_its_path() {
        assert!(STORES.iter().all(|store| store_icon(store.icon).is_some_and(|mark| mark.starts_with(b"<svg"))));
        assert_eq!(store_icon("stores/none.svg"), None);
    }
}
