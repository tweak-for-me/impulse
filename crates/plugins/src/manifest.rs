//! A plugin's manifest as the host trusts it: parsed and checked when its bundle is read.

use std::collections::HashSet;

use anyhow::{Context, Result, anyhow, ensure};
use model::{
    Failure, FailureKind, Locale, Mistake, Refusal, SourceId,
    market::{About, Access, Needs, System, version},
};
use sdk::manifest::{Field, FieldKind, Manifest};
use serde::Deserialize;

use crate::{
    bundle,
    contributions::{self, Contributions},
    mistakes::{self, Located, Unread, known},
    refused,
    scope::{Hosts, Scope},
    settings, words,
};

pub(crate) const ID: usize = 25;
const MOST_SETTINGS: usize = 32;
const MOST_SUPPORT: usize = 4;
/// The largest manifest file.
pub const MANIFEST: u64 = 64 << 10;
/// What an icon beside the manifest may be.
pub const PICTURES: [&str; 5] = ["png", "jpg", "jpeg", "webp", "svg"];

pub struct Parsed {
    pub manifest: Manifest,
    pub scope: Scope,
    pub contributions: Contributions,
    /// What it says and nothing here knows: a newer app's words, or a typo its author should hear of.
    pub notes: Vec<Mistake>,
}

pub fn parse(bytes: &[u8]) -> Result<Parsed, Refusal> {
    let text = std::str::from_utf8(bytes).context("manifest.json is not UTF-8 text").map_err(refused)?;
    let mut unread = Vec::new();
    let read = read(text, &mut unread);
    let mut notes = mistakes::unread(bundle::MANIFEST, text, unread);
    match read {
        Ok((manifest, scope, contributions)) => {
            notes.extend(contributions.faults.iter().map(|fault| mistakes::said(bundle::MANIFEST, text, fault)));
            Ok(Parsed { manifest, scope, contributions, notes })
        }
        // A field nothing read comes first: a misspelt one is often why the rest is missing.
        Err(error) => {
            notes.push(mistakes::said(bundle::MANIFEST, text, &error));
            let error = if error.is::<Failure>() { error } else { refused(error) };
            Err(Refusal { failure: Box::new(error.context("manifest.json").into()), mistakes: notes })
        }
    }
}

/// Also of a manifest made for another version of the app.
pub fn name(bytes: &[u8]) -> Option<String> {
    #[derive(Deserialize)]
    struct Named {
        name: String,
    }
    let Named { name } = serde_json::from_slice(bytes).ok()?;
    words::line(&name, words::NAME).is_ok().then_some(name)
}

fn read(text: &str, unread: &mut Vec<Unread>) -> Result<(Manifest, Scope, Contributions)> {
    /// Read first: another wire may have another format.
    #[derive(Deserialize)]
    struct Wire {
        api: u32,
    }

    let wire: Wire = serde_json::from_str(text)?;
    if wire.api != sdk::API {
        let other = anyhow!("speaks wire v{}, this app v{}", wire.api, sdk::API);
        return Err(other.context(Failure::new(FailureKind::Unsupported))).at("api");
    }
    let manifest: Manifest = known(&mut serde_json::Deserializer::from_str(text), "", unread)?;
    let scope = check(&manifest)?;
    let contributions = contributions::read(&manifest, &scope.source, unread)?;
    Ok((manifest, scope, contributions))
}

