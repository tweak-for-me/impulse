//! Ubisoft Connect's art for an installed game, from its local product cache (Playnite's `Uplay.GetLocalProductCache`).

use std::{
    collections::{HashMap, hash_map::Entry},
    env, iter,
    path::{Path, PathBuf},
    str,
};

use anyhow::{Context, Result};
use model::{Art, Image};
use ring::aead::{AES_256_GCM, Aad, LessSafeKey, Nonce, UnboundKey};
use serde::Deserialize;

const LAUNCHER: &str = "Ubisoft Game Launcher";
const CACHE: &str = r"cache\configuration\configurations";
const ASSETS: &str = "https://ubistatic3-a.akamaihd.net/orbit/uplay_launcher_3_0/assets/";
const MAX_FILE: u64 = 64 << 20;
const MAX_KEY: u64 = 4 << 10;
const MAX_ASSET: usize = 200;

/// The art of each of `ids` (Ubisoft's product ids) the launcher's cache describes (blocking). Empty when the cache is
/// missing, too large or unreadable.
pub fn read(ids: &[u32]) -> HashMap<u32, Art> {
    let Some(dir) = env::var_os("LOCALAPPDATA").map(|dir| PathBuf::from(dir).join(LAUNCHER)) else {
        return HashMap::new();
    };
    cache(&dir).map(|bytes| parse(&bytes, ids)).unwrap_or_default()
}

/// The product cache in the launcher's folder `dir`: encrypted (`.vdat`) since the 2026-10 client, which deletes the
/// plain file; a plain one is read only without a `.vdat`, as one beside it is stale.
fn cache(dir: &Path) -> Option<Vec<u8>> {
    let plain = dir.join(CACHE);
    let encrypted = plain.with_extension("vdat");
    if encrypted.try_exists().is_ok_and(|found| !found) {
        return disk::bounded_file(&plain, MAX_FILE).ok();
    }
    let opened = disk::bounded_file(&encrypted, MAX_FILE).context("unreadable").and_then(|vdat| decrypt(&vdat, &dir.join("store")));
    opened.inspect_err(|e| log::debug!("Ubisoft's product cache not read: {e:#}")).ok()
}

/// A `.vdat`'s plaintext: its envelope (field 1) holds a header (1) and the AES-256-GCM ciphertext (2); the header's
/// key (2) names the key's file in `store` (2), the nonce (3) and the tag (4). The key is DPAPI's, the user's.
fn decrypt(vdat: &[u8], store: &Path) -> Result<Vec<u8>> {
    let envelope = bytes(vdat, 1).context("no envelope")?;
    let key = bytes(bytes(envelope, 1).context("no header")?, 2).context("no key")?;
    // It becomes a file name.
    let id = bytes(key, 2).filter(|id| id.len() == 32 && id.iter().all(u8::is_ascii_alphanumeric)).context("bad key id")?;
    let nonce = bytes(key, 3).and_then(|nonce| Nonce::try_assume_unique_for_key(nonce).ok()).context("bad nonce")?;
    let tag = bytes(key, 4).filter(|tag| tag.len() == AES_256_GCM.tag_len()).context("bad tag")?;
    let file = store.join(format!("{}.bin", str::from_utf8(id)?));
    let secret = disk::bounded_file(&file, MAX_KEY).ok().and_then(|sealed| disk::unprotect(&sealed)).context("key not opened")?;
    let secret = UnboundKey::new(&AES_256_GCM, &secret).ok().context("not an AES-256 key")?;
    let mut data = [bytes(envelope, 2).context("no ciphertext")?, tag].concat();
    let len = LessSafeKey::new(secret).open_in_place(nonce, Aad::empty(), &mut data).ok().context("not authentic")?.len();
    data.truncate(len);
    Ok(data)
}

