//! A PC's maps in the store: one object, `maps-<device>.jsonl.gz`, only that PC writes, so one request reads or writes
//! them all. Gzipped lines: a head with the format, then each map's document (compact JSON holds no newline).

use std::io::Write;

use flate2::{Compression, read::GzDecoder, write::GzEncoder};
use model::Ref;
use sha2::{Digest, Sha256};

use super::own::Kind;
use crate::{
    map::state::{Replica, Unread, readable},
    storage::hex,
};

/// The bundle's format; a newer one is left as it is: never merged, never written over.
const VERSION: u32 = 1;
/// The most a bundle may weigh, packed or not.
pub(super) const MAX_BUNDLE: u64 = 32 << 20;
pub(super) const KIND: Kind = Kind { prefix: "maps-", suffix: ".jsonl.gz", most: MAX_BUNDLE, what: "a bundle of the store" };

/// What a bundle holds: each map's document, checked, and how many were not.
pub(super) struct Opened {
    pub maps: Vec<(Ref, Vec<u8>)>,
    pub damaged: usize,
}

/// Unpacks and checks a bundle. Blocking.
pub(super) fn open(packed: Vec<u8>) -> Result<Opened, Unread> {
    let bytes =
        disk::bounded(GzDecoder::new(packed.as_slice()), MAX_BUNDLE).map_err(|e| Unread::Damaged(format!("unpack: {}", e.kind())))?;
    let mut lines = bytes.split(|byte| *byte == b'\n');
    readable(lines.next().unwrap_or_default(), VERSION)?;
    let mut opened = Opened { maps: Vec::new(), damaged: 0 };
    for line in lines.filter(|line| !line.is_empty()) {
        match Replica::parse(line) {
            Ok(replica) => opened.maps.extend(replica.map().map(|id| (id, line.to_vec()))),
            Err(Unread::Newer) => return Err(Unread::Newer),
            Err(damaged) => {
                log::warn!("a map of the store not read: {damaged}");
                opened.damaged += 1;
            }
        }
    }
    Ok(opened)
}

/// This PC's maps (each its document's bytes) packed, with the digest of what they say; none when that is `last`, an
/// error when a reader would refuse them. Blocking.
pub(super) fn pack(maps: &[Vec<u8>], last: Option<&str>) -> Result<Option<(String, Vec<u8>)>, String> {
    let mut bytes = format!(r#"{{"v":{VERSION}}}"#).into_bytes();
    for map in maps {
        bytes.push(b'\n');
        bytes.extend_from_slice(map);
    }
    let digest = hex(&Sha256::digest(&bytes));
    if last == Some(digest.as_str()) {
        return Ok(None);
    }
    // Packed JSON is smaller still: the bound holds for both.
    if bytes.len() as u64 > MAX_BUNDLE {
        return Err(format!("{} bytes, past the bound", bytes.len()));
    }
    let mut packer = GzEncoder::new(Vec::new(), Compression::default());
    // Into memory: it does not fail.
    let _ = packer.write_all(&bytes);
    Ok(Some((digest, packer.finish().unwrap_or_default())))
}