fn check(manifest: &Manifest) -> Result<Scope> {
    let id = || {
        ensure!(plain(&manifest.id, ID), "{:?}: [a-z0-9-], at most {ID} bytes", manifest.id);
        SourceId::plugin(&manifest.id).context("not an id")
    };
    let source = id().at("id")?;
    words::line(&manifest.name, words::NAME).at("name")?;
    words::line(&manifest.version, 32).at("version")?;
    if let Some(module) = &manifest.module {
        beside(module, &["wasm", "js"]).at("module")?;
    }
    let most = |count: usize, most: usize| {
        ensure!(count <= most, "more than {most}");
        Ok(())
    };
    most(manifest.hosts.len() + manifest.links.len(), 64).at("hosts")?;
    let locales = || {
        ensure!(!manifest.locales.is_empty() && manifest.locales.iter().all(|tag| language_tag(tag)), "expected language tags");
        Ok(())
    };
    locales().at("locales")?;
    ensure!(manifest.refresh >= 1, "refresh of 0 days");
    most(manifest.settings.len(), MOST_SETTINGS).at("settings")?;
    let mut ids = HashSet::new();
    for (n, field) in manifest.settings.iter().enumerate() {
        let check = || {
            ensure!(plain(&field.id, 64) && ids.insert(&field.id), "{:?}: [a-z0-9-], and each its own", field.id);
            check_field(field)
        };
        let mut check = check;
        check().at(&format!("settings.{n}"))?;
    }
    about(manifest)?;
    Ok(Scope { source, hosts: Hosts::parse(&manifest.hosts).at("hosts")?, links: Hosts::parse(&manifest.links).at("links")? })
}

/// What it says of itself for its page.
fn about(manifest: &Manifest) -> Result<()> {
    words::maybe_line(&manifest.author, words::NAME).at("author")?;
    words::maybe_line(&manifest.description, words::LINE).at("description")?;
    words::maybe_line(&manifest.license, words::NAME).at("license")?;
    for (field, url) in [("author_url", &manifest.author_url), ("source", &manifest.source)] {
        url.iter().try_for_each(|url| words::address(url, None).map(drop)).at(field)?;
    }
    for (n, url) in manifest.support.iter().enumerate() {
        words::address(url, None)
            .and_then(|_| {
                ensure!(n < MOST_SUPPORT, "more than {MOST_SUPPORT} addresses");
                Ok(())
            })
            .at(&format!("support.{n}"))?;
    }
    if let Some(icon) = &manifest.icon {
        picture(icon).at("icon")?;
    }
    if let Some(oldest) = &manifest.impulse {
        version(oldest).with_context(|| format!("{oldest:?} is not a version")).at("impulse")?;
    }
    Ok(())
}

/// Whether `name` may be a picture of the plugin: `icon.png` beside the manifest, or a file of `assets/`.
fn picture(name: &str) -> Result<()> {
    if name.starts_with(crate::assets::FOLDER) {
        return crate::assets::check(name);
    }
    ensure!(name.starts_with("icon."), "expected icon.png beside the manifest, or a file of assets/");
    beside(name, &PICTURES)
}

/// Whether `name` is a plain file name of one of the `kinds`.
fn beside(name: &str, kinds: &[&str]) -> Result<()> {
    let (base, kind) = name.rsplit_once('.').context("no extension")?;
    let plain = name.len() <= 64
        && !base.is_empty()
        && base.bytes().all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.'))
        && !base.starts_with('.')
        && !reserved(base);
    ensure!(kinds.contains(&kind), "not one of {}", kinds.join(", "));
    ensure!(plain, "{name:?} is not a plain file name");
    Ok(())
}

pub fn about_of(manifest: &Manifest) -> About {
    About {
        author: manifest.author.clone(),
        author_url: manifest.author_url.clone(),
        description: manifest.description.clone(),
        icon: manifest.icon.clone(),
        license: manifest.license.clone(),
        source: manifest.source.clone(),
        support: manifest.support.clone(),
    }
}

pub fn needs_of(manifest: &Manifest) -> Needs {
    Needs { impulse: manifest.impulse.as_deref().and_then(version), systems: manifest.systems.iter().map(|name| system(name)).collect() }
}

pub fn system(name: &str) -> System {
    match name {
        "windows" => System::Windows,
        "linux" => System::Linux,
        _ => System::Other,
    }
}

pub fn access_of(manifest: &Manifest) -> Access {
    Access { hosts: manifest.hosts.clone(), links: manifest.links.clone(), permissions: manifest.permissions.clone() }
}

