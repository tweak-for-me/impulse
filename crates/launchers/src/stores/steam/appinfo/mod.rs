//! Steam's binary app cache: what an app is and its launch options.

mod shards;

use std::{
    collections::{HashMap, HashSet},
    fs::File,
    io::{BufReader, Read, Seek, SeekFrom},
    path::Path,
};

use model::{AntiCheat, AppKind};

use super::{art, vdf::Node};
use crate::paths::inside;

// Single-file layouts; 0x29 keeps key names in a table at the end.
const V28: u32 = 0x0756_4428;
const V29: u32 = 0x0756_4429;
// An entry's state, times, token, hashes and change number come before its key values.
const ENTRY_HEAD: usize = 60;
const DEPTH: usize = 32;
// A damaged v29 entry could name one long key many times: the copies are bounded, far above a real entry's.
const KEY_BYTES: usize = 16 << 20;
// Words of an option that starts a game without its anti-cheat.
const OFF: [&str; 3] = ["no", "without", "disable"];
const CHEATS: [&str; 7] = ["battleye", "anticheat", "anti cheat", "easyanticheat", "easy anti cheat", "eac", "be"];
// `common/type`s that are not something to play; an unknown one is.
const EXTRA: [&str; 6] = ["tool", "application", "config", "dlc", "music", "video"];

/// What Steam's app cache says of an app.
pub struct About {
    pub kind: AppKind,
    /// The executable its plain start runs, relative to its install.
    pub exe: Option<String>,
    pub assets: art::Assets,
    pub anti_cheat: Vec<AntiCheat>,
}

/// One read per cache file holding a requested app (blocking).
pub fn describe(steam: &Path, apps: &HashSet<u32>) -> HashMap<u32, About> {
    let found = read(steam, apps);
    found.into_iter().filter_map(|(app, file)| Some((app, about(file.get("appinfo")?)))).collect()
}

fn about(info: &Node) -> About {
    let kind = info.get("common").and_then(|common| common.str("type")).map(str::to_ascii_lowercase);
    let extra = kind.is_some_and(|kind| EXTRA.contains(&kind.as_str()));
    let starts = launches(info).into_iter().filter(|(_, option)| plain_start(option));
    let starts = starts.filter_map(|(_, option)| Some((only_32_bit(option), inside(option.str("executable")?)?)));
    // Steam on 64-bit Windows passes over a 32-bit one when another is there; of equals, the first.
    let exe = starts.min_by_key(|(only_32_bit, _)| *only_32_bit).map(|(_, exe)| exe);
    let kind = if extra { AppKind::Extra } else { AppKind::Game };
    About { kind, exe, assets: art::read(info), anti_cheat: art::anti_cheat(info) }
}

fn only_32_bit(option: &Node) -> bool {
    option.get("config").and_then(|config| config.str("osarch")) == Some("32")
}

/// An option that starts the game itself on Windows: no beta's, no other mode's.
fn plain_start(option: &Node) -> bool {
    let config = option.get("config");
    let oslist = config.and_then(|config| config.str("oslist")).filter(|list| !list.is_empty());
    let windows = oslist.is_none_or(|list| list.split(',').any(|os| os.trim().eq_ignore_ascii_case("windows")));
    let beta = config.and_then(|config| config.str("betakey")).is_some_and(|key| !key.is_empty());
    let kind = option.str("type").unwrap_or("");
    windows && !beta && ["", "default", "none"].iter().any(|plain| kind.eq_ignore_ascii_case(plain))
}

/// The launch type of `app`'s option that starts it without its anti-cheat (blocking): its `type`,
/// else `dialog` (Steam's chooser). `None` without one.
pub fn anti_cheat_off(steam: &Path, app: u32) -> Option<String> {
    let file = read(steam, &HashSet::from([app])).remove(&app)?;
    let info = file.get("appinfo").filter(|info| info.get("common").is_some())?;
    let (_, option) = launches(info).into_iter().find(|(_, option)| option.str("description").is_some_and(disables))?;
    let kind = option.str("type").filter(|kind| !kind.is_empty() && kind.bytes().all(|b| b.is_ascii_alphanumeric()));
    Some(kind.unwrap_or("dialog").to_owned())
}

/// The launch options in JS object order, the one they are meant in: array index keys (canonical, below u32::MAX)
/// first, ascending, then the others as written.
fn launches(info: &Node) -> Vec<&(String, Node)> {
    let index = |key: &str| key.parse::<u32>().ok().filter(|n| *n < u32::MAX && n.to_string() == key);
    let options = info.get("config").and_then(|config| config.get("launch")).map_or(&[][..], Node::entries);
    let mut options: Vec<_> = options.iter().collect();
    options.sort_by_key(|(key, _)| index(key).map_or((1, 0), |n| (0, n)));
    options
}

