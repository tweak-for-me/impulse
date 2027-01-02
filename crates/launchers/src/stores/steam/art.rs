//! The library art and anti-cheat of an app, as Steam's app record (`appinfo`) gives them.

use std::{fs, path::Path};

use model::{AntiCheat, Art, Image};

use super::vdf::Node;

// Serves plain and hashed asset paths alike; the older cloudflare host 404s for hashed ones.
const ASSETS: &str = "https://shared.steamstatic.com/store_item_assets/steam/apps";
// Icons are not under `ASSETS`.
const ICONS: &str = "https://cdn.cloudflare.steamstatic.com/steamcommunity/public/images/apps";

/// What an app record says of the app's pictures; each name is checked, so it is safe to join to a path or a URL.
#[derive(Debug, Default, PartialEq)]
pub struct Assets {
    /// Portrait art's path under the app's library folder.
    pub capsule: Option<String>,
    /// Wide art's path under the app's library folder.
    pub hero: Option<String>,
    /// The icon's hash, without its extension.
    pub icon: Option<String>,
}

/// The assets of `info`, the `appinfo` node of an app.
pub fn read(info: &Node) -> Assets {
    let common = info.get("common");
    let library = |kind: &str| {
        let image = common?.get("library_assets_full")?.get(kind)?.get("image")?;
        // Every language has its own; English is the one a catalog's covers match.
        let name = image.str("english").or_else(|| image.entries().iter().find_map(|(_, value)| as_str(value)))?;
        asset_path(name)
    };
    Assets {
        capsule: library("library_capsule"),
        hero: library("library_hero"),
        icon: common.and_then(|common| common.str("icon")).and_then(icon_hash),
    }
}

fn as_str(node: &Node) -> Option<&str> {
    match node {
        Node::Str(text) => Some(text),
        Node::Map(_) => None,
    }
}

/// A path of one or two plain parts: relative, no step up, no characters a URL or a path treats apart.
fn asset_path(path: &str) -> Option<String> {
    let plain = |b: u8| b.is_ascii_alphanumeric() || b".-_/".contains(&b);
    let parts: Vec<&str> = path.split('/').collect();
    let ok = path.bytes().all(plain) && !path.contains("..") && parts.len() <= 2 && parts.iter().all(|part| !part.is_empty());
    ok.then(|| path.to_owned())
}

fn icon_hash(hash: &str) -> Option<String> {
    let hex = |b: u8| b.is_ascii_digit() || (b'a'..=b'f').contains(&b);
    (!hash.is_empty() && hash.len() <= 64 && hash.bytes().all(hex)).then(|| hash.to_owned())
}

/// The app's wide library art on Steam's CDN, at its plain path: newer apps keep theirs under a hashed folder only.
pub fn hero(app: u32) -> String {
    format!("{ASSETS}/{app}/library_hero.jpg")
}

/// The app's portrait library art, at its plain path too.
pub fn cover(app: u32) -> String {
    format!("{ASSETS}/{app}/library_600x900.jpg")
}

/// The app's pictures: Steam's own file in its `librarycache` when it is there, else the CDN's.
pub fn pictures(root: &Path, app: u32, assets: &Assets) -> Art {
    let cache = root.join("appcache").join("librarycache").join(app.to_string());
    let image = |name: &str, url: String| {
        let file = cache.join(name);
        if file.is_file() { Image::File(file) } else { Image::Url(url) }
    };
    let asset = |path: &Option<String>| path.as_deref().map(|path| image(path, format!("{ASSETS}/{app}/{path}")));
    let cover = match asset(&assets.capsule) {
        file @ Some(Image::File(_)) => file,
        remote => cached_cover(&cache).or(remote),
    };
    Art {
        cover,
        hero: asset(&assets.hero),
        icon: assets.icon.as_deref().map(|hash| image(&format!("{hash}.jpg"), format!("{ICONS}/{app}/{hash}.jpg"))),
    }
}