/// A name Windows keeps for a device, whatever its extension.
pub(crate) fn reserved(name: &str) -> bool {
    let stem = name.split('.').next().unwrap_or_default().to_ascii_lowercase();
    matches!(stem.as_str(), "con" | "prn" | "aux" | "nul")
        || (stem.len() == 4 && (stem.starts_with("com") || stem.starts_with("lpt")) && stem.as_bytes()[3].is_ascii_digit())
}

fn check_field(field: &Field) -> Result<()> {
    ensure!(!field.label.is_empty(), "no label");
    match &field.kind {
        FieldKind::Switch => {}
        FieldKind::Text { max_length } => ensure!((1..=4096).contains(max_length), "max_length"),
        FieldKind::Number { min, max, step } => {
            ensure!(min.is_finite() && max.is_finite() && min <= max && *step > 0. && step.is_finite(), "range")
        }
        FieldKind::Choice { options } => {
            let mut seen = HashSet::new();
            ensure!(!options.is_empty() && options.iter().all(|option| plain(&option.id, 64) && seen.insert(&option.id)), "options")
        }
    }
    ensure!(settings::fits(field, &field.default), "a default outside its field");
    Ok(())
}

/// An id as `[a-z0-9-]`, of at most `most` bytes.
pub(crate) fn plain(id: &str, most: usize) -> bool {
    !id.is_empty() && id.len() <= most && id.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
}

/// A language tag as a catalog stem or a manifest locale: 1 to 35 bytes of ASCII letters, digits and `-`.
pub(crate) fn language_tag(tag: &str) -> bool {
    (1..=35).contains(&tag.len()) && tag.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-')
}

