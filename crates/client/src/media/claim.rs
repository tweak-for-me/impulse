//! A cold preview, lightbox or batch can ask for the same cache entry at once.

use std::{
    collections::BTreeSet,
    path::{Path, PathBuf},
    time::Duration,
};

use anyhow::{Result, ensure};
use parking_lot::{Condvar, Mutex};

static BUSY: Mutex<BTreeSet<PathBuf>> = Mutex::new(BTreeSet::new());
static RELEASED: Condvar = Condvar::new();

#[must_use]
pub(super) struct Claim<'a>(&'a Path);

impl<'a> Claim<'a> {
    /// Recheck the file after claiming it: the previous writer may have just finished.
    pub(super) fn take(path: &'a Path, timeout: Duration) -> Result<Self> {
        let mut busy = BUSY.lock();
        RELEASED.wait_while_for(&mut busy, |busy| busy.contains(path), timeout);
        ensure!(busy.insert(path.to_owned()), "media still loading");
        Ok(Self(path))
    }
}

impl Drop for Claim<'_> {
    fn drop(&mut self) {
        BUSY.lock().remove(self.0);
        RELEASED.notify_all();
    }
}
