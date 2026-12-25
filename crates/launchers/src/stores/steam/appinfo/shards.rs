//! Since 0x2a Steam indexes each shard separately, with a shared key table before its app data.

use std::{
    collections::{HashMap, HashSet},
    path::Path,
};

use super::{Node, decode, keys, take};

const MAGIC: u32 = 0x0756_442a;
const MAX_SHARD: u64 = 64 << 20;

// Steam uses the low byte of MurmurHash3's fmix32.
fn shard(app: u32) -> u8 {
    let h = (app ^ (app >> 16)).wrapping_mul(0x85eb_ca6b);
    let h = (h ^ (h >> 13)).wrapping_mul(0xc2b2_ae35);
    (h ^ (h >> 16)) as u8
}

pub(super) fn read(dir: &Path, apps: &HashSet<u32>, found: &mut HashMap<u32, Node>) {
    if !dir.is_dir() {
        return;
    }
    let mut seen = [false; 256];
    for slot in apps.iter().copied().map(shard) {
        if std::mem::replace(&mut seen[slot as usize], true) {
            continue;
        }
        if let Ok(bytes) = disk::bounded_file(&dir.join(format!("appinfo_{slot:02x}.vdf")), MAX_SHARD) {
            parse(&bytes, slot, apps, found);
        }
    }
}

fn word(bytes: &mut &[u8]) -> Option<u32> {
    Some(u32::from_le_bytes(take(bytes)?))
}

fn parse(mut bytes: &[u8], slot: u8, apps: &HashSet<u32>, found: &mut HashMap<u32, Node>) -> Option<()> {
    let mut header = bytes.split_off(..44)?;
    let (magic, _universe, index, slots) = (word(&mut header)?, word(&mut header)?, word(&mut header)?, word(&mut header)?);
    if magic != MAGIC || index != u32::from(slot) || slots != 256 {
        return None;
    }
    let count = word(&mut header)?;
    let mut index = bytes.split_off(..word(&mut header)? as usize)?;
    let names = word(&mut header)?;
    let table = bytes.split_off(..word(&mut header)? as usize)?;
    if bytes.len() != word(&mut header)? as usize || names > 1 << 20 {
        return None;
    }
    let strings = keys(table, names)?;
    for _ in 0..count {
        let (id, offset, size, summary) = (word(&mut index)?, word(&mut index)?, word(&mut index)?, word(&mut index)?);
        // The summary varies with the app's additional content and country overrides.
        index = index.get(summary as usize..)?;
        if !apps.contains(&id) || shard(id) != slot {
            continue;
        }
        let entry = bytes.get(offset as usize..).and_then(|rest| rest.get(..size as usize));
        // Each binary KeyValues entry starts after its 20-byte digest.
        if let Some(node) = entry.and_then(|entry| entry.get(20..)).and_then(|data| decode(data, Some(&strings))) {
            found.insert(id, node);
        }
    }
    Some(())
}

#[cfg(test)]
mod tests {
    use std::fs;

    use super::*;
    use crate::stores::steam::appinfo::{
        describe,
        tests::{cache, tree},
    };
    use model::AppKind;

    fn fixture(second: Option<&str>) -> Vec<u8> {
        let mut index = Vec::new();
        let mut data = Vec::new();
        let keys = b"appinfo\0common\0type\0";
        for (app, summary, kind) in [(730, 68, Some("Game")), (1203620, 64, second)] {
            let offset = data.len() as u32;
            data.extend([0; 20]);
            if let Some(kind) = kind {
                data.extend(b"\0\0\0\0\0\0\x01\0\0\0\x01\x02\0\0\0");
                data.extend(kind.as_bytes());
                data.extend([0, 8, 8]);
            }
            data.push(8);
            index.extend([app, offset, data.len() as u32 - offset, summary].map(u32::to_le_bytes).concat());
            index.resize(index.len() + summary as usize, 0);
        }
        let header = [MAGIC, 1, 0x2e, 256, 2, index.len() as u32, 3, keys.len() as u32, data.len() as u32, 0, 0];
        [header.map(u32::to_le_bytes).concat(), index, keys.to_vec(), data].concat()
    }

    #[test]
    fn shared_shards_win_and_the_old_cache_fills_gaps() {
        let temp = tempfile::tempdir().unwrap();
        let steam = temp.path();
        cache(steam, vec![(1203620, tree(vec![])), (42, tree(vec![]))]);
        let dir = steam.join(r"appcache\appinfo");
        fs::create_dir_all(&dir).unwrap();
        fs::write(dir.join("appinfo_2e.vdf"), fixture(Some("Tool"))).unwrap();
        let apps = HashSet::from([730, 1203620, 42]);
        let found = describe(steam, &apps);
        assert_eq!(found.len(), 3);
        assert_eq!(found[&1203620].kind, AppKind::Extra);

        fs::write(dir.join("appinfo_2e.vdf"), fixture(None)).unwrap();
        assert_eq!(describe(steam, &apps)[&1203620].kind, AppKind::Game, "empty data does not mask a legacy record");
    }

    #[test]
    fn a_bad_offset_does_not_hide_the_next_app_and_a_truncated_shard_is_ignored() {
        let mut bytes = fixture(Some("Tool"));
        bytes[48..52].copy_from_slice(&u32::MAX.to_le_bytes());
        let apps = HashSet::from([730, 1203620]);
        let mut found = HashMap::new();
        parse(&bytes, 0x2e, &apps, &mut found).unwrap();
        assert_eq!(found.keys().copied().collect::<Vec<_>>(), [1203620]);
        for end in 0..bytes.len() {
            assert!(parse(&bytes[..end], 0x2e, &apps, &mut HashMap::new()).is_none());
        }
    }
}