/// The locale of `served` closest to `asked`: the same tag, else the same language, else the first.
pub fn closest<'a>(served: &'a [String], asked: &Locale) -> &'a str {
    let language = |tag: &str| tag.split('-').next().unwrap_or_default().to_ascii_lowercase();
    let exact = served.iter().find(|tag| tag.eq_ignore_ascii_case(asked.as_str()));
    let near = || served.iter().find(|tag| language(tag) == language(asked.as_str()));
    exact.or_else(near).or(served.first()).map_or("", String::as_str)
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    fn manifest(change: impl FnOnce(&mut serde_json::Value)) -> Result<Scope> {
        let mut json = json!({
            "id": "maps", "name": "Maps", "version": "1.0", "api": sdk::API, "kind": "maps", "module": "maps.wasm",
            "hosts": ["*.tiles.io"], "locales": ["en", "pt-BR"],
            "settings": [{"id": "level", "kind": "number", "min": 1, "max": 9, "step": 1, "default": 5, "label": "level"}]
        });
        change(&mut json);
        check(&serde_json::from_value(json)?)
    }

    #[test]
    fn a_manifest_names_a_plain_id_a_module_beside_it_and_defaults_that_fit() {
        assert_eq!(manifest(|_| {}).unwrap().source.as_str(), "plugin-maps");
        type Breaks = (&'static str, fn(&mut serde_json::Value));
        let broken: [Breaks; 6] = [
            ("an id with capitals", |json| json["id"] = json!("Maps")),
            ("an id too long", |json| json["id"] = json!("a".repeat(26))),
            ("a module in another folder", |json| json["module"] = json!("../other/maps.wasm")),
            ("a default outside its field", |json| json["settings"][0]["default"] = json!(10)),
            ("a bad host", |json| json["hosts"] = json!(["*"])),
            ("no locale", |json| json["locales"] = json!([])),
        ];
        for (what, breaks) in broken {
            assert!(manifest(breaks).is_err(), "{what}");
        }
    }

    #[test]
    fn what_a_plugin_says_of_itself_is_plain_text_and_https() {
        assert!(manifest(|json| json["icon"] = json!("icon.svg")).is_ok() && manifest(|json| json["icon"] = json!("assets/a.png")).is_ok());
        assert!(manifest(|json| json["systems"] = json!(["windows", "macos"])).is_ok(), "a system of a later app is no mistake");
        type Breaks = (&'static str, fn(&mut serde_json::Value));
        let broken: [Breaks; 8] = [
            ("name", |json| json["name"] = json!("Maps\u{202e}gpj")),
            ("author", |json| json["author"] = json!("a".repeat(65))),
            ("description", |json| json["description"] = json!("two\nlines")),
            ("author_url", |json| json["author_url"] = json!("http://a.test")),
            ("source", |json| json["source"] = json!("javascript:alert(1)")),
            ("support.1", |json| json["support"] = json!(["https://a.test", "ftp://a.test"])),
            ("icon", |json| json["icon"] = json!("../icon.png")),
            ("impulse", |json| json["impulse"] = json!("the newest")),
        ];
        for (field, breaks) in broken {
            let error = manifest(breaks).err().unwrap_or_else(|| panic!("{field}"));
            assert_eq!(error.downcast_ref::<mistakes::At>().unwrap().to_string(), field);
        }
    }

    #[test]
    fn a_refused_manifest_tells_every_mistake_with_its_line() {
        let text = format!(
            "{{\n\"id\": \"demo\", \"name\": \"Demo\", \"api\": {}, \"version\": \"1\", \"locales\": [\"en\"],\n\"module\": \"main.js\",\n\"permisions\": [\"background\"],\n\"contributes\": [\n{{\"id\": \"timer\", \"slot\": \"background\", \"title\": \"Timer\"}}]\n}}",
            sdk::API
        );
        let refusal = parse(text.as_bytes()).err().unwrap();
        assert_eq!(refusal.failure.kind, FailureKind::Refused);
        let lines: Vec<_> = refusal.mistakes.iter().map(|mistake| mistake.at.unwrap().0).collect();
        assert_eq!(lines, [4, 6], "{:?}", refusal.mistakes);
        assert_eq!(parse(text.replace("\"api\": 2", "\"api\": 9").as_bytes()).err().unwrap().failure.kind, FailureKind::Unsupported);
    }

    #[test]
    fn future_metadata_is_ignored_but_unknown_slots_and_grants_are_refused() {
        let mut manifest = json!({
            "id":"demo", "name":"Demo", "api":sdk::API, "version":"1", "locales":["en"], "module":"main.js",
            "contributes":[{"id":"panel", "slot":"panel", "title":"Panel", "weight":"More"}],
            "looks":[{"id":"night", "title":"Night", "patch":{"text":16}, "weight":"Dark"}],
            "styles":[{"id":"pins", "title":"Pins", "weight":"Small", "design":{
                "normal":"Icon", "tracked":"Round", "aimed":"Diamond", "body_percent":75, "shadow":true
            }}]
        });
        let read = |json: &serde_json::Value| parse(&serde_json::to_vec(json).unwrap());
        let Parsed { contributions: rows, notes, .. } = read(&manifest).unwrap();
        assert_eq!(rows.items[0].inputs, None);
        let unread = |name: &str| model::Wrong::Field { name: name.into(), near: None };
        // The order is the JSON's, which another crate's features may sort.
        let count = |name| notes.iter().filter(|note| note.what == unread(name)).count();
        assert_eq!((notes.len(), count("weight"), count("shadow")), (4, 3, 1));
        assert_eq!(rows.looks[0].id, "plugin-demo/night");
        assert_eq!(rows.styles[0].id, "plugin-demo/pins");
        manifest["contributes"][0]["slot"] = json!("other");
        assert!(read(&manifest).is_err());
        manifest["contributes"][0]["slot"] = json!("panel");
        manifest["permissions"] = json!(["read.everything"]);
        assert!(read(&manifest).is_err());
    }

    #[test]
    fn the_closest_locale_is_the_tag_then_the_language_then_the_first() {
        let served = ["en".to_owned(), "pt-BR".to_owned()];
        assert_eq!(closest(&served, &Locale::new("pt-br")), "pt-BR");
        assert_eq!(closest(&served, &Locale::new("pt-PT")), "pt-BR");
        assert_eq!(closest(&served, &Locale::new("fr")), "en");
    }
}
