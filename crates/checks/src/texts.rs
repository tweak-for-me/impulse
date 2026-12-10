//! The one dictionary, `locales/`: the code's ids match English's (the shell's unprefixed, a built-in source's under
//! its prefix, the panel's `panel-*`), every translation passes `i18n`'s validator and follows English
//! (`i18n::sync`), `languages.json` names the files shipped, and the Android app's `strings.xml` are made from them.

use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
};

use i18n::{ANDROID, LANGUAGES, PANEL, TABLES, WAND, android_qualifier, android_strings, coverage, panel_projection};

use crate::{files, made_from, root, verdict};

/// Where each domain's ids are named, and the prefix its ids carry (`None`: none of the others).
const DOMAINS: [(&str, Option<&str>); 5] = [
    ("crates/shell/src/", None),
    ("crates/wand/src/", Some(WAND)),
    ("crates/tables/src/", Some(TABLES)),
    ("web/panel/src/", Some(PANEL)),
    ("android/app/src/main/", Some(ANDROID)),
];

fn read(path: &str) -> String {
    fs::read_to_string(root().join(path)).unwrap().replace("\r\n", "\n")
}

/// A Fluent file's message ids, in the first column.
fn messages(source: &str) -> BTreeSet<String> {
    source
        .lines()
        .filter_map(|line| line.split_once(" ="))
        .map(|(id, _)| id)
        .filter(|id| id.starts_with(|c: char| c.is_ascii_lowercase()))
        .map(str::to_owned)
        .collect()
}

/// The ids named by `Key("...")` in Rust source.
fn keys(source: &str) -> impl Iterator<Item = String> + '_ {
    source.split("Key(\"").skip(1).filter_map(|rest| rest.split_once('"').map(|(id, _)| id.to_owned()))
}

/// The ids named by `t('...')` in the panel's TypeScript and templates; `split('` and `x.t('` are not it.
fn calls(source: &str) -> impl Iterator<Item = String> + '_ {
    let bare = |at: usize| !source[..at].ends_with(|c: char| c.is_alphanumeric() || matches!(c, '_' | '$' | '.'));
    source.match_indices("t(").filter(move |(at, _)| bare(*at)).filter_map(|(at, _)| {
        // A formatter may break a long call after its parenthesis.
        let rest = source[at + 2..].trim_start();
        let quote = rest.chars().next().filter(|c| matches!(c, '\'' | '"'))?;
        rest[1..].split_once(quote).map(|(id, _)| id.to_owned())
    })
}

/// The Android app's ids, named as resources (`R.string.android_x`, `@string/android_x`), dashed as in Fluent.
fn resources<'a>(source: &'a str, by: &'a str) -> impl Iterator<Item = String> + 'a {
    let name = |rest: &str| rest.split(|c: char| !(c.is_ascii_alphanumeric() || c == '_')).next().unwrap_or_default().replace('_', "-");
    source.split(by).skip(1).map(move |rest| format!("{ANDROID}{}", name(rest)))
}

/// The ids a source file names; any other file (a font) is not read.
fn used(path: &str) -> Vec<String> {
    match path.rsplit_once('.').map(|(_, extension)| extension) {
        Some("rs") => keys(&read(path)).collect(),
        Some("ts" | "vue") => calls(&read(path)).collect(),
        Some("kt") => resources(&read(path), "R.string.android_").collect(),
        Some("xml") => resources(&read(path), "@string/android_").collect(),
        _ => Vec::new(),
    }
}

fn prefixed(id: &str) -> Option<&'static str> {
    DOMAINS.into_iter().filter_map(|(_, prefix)| prefix).find(|prefix| id.starts_with(prefix))
}

#[test]
fn every_id_has_its_english_message_and_every_message_a_user() {
    let (files, english) = (files(), read("locales/en.ftl"));
    let defined = messages(&english);
    let mut complaints = Vec::new();
    let mut named = BTreeSet::new();
    for (folder, prefix) in DOMAINS {
        for path in files.iter().filter(|path| path.starts_with(folder)) {
            for id in used(path) {
                if prefixed(&id) != prefix {
                    complaints.push(format!("{path}: `{id}` is not {folder}'s: its ids are {}", prefix.unwrap_or("unprefixed")));
                } else if !defined.contains(&id) {
                    complaints.push(format!("{path}: no message `{id}` in locales/en.ftl"));
                }
                named.insert(id);
            }
        }
    }
    complaints.extend(defined.difference(&named).map(|id| format!("locales/en.ftl: `{id}` is used nowhere")));
    verdict(complaints);
}

