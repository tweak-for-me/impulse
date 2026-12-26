//! An object each PC has of its own in the store, named by its device: only that PC writes it, the others read it once it
//! changed. So two PCs never write the same object.

use std::io::ErrorKind;

use blocking::unblock;
use model::{Cloud, Failure, FailureKind, Object};

use super::{
    Report,
    cursor::{Cursor, DEVICE_BYTES},
};
use crate::{map::state::Unread, storage::Stored};

/// One kind of these objects, each `<prefix><device><suffix>`.
pub(super) struct Kind {
    pub prefix: &'static str,
    pub suffix: &'static str,
    /// The most one may weigh: it is bytes another PC wrote.
    pub most: u64,
    /// One of them, for the log.
    pub what: &'static str,
}

/// The objects of a kind that are new since the last round.
pub(super) struct Changed<T> {
    pub opened: Vec<(Object, T)>,
    /// This PC's own is of a newer format: it is not written over.
    pub own_newer: bool,
}

impl Kind {
    pub fn name(&self, device: &str) -> String {
        format!("{}{device}{}", self.prefix, self.suffix)
    }

    pub fn is_name(&self, name: &str) -> bool {
        let device = name.strip_prefix(self.prefix).and_then(|rest| rest.strip_suffix(self.suffix));
        device.is_some_and(|device| device.len() == 2 * DEVICE_BYTES && device.bytes().all(|byte| byte.is_ascii_hexdigit()))
    }

    /// Opens those of `objects` not taken in yet, this PC's own too (an older build's, or a repeated one, may hold what it
    /// lacks). One that `open` refuses is skipped until its bytes or this build change.
    pub async fn changed<T: Send + 'static>(
        &self,
        cloud: &dyn Cloud,
        objects: &[Object],
        cursor: &mut Stored<Cursor>,
        report: &mut Report,
        open: fn(Vec<u8>) -> Result<T, Unread>,
    ) -> Result<Changed<T>, Failure> {
        let own = self.name(&cursor.device);
        let mut changed = Changed { opened: Vec::new(), own_newer: false };
        for object in objects {
            if cursor.merged(object) {
                continue;
            }
            let newer = match cursor.unread(object) {
                Some(newer) => newer,
                None => match self.open(cloud, object, open).await? {
                    Ok(opened) => {
                        changed.opened.push((object.clone(), opened));
                        continue;
                    }
                    Err(unread) => cursor.get_mut().skip(object, &unread, self.what),
                },
            };
            *if newer { &mut report.newer } else { &mut report.damaged } += 1;
            changed.own_newer |= newer && object.name == own;
        }
        Ok(changed)
    }

    /// What `object` holds, read and opened off this thread.
    async fn open<T: Send + 'static>(
        &self,
        cloud: &dyn Cloud,
        object: &Object,
        open: fn(Vec<u8>) -> Result<T, Unread>,
    ) -> Result<Result<T, Unread>, Failure> {
        if object.size > self.most {
            return Ok(Err(Unread::Damaged(format!("{} bytes, past the bound", object.size))));
        }
        let (body, most, what) = (cloud.open(&object.handle).await?, self.most, self.what);
        unblock(move || match disk::bounded(body, most) {
            Ok(bytes) => Ok(open(bytes)),
            Err(e) if e.kind() == ErrorKind::FileTooLarge => Ok(Err(Unread::Damaged("past the bound".to_owned()))),
            // The connection's, not the object's: it is not skipped for it.
            Err(e) => Err(Failure { detail: format!("read {what}: {}", e.kind()), ..Failure::new(FailureKind::Offline) }),
        })
        .await
    }

    /// This PC's among `objects`: one, or more after a write whose answer was lost.
    pub fn own<'a>(&self, objects: &'a [Object], cursor: &Cursor) -> Vec<&'a Object> {
        let name = self.name(&cursor.device);
        objects.iter().filter(|object| object.name == name).collect()
    }

    /// Writes this PC's, over the first of `own`; the bytes it takes in the store.
    pub async fn write(&self, cloud: &dyn Cloud, own: &[&Object], cursor: &mut Stored<Cursor>, bytes: Vec<u8>) -> Result<u64, Failure> {
        let written = cloud.put(&self.name(&cursor.device), bytes, own.first().map(|object| object.handle.as_str())).await?;
        let size = written.size;
        // Not read back as another PC's.
        cursor.get_mut().took(written);
        Ok(size)
    }

    /// Removes all but the first of `own`: what the repeats held was taken in. The bytes freed.
    pub async fn remove_repeats(&self, cloud: &dyn Cloud, own: &[&Object]) -> u64 {
        let mut freed = 0;
        for repeat in own.iter().skip(1) {
            match cloud.delete(&repeat.handle).await {
                Ok(()) => freed += repeat.size,
                Err(e) => log::warn!("a repeated object of the store not removed: {e}"),
            }
        }
        freed
    }
}