// If the app record is unavailable, look only in this app's cache and its immediate hash folders.
fn cached_cover(cache: &Path) -> Option<Image> {
    for name in ["library_600x900.jpg", "library_capsule.jpg"] {
        let path = cache.join(name);
        if path.is_file() {
            return Some(Image::File(path));
        }
    }
    fs::read_dir(cache).ok()?.flatten().find_map(|entry| {
        let name = entry.file_name();
        let hash = name.to_str()?;
        if hash.len() != 40 || !hash.bytes().all(|b| b.is_ascii_hexdigit()) || !entry.file_type().ok()?.is_dir() {
            return None;
        }
        let path = entry.path().join("library_capsule.jpg");
        path.is_file().then_some(Image::File(path))
    })
}

/// The anti-cheat `info`, the `appinfo` node of an app, names: sorted, without repeats.
pub fn anti_cheat(info: &Node) -> Vec<AntiCheat> {
    let vac = info.get("common").and_then(|common| common.get("category")).and_then(|category| category.str("category_8")) == Some("1");
    let url = info.get("extended").and_then(|extended| extended.str("anti_cheat_support_url"));
    let mut found: Vec<AntiCheat> = vac.then_some(AntiCheat::Vac).into_iter().chain(url.and_then(support_url)).collect();
    found.sort();
    found
}