/// Whether the description is of an option without anti-cheat: lower case, only letters, digits and white space kept,
/// then an "off" word and a cheat's, or a cheat's and "disable", apart by white space.
fn disables(description: &str) -> bool {
    let text: String = description.to_lowercase().chars().filter(|c| c.is_ascii_alphanumeric() || js_space(*c)).collect();
    let followed = |first: &[&str], second: &[&str]| {
        first.iter().any(|first| {
            text.match_indices(first).any(|(at, _)| {
                let rest = &text[at + first.len()..];
                let after = rest.trim_start_matches(js_space);
                after.len() < rest.len() && second.iter().any(|second| after.starts_with(second))
            })
        })
    };
    followed(&OFF, &CHEATS) || followed(&CHEATS, &["disable"])
}

/// JavaScript's `\s`: Unicode white space without U+0085, with U+FEFF.
fn js_space(c: char) -> bool {
    (c.is_whitespace() && c != '\u{85}') || c == '\u{feff}'
}

fn read(steam: &Path, apps: &HashSet<u32>) -> HashMap<u32, Node> {
    let cache = steam.join("appcache");
    let mut found = HashMap::new();
    shards::read(&cache.join("appinfo"), apps, &mut found);
    if found.len() < apps.len() {
        walk(&cache.join("appinfo.vdf"), apps, &mut found);
    }
    found
}

/// Fills `found` as the entries go by, until the end, damage, or every app found.
fn walk(path: &Path, apps: &HashSet<u32>, found: &mut HashMap<u32, Node>) -> Option<()> {
    let mut file = BufReader::new(File::open(path).ok()?);
    let [magic, _universe] = [u32::from_le_bytes(take(&mut file)?), u32::from_le_bytes(take(&mut file)?)];
    let strings = match magic {
        V28 => None,
        V29 => {
            let at = u64::try_from(i64::from_le_bytes(take(&mut file)?)).ok()?;
            let entries = file.stream_position().ok()?;
            file.seek(SeekFrom::Start(at)).ok()?;
            let mut table = Vec::new();
            file.read_to_end(&mut table).ok()?;
            file.seek(SeekFrom::Start(entries)).ok()?;
            Some(strings(&table)?)
        }
        _ => return None,
    };
    while found.len() < apps.len() {
        let [id, size] = [u32::from_le_bytes(take(&mut file)?), u32::from_le_bytes(take(&mut file)?)];
        if id == 0 {
            return Some(());
        }
        if !apps.contains(&id) || found.contains_key(&id) {
            file.seek_relative(i64::from(size)).ok()?;
            continue;
        }
        // Grown as read: a damaged size asks for no more than the file holds.
        let mut entry = Vec::new();
        file.by_ref().take(u64::from(size)).read_to_end(&mut entry).ok()?;
        if entry.len() != size as usize {
            return None;
        }
        let Some(data) = entry.get(ENTRY_HEAD..) else { continue };
        if let Some(node) = decode(data, strings.as_deref()) {
            found.insert(id, node);
        }
    }
    Some(())
}

fn take<const N: usize>(file: &mut impl Read) -> Option<[u8; N]> {
    let mut bytes = [0; N];
    file.read_exact(&mut bytes).ok().map(|()| bytes)
}

/// The v29 key names: their count, then each ending in NUL.
fn strings(table: &[u8]) -> Option<Vec<String>> {
    let count = u32::from_le_bytes(table.get(..4)?.try_into().ok()?);
    keys(&table[4..], count)
}

fn keys(table: &[u8], count: u32) -> Option<Vec<String>> {
    let mut cursor = Cursor { data: table, at: 0, strings: None, key_bytes: 0 };
    (0..count).map(|_| cursor.text()).collect()
}

fn decode(data: &[u8], strings: Option<&[String]>) -> Option<Node> {
    let node = map(&mut Cursor { data, at: 0, strings, key_bytes: KEY_BYTES }, 0)?;
    matches!(node.get("appinfo"), Some(Node::Map(_))).then_some(node)
}

struct Cursor<'a> {
    data: &'a [u8],
    at: usize,
    strings: Option<&'a [String]>,
    /// What is left of `KEY_BYTES`.
    key_bytes: usize,
}

impl Cursor<'_> {
    fn bytes<const N: usize>(&mut self) -> Option<[u8; N]> {
        let bytes = self.data.get(self.at..self.at + N)?.try_into().ok()?;
        self.at += N;
        Some(bytes)
    }

    fn text(&mut self) -> Option<String> {
        let len = self.data.get(self.at..)?.iter().position(|&b| b == 0)?;
        let text = String::from_utf8_lossy(&self.data[self.at..self.at + len]).into_owned();
        self.at += len + 1;
        Some(text)
    }
}