/// The first field `number` of `message` holding bytes, read up to the first malformed byte.
fn bytes(message: &[u8], number: u64) -> Option<&[u8]> {
    let mut fields = Reader(message);
    iter::from_fn(|| fields.field()).find_map(|field| match field {
        (found, Field::Bytes(value)) if found == number => Some(value),
        _ => None,
    })
}

/// The art of each of `ids` the cache `bytes` describe: the top level's field 1 is a product. Reading stops at the
/// first malformed byte; a damaged product has none.
fn parse(bytes: &[u8], ids: &[u32]) -> HashMap<u32, Art> {
    let mut art = HashMap::new();
    let mut top = Reader(bytes);
    while let Some(field) = top.field() {
        let (1, Field::Bytes(message)) = field else { continue };
        let Some((id, yaml)) = product(message).filter(|(id, _)| ids.contains(id)) else { continue };
        if let Entry::Vacant(slot) = art.entry(id)
            && let Some(found) = product_art(yaml)
        {
            slot.insert(found);
        }
    }
    art
}

/// A product's id (field 1) and YAML (field 3); `None` when either is missing or a field is cut short.
fn product(message: &[u8]) -> Option<(u32, &str)> {
    let (mut id, mut yaml) = (None, None);
    let mut fields = Reader(message);
    while !fields.0.is_empty() {
        match fields.field()? {
            (1, Field::Varint(value)) => id = u32::try_from(value).ok(),
            (3, Field::Bytes(text)) => yaml = std::str::from_utf8(text).ok(),
            _ => {}
        }
    }
    id.zip(yaml)
}

#[derive(Deserialize, Default)]
#[serde(default)]
struct Product {
    root: Root,
    localizations: Localizations,
}

#[derive(Deserialize, Default)]
#[serde(default)]
struct Root {
    thumb_image: Option<String>,
    background_image: Option<String>,
    icon_image: Option<String>,
}

#[derive(Deserialize, Default)]
#[serde(default)]
struct Localizations {
    default: HashMap<String, String>,
}

fn product_art(yaml: &str) -> Option<Art> {
    let product: Product = serde_saphyr::from_str(yaml).ok()?;
    let image = |name: &Option<String>| {
        let name = name.as_deref()?;
        // A name may be a key of the default language's strings.
        let name = product.localizations.default.get(name).map_or(name, String::as_str);
        Some(Image::Url(format!("{ASSETS}{}", asset_name(name)?)))
    };
    let root = &product.root;
    Some(Art { cover: image(&root.thumb_image), hero: image(&root.background_image), icon: image(&root.icon_image) })
}

/// A plain file name: safe to join to the assets URL.
fn asset_name(name: &str) -> Option<&str> {
    let plain = |b: u8| b.is_ascii_alphanumeric() || b".-_".contains(&b);
    (!name.is_empty() && name.len() <= MAX_ASSET && name.bytes().all(plain) && !name.contains("..")).then_some(name)
}

enum Field<'a> {
    Varint(u64),
    Bytes(&'a [u8]),
    /// A fixed-size value, skipped.
    Other,
}

/// A protobuf message's fields, read in place: every length is checked against what remains.
struct Reader<'a>(&'a [u8]);

impl<'a> Reader<'a> {
    /// The next field's number and value; `None` at the end or at the first malformed byte.
    fn field(&mut self) -> Option<(u64, Field<'a>)> {
        if self.0.is_empty() {
            return None;
        }
        let key = self.varint().filter(|key| key >> 3 != 0)?;
        let value = match key & 7 {
            0 => Field::Varint(self.varint()?),
            1 => self.take(8).map(|_| Field::Other)?,
            2 => {
                let len = usize::try_from(self.varint()?).ok()?;
                Field::Bytes(self.take(len)?)
            }
            5 => self.take(4).map(|_| Field::Other)?,
            _ => return None,
        };
        Some((key >> 3, value))
    }