/// The anti-cheat whose own site the URL is, read from its text: nothing is fetched.
fn support_url(url: &str) -> Option<AntiCheat> {
    let rest = url.trim();
    let rest = rest.strip_prefix("https://").or_else(|| rest.strip_prefix("http://"))?;
    let host = rest.split(['/', '?', '#']).next().unwrap_or_default().to_ascii_lowercase();
    match host.strip_prefix("www.").unwrap_or(&host) {
        "easy.ac" | "easyanticheat.net" => Some(AntiCheat::EasyAntiCheat),
        "battleye.com" => Some(AntiCheat::BattlEye),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use super::*;
    use crate::stores::steam::appinfo::{
        self,
        tests::{cache, text, tree},
    };

    fn app(entries: Vec<(&str, Node)>) -> Node {
        tree(entries)
    }

    fn library(kind: &str, languages: &[(&str, &str)]) -> (&'static str, Node) {
        let languages = languages.iter().map(|(language, path)| (*language, text(path))).collect();
        let kind = if kind == "capsule" { "library_capsule" } else { "library_hero" };
        ("library_assets_full", tree(vec![(kind, tree(vec![("image", tree(languages))]))]))
    }

    #[test]
    fn english_art_is_preferred_and_else_the_first_language() {
        let both = app(vec![(
            "common",
            tree(vec![library("capsule", &[("schinese", "zh/library_capsule.jpg"), ("english", "library_600x900.jpg")])]),
        )]);
        assert_eq!(read(&both).capsule.as_deref(), Some("library_600x900.jpg"));
        let only = app(vec![("common", tree(vec![library("hero", &[("schinese", "abc123/library_hero.jpg")])]))]);
        assert_eq!(read(&only).hero.as_deref(), Some("abc123/library_hero.jpg"));
        assert_eq!(read(&only).capsule, None);
    }

    #[test]
    fn an_asset_path_is_plain_and_relative_or_none() {
        for bad in [
            "../x.jpg",
            "a/../x.jpg",
            "/x.jpg",
            "a/b/c.jpg",
            r"a\b.jpg",
            "x y.jpg",
            "x.jpg?a=1",
            "https://x/y.jpg",
            "",
            "a//b.jpg",
            "a/",
            "é.jpg",
        ] {
            assert_eq!(asset_path(bad), None, "{bad}");
        }
        assert_eq!(asset_path("9b52/library_capsule.jpg").as_deref(), Some("9b52/library_capsule.jpg"));
        assert_eq!(asset_path("library_600x900.jpg").as_deref(), Some("library_600x900.jpg"));
    }

    #[test]
    fn an_icon_is_lowercase_hex_up_to_64_characters_or_none() {
        let hash = "8dbc71957312bbd3baea65848b545be9eae2a355";
        assert_eq!(icon_hash(hash).as_deref(), Some(hash));
        assert_eq!(icon_hash(&"a".repeat(64)).as_deref(), Some("a".repeat(64).as_str()));
        for bad in ["", "8DBC71", "xyz", "ab/cd", "ab.jpg", &"a".repeat(65)] {
            assert_eq!(icon_hash(bad), None, "{bad}");
        }
    }

    #[test]
    fn a_support_url_names_an_anti_cheat_only_by_its_own_host() {
        let of = |url| support_url(url);
        assert_eq!(of("https://www.battleye.com/support/"), Some(AntiCheat::BattlEye));
        assert_eq!(of("http://battleye.com"), Some(AntiCheat::BattlEye));
        assert_eq!(of("https://www.easy.ac/r/steam/gamebans/?steamAppId=552500"), Some(AntiCheat::EasyAntiCheat));
        assert_eq!(of("https://EasyAntiCheat.net/support"), Some(AntiCheat::EasyAntiCheat));
        for other in [
            "",
            "https://example.com/battleye.com",
            "https://battleye.com.evil.test/",
            "https://evil@battleye.com/",
            "battleye.com",
            "https://notbattleye.com/",
            "ftp://battleye.com/",
        ] {
            assert_eq!(of(other), None, "{other}");
        }
    }

    #[test]
    fn vac_and_a_support_url_give_the_anti_cheat_sorted() {
        let info = app(vec![
            ("common", tree(vec![("category", tree(vec![("category_8", text("1"))]))])),
            ("extended", tree(vec![("anti_cheat_support_url", text("https://www.easy.ac/"))])),
        ]);
        assert_eq!(anti_cheat(&info), [AntiCheat::EasyAntiCheat, AntiCheat::Vac]);
        let none = app(vec![
            ("common", tree(vec![("category", tree(vec![("category_8", text("0"))]))])),
            ("extended", tree(vec![("anti_cheat_support_url", text("https://example.com/"))])),
        ]);
        assert_eq!(anti_cheat(&none), []);
    }

    #[test]
    fn the_assets_come_out_of_the_same_walk_as_the_apps_kind() {
        let common = tree(vec![
            library("capsule", &[("english", "library_600x900.jpg")]),
            ("icon", text("8dbc71957312bbd3baea65848b545be9eae2a355")),
        ]);
        let temp = tempfile::tempdir().unwrap();
        let steam = temp.path();
        cache(steam, vec![(730, app(vec![("common", common)]))]);
        let about = appinfo::describe(steam, &HashSet::from([730]));
        let assets = &about[&730].assets;
        assert_eq!(assets.capsule.as_deref(), Some("library_600x900.jpg"));
        assert_eq!(assets.icon.as_deref(), Some("8dbc71957312bbd3baea65848b545be9eae2a355"));
        assert_eq!(assets.hero, None);
    }

    #[test]
    fn art_is_the_cached_file_when_there_and_else_the_cdn() {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path();
        let cache = root.join("appcache").join("librarycache").join("5");
        fs::create_dir_all(&cache).unwrap();
        fs::write(cache.join("library_600x900.jpg"), []).unwrap();
        let assets =
            Assets { capsule: Some("library_600x900.jpg".into()), hero: Some("abc123/library_hero.jpg".into()), icon: Some("8dbc".into()) };
        let made = pictures(root, 5, &assets);
        assert_eq!(pictures(root, 5, &Assets::default()).cover, made.cover);
        let updated = Assets { capsule: Some("new/library_capsule.jpg".into()), ..Default::default() };
        assert_eq!(pictures(root, 5, &updated).cover, made.cover);
        let hashed = cache.with_file_name("6").join("a".repeat(40));
        fs::create_dir_all(&hashed).unwrap();
        let capsule = hashed.join("library_capsule.jpg");
        fs::write(&capsule, []).unwrap();
        assert_eq!(pictures(root, 6, &Assets::default()).cover, Some(Image::File(capsule)));
        assert_eq!(made.cover, Some(Image::File(cache.join("library_600x900.jpg"))));
        assert_eq!(made.hero, Some(Image::Url(format!("{ASSETS}/5/abc123/library_hero.jpg"))));
        assert_eq!(made.icon, Some(Image::Url(format!("{ICONS}/5/8dbc.jpg"))));
    }
}
