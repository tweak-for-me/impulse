//! A PC's hotkeys in the store: one small object, `keys-<device>.json`, only that PC writes (`bindings::Store::document`).
//! A round reads the others' that changed, merges them, and writes this PC's when it differs from the last written.

use model::{Cloud, Failure, Object};
use sha2::{Digest, Sha256};

use super::{
    Report,
    cursor::Cursor,
    own::{Changed, Kind},
};
use crate::{
    bindings,
    map::state::{self, Unread},
    storage::{Stored, hex},
};

pub(super) const KIND: Kind = Kind { prefix: "keys-", suffix: ".json", most: 4 << 20, what: "hotkeys of the store" };

/// Reads the documents among `objects` that changed since the last round into `merge`, which answers this PC's; writes
/// that unless the store holds it, or this PC's own is of a newer format.
pub(super) async fn round(
    cloud: &dyn Cloud,
    objects: &[Object],
    cursor: &mut Stored<Cursor>,
    merge: &mut impl AsyncFnMut(Vec<Vec<u8>>) -> anyhow::Result<Vec<u8>>,
    report: &mut Report,
) -> Result<(), Failure> {
    let Changed { opened, own_newer } = KIND.changed(cloud, objects, cursor, report, open).await?;
    let (read, documents): (Vec<_>, Vec<_>) = opened.into_iter().unzip();
    let ours = match merge(documents).await {
        Ok(ours) => ours,
        Err(e) => {
            log::warn!("the hotkeys of the store not merged: {e:#}");
            report.failed += 1;
            return Ok(());
        }
    };
    read.into_iter().for_each(|object| cursor.get_mut().took(object));
    if own_newer {
        return Ok(());
    }
    let own = KIND.own(objects, cursor);
    let digest = hex(&Sha256::digest(&ours));
    if own.is_empty() || cursor.keys_written != digest {
        KIND.write(cloud, &own, cursor, ours).await?;
        cursor.get_mut().keys_written = digest;
    }
    KIND.remove_repeats(cloud, &own).await;
    Ok(())
}

/// `document` when it is one `bindings` takes; else why it is not.
fn open(document: Vec<u8>) -> Result<Vec<u8>, Unread> {
    state::readable(&document, bindings::WIRE)?;
    bindings::readable(&document).map_err(|e| Unread::Damaged(format!("not a document: {e}")))?;
    Ok(document)
}