    fn varint(&mut self) -> Option<u64> {
        let mut value = 0u64;
        for shift in (0..64).step_by(7) {
            let (&byte, rest) = self.0.split_first()?;
            self.0 = rest;
            // The tenth byte holds bit 63 only.
            if shift == 63 && byte > 1 {
                return None;
            }
            value |= u64::from(byte & 0x7f) << shift;
            if byte & 0x80 == 0 {
                return Some(value);
            }
        }
        None
    }

    fn take(&mut self, len: usize) -> Option<&'a [u8]> {
        let (head, rest) = self.0.split_at_checked(len)?;
        self.0 = rest;
        Some(head)
    }
}

#[cfg(test)]
mod tests {
    use std::fs;

    use super::*;

    fn varint(mut value: u64) -> Vec<u8> {
        let mut out = Vec::new();
        loop {
            let byte = (value & 0x7f) as u8;
            value >>= 7;
            if value == 0 {
                out.push(byte);
                return out;
            }
            out.push(byte | 0x80);
        }
    }

    fn bytes_field(number: u64, data: &[u8]) -> Vec<u8> {
        [varint(number << 3 | 2), varint(data.len() as u64), data.to_vec()].concat()
    }

    fn record(uplay_id: u64, yaml: &str) -> Vec<u8> {
        let message = [
            [varint(1 << 3), varint(uplay_id)].concat(),
            [varint(2 << 3), varint(7)].concat(),
            bytes_field(3, yaml.as_bytes()),
            // Fixed-size fields and an unknown one, to be skipped.
            [varint(4 << 3 | 1), vec![0; 8]].concat(),
            [varint(5 << 3 | 5), vec![0; 4]].concat(),
            bytes_field(9, b"x"),
        ]
        .concat();
        bytes_field(1, &message)
    }

    const YAML: &str = "root:\n  thumb_image: cover.jpg\n  background_image: BG_KEY\n  icon_image: icon-1.png\nlocalizations:\n  default:\n    BG_KEY: hero_2.jpg\n";

    #[test]
    fn the_art_of_an_installed_product_is_read_and_a_localized_name_is_replaced() {
        let file = [record(11, YAML), record(22, YAML)].concat();
        let art = parse(&file, &[11]);
        assert_eq!(art.len(), 1);
        let url = |name: &str| Some(Image::Url(format!("{ASSETS}{name}")));
        assert_eq!(art[&11], Art { cover: url("cover.jpg"), hero: url("hero_2.jpg"), icon: url("icon-1.png") });
    }

    #[test]
    fn a_bad_asset_name_leaves_only_that_picture_without_art() {
        let yaml = "root:\n  thumb_image: ../x.jpg\n  background_image: a/b.jpg\n  icon_image: ok.png\n";
        let art = parse(&record(5, yaml), &[5]);
        assert_eq!((art[&5].cover.clone(), art[&5].hero.clone()), (None, None));
        assert_eq!(art[&5].icon, Some(Image::Url(format!("{ASSETS}ok.png"))));
        for bad in ["", "a b", "a..b", "é.png", "x?y", &"a".repeat(MAX_ASSET + 1)] {
            assert_eq!(asset_name(bad), None, "{bad}");
        }
        assert_eq!(asset_name(&"a".repeat(MAX_ASSET)).map(str::len), Some(MAX_ASSET));
    }