/// Key values up to their end mark; numbers as text, which is all a lookup here needs.
fn map(cursor: &mut Cursor, depth: usize) -> Option<Node> {
    let mut entries = Vec::new();
    loop {
        let [kind] = cursor.bytes()?;
        if kind == 8 {
            return Some(Node::Map(entries));
        }
        let key = match cursor.strings {
            Some(strings) => {
                let key = strings.get(u32::from_le_bytes(cursor.bytes()?) as usize)?;
                cursor.key_bytes = cursor.key_bytes.checked_sub(key.len())?;
                key.clone()
            }
            None => cursor.text()?,
        };
        let value = match kind {
            0 if depth < DEPTH => map(cursor, depth + 1)?,
            1 => Node::Str(cursor.text()?),
            2 | 4 | 6 => Node::Str(i32::from_le_bytes(cursor.bytes()?).to_string()),
            3 => Node::Str(f32::from_le_bytes(cursor.bytes()?).to_string()),
            7 => Node::Str(u64::from_le_bytes(cursor.bytes()?).to_string()),
            10 => Node::Str(i64::from_le_bytes(cursor.bytes()?).to_string()),
            _ => return None,
        };
        entries.push((key, value));
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use std::{fs, path::Path};

    use super::*;

    #[test]
    fn the_words_for_an_option_without_anti_cheat() {
        let yes = ["Play without Anti-Cheat", "Halo MCC (Anti-Cheat Disabled)", "No  EAC", "Launch (BattlEye disabled)", "disable\teac"];
        for yes in yes.into_iter().chain(["No\u{feff}EAC"]) {
            assert!(disables(yes), "{yes}");
        }
        for no in ["Play", "Anti-Cheat Enabled", "noeac", "Launch with BattlEye", "No\u{85}EAC"] {
            assert!(!disables(no), "{no}");
        }
    }

    pub(crate) fn tree(entries: Vec<(&str, Node)>) -> Node {
        Node::Map(entries.into_iter().map(|(key, node)| (key.to_owned(), node)).collect())
    }

    pub(crate) fn text(value: &str) -> Node {
        Node::Str(value.to_owned())
    }

    /// Gives the Steam folder `steam` an app cache that holds `app` with `launch` options.
    pub(crate) fn launch_options(steam: &Path, app: u32, launch: &[(&str, &str, Option<&str>)]) {
        let options = launch.iter().map(|(key, description, kind)| {
            let mut option = vec![("description", text(description))];
            option.extend(kind.map(|kind| ("type", text(kind))));
            (*key, tree(option))
        });
        let config = tree(vec![("launch", tree(options.collect()))]);
        cache(steam, vec![(app, tree(vec![("common", tree(vec![("name", text("Game"))])), ("config", config)]))]);
    }

    /// Gives the Steam folder `steam` an app cache that holds each app's `appinfo`.
    pub(crate) fn cache(steam: &Path, apps: Vec<(u32, Node)>) {
        fs::create_dir_all(steam.join("appcache")).unwrap();
        fs::write(steam.join(r"appcache\appinfo.vdf"), appinfo(apps)).unwrap();
    }

    /// A v29 file of `apps` after an empty entry of another: key names by index into the table after the entries.
    fn appinfo(apps: Vec<(u32, Node)>) -> Vec<u8> {
        fn write(node: &Node, names: &mut Vec<String>, out: &mut Vec<u8>) {
            for (key, value) in node.entries() {
                let at = names.iter().position(|name| name == key).unwrap_or_else(|| {
                    names.push(key.clone());
                    names.len() - 1
                });
                out.push(if matches!(value, Node::Map(_)) { 0 } else { 1 });
                out.extend((at as u32).to_le_bytes());
                match value {
                    Node::Map(_) => write(value, names, out),
                    Node::Str(text) => out.extend(text.as_bytes()),
                }
                out.push(if matches!(value, Node::Map(_)) { 8 } else { 0 });
            }
        }
        let mut names = Vec::new();
        let mut entries = [7u32.to_le_bytes(), 0u32.to_le_bytes()].concat();
        for (app, info) in apps {
            let mut entry = vec![0; ENTRY_HEAD];
            write(&tree(vec![("appinfo", info)]), &mut names, &mut entry);
            entry.push(8);
            entries.extend(app.to_le_bytes());
            entries.extend((entry.len() as u32).to_le_bytes());
            entries.extend(entry);
        }
        let mut file = [V29.to_le_bytes(), 1u32.to_le_bytes()].concat();
        file.extend(((16 + entries.len() + 4) as i64).to_le_bytes());
        file.extend(entries);
        file.extend(0u32.to_le_bytes());
        file.extend((names.len() as u32).to_le_bytes());
        for name in names {
            file.extend(name.as_bytes());
            file.push(0);
        }
        file
    }

    #[test]
    fn an_apps_kind_and_plain_start_come_from_one_walk() {
        let option = |exe: &str, more: Vec<(&str, Node)>| {
            let mut option = vec![("executable", text(exe))];
            option.extend(more);
            tree(option)
        };
        let app = |kind: Option<&str>, options: Vec<(&str, Node)>| {
            let common = tree(kind.map(|kind| ("type", text(kind))).into_iter().collect());
            tree(vec![("common", common), ("config", tree(vec![("launch", tree(options))]))])
        };
        let mac = tree(vec![("oslist", text("macos"))]);
        let beta = tree(vec![("betakey", text("public-beta"))]);
        let bits = |osarch| vec![("type", text("default")), ("config", tree(vec![("osarch", text(osarch))]))];
        let temp = tempfile::tempdir().unwrap();
        let steam = temp.path();
        cache(
            steam,
            vec![
                (
                    10,
                    app(
                        Some("Game"),
                        vec![
                            ("0", option("Game.app", vec![("config", mac)])),
                            ("1", option("./bin/game.exe", vec![("type", text("default"))])),
                        ],
                    ),
                ),
                (20, app(Some("Tool"), vec![("0", option(r"..\outside.exe", vec![]))])),
                (
                    30,
                    app(
                        None,
                        vec![
                            ("0", option("b0.exe", vec![("config", beta)])),
                            ("1", option("o.exe", vec![("type", text("option1"))])),
                            ("2", option("b.exe", vec![("type", text("none"))])),
                        ],
                    ),
                ),
                (50, app(Some("Game"), vec![])),
                (60, app(None, vec![("0", text("broken")), ("1", option("g32.exe", bits("32"))), ("2", option("g64.exe", bits("64")))])),
            ],
        );
        let about = describe(steam, &HashSet::from([10, 20, 30, 40, 60]));
        let seen = |app| about.get(&app).map(|about| (about.kind, about.exe.as_deref()));
        assert_eq!(seen(10), Some((AppKind::Game, Some(r"bin\game.exe"))), "a Mac start skipped");
        assert_eq!(seen(20), Some((AppKind::Extra, None)), "a tool; a step up is no start inside");
        assert_eq!(seen(30), Some((AppKind::Game, Some("b.exe"))), "no beta's, no other mode's; no type is a game");
        assert_eq!(seen(60), Some((AppKind::Game, Some("g64.exe"))), "past a damaged row, a 32-bit-only one after another");
        assert_eq!(about.len(), 4, "an app not there, one not asked");
    }

    #[test]
    fn the_option_without_anti_cheat_is_found_in_steams_app_cache() {
        let temp = tempfile::tempdir().unwrap();
        let steam = temp.path();
        let offer = |launch: &[(&str, &str, Option<&str>)]| launch_options(steam, 976730, launch);

        offer(&[("1", "Play (Anti-Cheat Disabled)", Some("option1")), ("0", "Play", Some("default"))]);
        assert_eq!(anti_cheat_off(steam, 976730).as_deref(), Some("option1"), "past an entry of another app");
        assert_eq!(anti_cheat_off(steam, 1), None, "an app not there");
        offer(&[("2", "Without BattlEye", Some("option2")), ("0", "No EAC", None)]);
        assert_eq!(anti_cheat_off(steam, 976730).as_deref(), Some("dialog"), "the lowest index first, without a type: the chooser");
        offer(&[("01", "No EAC", Some("option1")), ("2", "No BE", Some("option2"))]);
        assert_eq!(anti_cheat_off(steam, 976730).as_deref(), Some("option2"), "\"01\" is no index: it keeps its place after");
        offer(&[("0", "Play", Some("default"))]);
        assert_eq!(anti_cheat_off(steam, 976730), None);
    }

    #[test]
    fn a_key_name_without_its_end_is_a_damaged_table() {
        assert_eq!(strings(&[2, 0, 0, 0, b'a', 0, b'b', 0]), Some(vec!["a".into(), "b".into()]));
        assert_eq!(strings(&[2, 0, 0, 0, b'a', 0, b'b']), None);
    }

    /// Needs a Steam game installed with its library art cached.
    #[test]
    #[ignore]
    fn steams_own_file_reads() {
        let installs = crate::discover::discover().installs;
        let steam = installs.iter().filter(|install| install.origin.store_id().and_then(model::StoreId::steam_app).is_some());
        assert!(steam.clone().any(|install| matches!(install.art.cover, Some(model::Image::File(_)))));
        assert!(steam.clone().any(|install| install.exe.is_some()));
    }
}