#[test]
fn every_translation_passes_the_validator() {
    let english = read("locales/en.ftl");
    let mut complaints = Vec::new();
    for path in files().iter().filter(|path| path.starts_with("locales/") && path.ends_with(".ftl")) {
        let checked = coverage(&english, &read(path));
        complaints.extend(checked.problems.into_iter().map(|problem| format!("{path}: {problem}")));
    }
    verdict(complaints);
}

#[test]
fn locales_follow_english() {
    let lock = fs::read_to_string(root().join(LOCK)).unwrap_or_default();
    let english = read("locales/en.ftl");
    let changed = i18n::changed(&english, &lock);
    let mut made: Vec<_> = LANGUAGES
        .iter()
        .filter(|language| language.tag != "en")
        .map(|language| format!("locales/{}.ftl", language.tag))
        .map(|path| (i18n::sync(&english, &read(&path), &changed), path))
        .map(|(synced, path)| (path, Some(synced.into_bytes())))
        .collect();
    // Last: a lock written before the files would lose what changed.
    made.push((LOCK.into(), Some(i18n::lock(&english).into_bytes())));
    made_from("locales/en.ftl", "locales", made);
}

const LOCK: &str = "locales/en.lock";

const RES: &str = "android/app/src/main/res/";

/// The Android build reads the committed files, so its CI needs no Rust.
#[test]
fn android_strings_follow_english() {
    let english = read("locales/en.ftl");
    // A file whose language now says only what English says goes too.
    let mut made: BTreeMap<String, Option<Vec<u8>>> =
        files().into_iter().filter(|path| path.starts_with(RES) && path.ends_with("/strings.xml")).map(|path| (path, None)).collect();
    for language in LANGUAGES.iter() {
        let english = (language.tag != "en").then_some(english.as_str());
        let folder = if english.is_none() { "values".into() } else { format!("values-{}", android_qualifier(language.tag)) };
        match android_strings(&read(&format!("locales/{}.ftl", language.tag)), english) {
            Ok(xml) => made.insert(format!("{RES}{folder}/strings.xml"), xml.map(String::into_bytes)),
            Err(problems) => panic!("locales/{}.ftl: {problems:?}", language.tag),
        };
    }
    made_from("locales/", "follow_english", made.into_iter().collect());
}

#[test]
fn languages_json_names_the_files_shipped_and_the_panel_gets_only_its_own() {
    let files = files();
    let shipped: BTreeSet<&str> =
        files.iter().filter_map(|path| path.strip_prefix("locales/")?.strip_suffix(".ftl")).filter(|tag| !tag.contains('/')).collect();
    let named: BTreeSet<&str> = LANGUAGES.iter().map(|language| language.tag).collect();
    assert_eq!(shipped, named, "locales/*.ftl and languages.json");
    let panel = messages(&panel_projection(&read("locales/en.ftl")));
    assert!(!panel.is_empty() && panel.iter().all(|id| id.starts_with(PANEL)));
    for tag in shipped {
        let projected = messages(&panel_projection(&read(&format!("locales/{tag}.ftl"))));
        assert!(projected.is_subset(&panel), "{tag}: the panel's messages are English's");
    }
}

#[test]
fn keys_are_read_from_their_consts() {
    assert_eq!(keys(r#"const A: Key = Key("a"); t(cx, Key("b-c"))"#).collect::<Vec<_>>(), ["a", "b-c"]);
}

#[test]
fn panel_ids_are_read_from_bare_t_calls() {
    let source = "t('a'); t(\"b-c\", { n: 1 }); s.split('-'); x.t('no'); t(id); sort('z'); t(\n    'd',\n    { n },\n)";
    assert_eq!(calls(source).collect::<Vec<_>>(), ["a", "b-c", "d"]);
}