    #[test]
    fn a_truncated_or_damaged_file_gives_what_came_before_and_never_panics() {
        let file = [record(11, YAML), record(22, YAML)].concat();
        let first = record(11, YAML).len();
        for cut in 0..file.len() {
            let art = parse(&file[..cut], &[11, 22]);
            assert_eq!(art.contains_key(&11), cut >= first, "{cut}");
            assert!(!art.contains_key(&22) || cut == file.len());
        }
        // A length far beyond the buffer, and a varint that never ends.
        assert!(parse(&[0x0a, 0xff, 0xff, 0xff, 0xff, 0x0f, 1], &[1]).is_empty());
        assert!(parse(&[0x0a, 0x80, 0x80, 0x80, 0x80, 0x80, 0x80, 0x80, 0x80, 0x80, 0x80, 0x80], &[1]).is_empty());
        assert!(parse(&[0x0b], &[1]).is_empty(), "a group wire type ends the read");
        let overflow = [vec![0x08], vec![0x8b], vec![0x80; 8], vec![0x02]].concat();
        let field_zero = [varint(1 << 3), varint(11), vec![0, 0]].concat();
        for bad in [overflow, field_zero] {
            let product = [bad, bytes_field(3, YAML.as_bytes())].concat();
            assert!(parse(&bytes_field(1, &product), &[11]).is_empty(), "{product:x?}");
        }
        assert!(parse(&record(11, "root: [unclosed"), &[11]).is_empty());
    }

    #[test]
    fn an_unknown_field_between_products_is_skipped_and_a_damaged_product_gives_way() {
        let damaged = bytes_field(1, &[[varint(1 << 3), varint(11)].concat(), bytes_field(3, b"root: {}"), vec![0x0b]].concat());
        let file = [record(5, YAML), [varint(2 << 3), varint(1)].concat(), damaged, record(11, YAML)].concat();
        let art = parse(&file, &[5, 11]);
        assert!(art.contains_key(&5) && art[&11].cover.is_some(), "{:?}", art.keys());
    }

    const KEY_ID: &str = "0123456789abcdef0123456789ABCDEF";

    fn vdat(plain: &[u8], key: &[u8; 32], id: &str) -> Vec<u8> {
        let (mut data, nonce) = (plain.to_vec(), [7; 12]);
        let sealing = LessSafeKey::new(UnboundKey::new(&AES_256_GCM, key).unwrap());
        let tag = sealing.seal_in_place_separate_tag(Nonce::assume_unique_for_key(nonce), Aad::empty(), &mut data).unwrap();
        let key = [bytes_field(2, id.as_bytes()), bytes_field(3, &nonce), bytes_field(4, tag.as_ref())].concat();
        let header = [[varint(1 << 3), varint(1)].concat(), bytes_field(2, &key)].concat();
        bytes_field(1, &[bytes_field(1, &header), bytes_field(2, &data)].concat())
    }

    #[test]
    fn the_encrypted_cache_wins_over_a_plain_one_and_a_damaged_one_gives_no_art() {
        let temp = tempfile::tempdir().unwrap();
        let dir = temp.path();
        let put = |path: &str, data: &[u8]| {
            let path = dir.join(path);
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(path, data).unwrap();
        };
        let ids = |dir: &Path| {
            let mut ids: Vec<u32> = cache(dir).map(|bytes| parse(&bytes, &[11, 22]).into_keys().collect()).unwrap_or_default();
            ids.sort_unstable();
            ids
        };
        let key = [9; 32];
        put(&format!(r"store\{KEY_ID}.bin"), &disk::protect(&key).unwrap());
        put(CACHE, &record(22, YAML));
        let encrypted = format!("{CACHE}.vdat");
        put(&encrypted, &vdat(&record(11, YAML), &key, KEY_ID));
        assert_eq!(ids(dir), [11]);
        let mut damaged = vdat(&record(11, YAML), &key, KEY_ID);
        *damaged.last_mut().unwrap() ^= 1;
        for bad in [damaged, vdat(&record(11, YAML), &[8; 32], KEY_ID)] {
            put(&encrypted, &bad);
            assert_eq!(ids(dir), [0; 0], "the stale plain file is not read instead");
        }
        let outside = format!("{}../x", &KEY_ID[..28]);
        let error = decrypt(&vdat(&record(11, YAML), &key, &outside), &dir.join("store")).unwrap_err();
        assert_eq!((outside.len(), error.to_string().as_str()), (32, "bad key id"));
        fs::remove_file(dir.join(&encrypted)).unwrap();
        assert_eq!(ids(dir), [22]);
    }
}
