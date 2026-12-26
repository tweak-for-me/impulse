//! What this PC knows of the store between rounds, saved once a round ends. Lost or damaged, the next round reads
//! everything again and writes this PC's maps anew: what merges only adds, so that is safe.

use std::collections::HashMap;

use model::Object;
use serde::{Deserialize, Serialize};

use super::BUILD;
use crate::{
    map::state::Unread,
    storage::{self, Paths, Stored},
};

/// A PC's id, in random bytes: its bundle's name holds it as hex.
pub(super) const DEVICE_BYTES: usize = 4;

#[derive(Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Cursor {
    /// This PC among the user's, made once: its documents are named by it, and only it writes them.
    pub(super) device: String,
    /// Whose store the rest is about: another account starts over.
    account: String,
    /// The bundles as last merged here: handle to checksum.
    pub(super) seen: HashMap<String, String>,
    /// The digest of the maps this PC last wrote.
    pub(super) written: String,
    /// The digest of the hotkeys this PC last wrote.
    pub(super) keys_written: String,
    /// Objects not taken, by handle: they are not fetched again until their bytes or this build change.
    pub(super) skipped: HashMap<String, Skipped>,
    /// The store's files no map names, by handle: since when (ms), as rounds found them.
    pub(super) unnamed: HashMap<String, u64>,
}

#[derive(Clone, Serialize, Deserialize)]
pub(super) struct Skipped {
    pub checksum: String,
    build: String,
    /// Of a newer format, not damaged.
    newer: bool,
}

impl Cursor {
    /// The cursor kept for `account`'s store (blocking, tiny).
    pub fn open(paths: &Paths, account: &str) -> Stored<Self> {
        let mut cursor = Stored::<Self>::load(paths.sync());
        if cursor.device.is_empty() || cursor.account != account {
            cursor.edit(|cursor| {
                let device = match std::mem::take(&mut cursor.device) {
                    kept if kept.is_empty() => storage::random_hex::<DEVICE_BYTES>(),
                    kept => kept,
                };
                *cursor = Self { device, account: account.to_owned(), ..Self::default() };
            });
        }
        cursor
    }

    /// Whether `object` was merged here with these bytes.
    pub(super) fn merged(&self, object: &Object) -> bool {
        self.seen.get(&object.handle) == Some(&object.checksum)
    }

    /// `object` is merged here with these bytes.
    pub(super) fn took(&mut self, object: Object) {
        self.seen.insert(object.handle, object.checksum);
    }

    /// `object` as this build left it unread with these bytes: `Some(true)` of a newer format, `Some(false)` damaged.
    pub(super) fn unread(&self, object: &Object) -> Option<bool> {
        let before = self.skipped.get(&object.handle)?;
        (before.checksum == object.checksum && before.build == BUILD).then_some(before.newer)
    }

    /// Leaves `object` (`what` in the log) unread until its bytes or this build change; whether it is of a newer format.
    pub(super) fn skip(&mut self, object: &Object, unread: &Unread, what: &str) -> bool {
        if let Unread::Damaged(why) = unread {
            log::warn!("{what} not read: {why}");
        }
        let newer = *unread == Unread::Newer;
        self.skipped.insert(object.handle.clone(), Skipped { checksum: object.checksum.clone(), build: BUILD.to_owned(), newer });
        newer
    }
}
