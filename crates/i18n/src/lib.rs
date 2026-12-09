//! The languages we ship and the catalogs. The app's own messages (`locales/`, embedded) answer its core domains as one
//! stack: the user's overrides, the language's file, English. Any other domain (a plugin's) answers only from its own
//! files, never from the app's.

mod android;
mod check;
mod languages;
mod pseudo;
mod sync;

use std::sync::LazyLock;

use fluent_bundle::{FluentArgs, FluentBundle, FluentResource, FluentValue};
use rust_embed::RustEmbed;
use unic_langid::LanguageIdentifier;

pub use android::{ANDROID, android_qualifier, android_strings};
pub use check::{Count, Coverage, OUTDATED, PANEL, TABLES, WAND, coverage, panel_projection};
pub use languages::{LANGUAGES, Language};
pub use sync::{changed, lock, sync};

/// Whole percent of English's messages that a shipped language has valid, worked out for all of them at the first
/// call: parsing each file is too much for a frame.
pub fn percent(tag: &str) -> Option<u32> {
    static PERCENTS: LazyLock<Vec<(&str, u32)>> = LazyLock::new(|| {
        let english = bundled("en").unwrap_or_default();
        let percent = |tag: &str| coverage(&english, &bundled(tag).unwrap_or_default()).percent();
        LANGUAGES.iter().map(|language| (language.tag, percent(language.tag))).collect()
    });
    PERCENTS.iter().find(|(shipped, _)| *shipped == tag).map(|&(_, percent)| percent)
}

/// `locales/`: `languages.json` and a `<tag>.ftl` per language; `en.lock` is the sync's.
#[derive(RustEmbed)]
#[folder = "../../locales/"]
#[exclude = "*.lock"]
struct Bundled;

/// The shipped Fluent source of `tag`, English's for `en`.
pub fn bundled(tag: &str) -> Option<String> {
    Bundled::get(&format!("{tag}.ftl")).map(|file| String::from_utf8_lossy(&file.data).replace("\r\n", "\n"))
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct Key(pub &'static str);

pub enum Arg<'a> {
    Str(&'a str),
    Num(f64),
}

impl<'a> From<&'a str> for Arg<'a> {
    fn from(text: &'a str) -> Self {
        Self::Str(text)
    }
}

macro_rules! numbers {
    ($($number:ty),*) => {$(
        impl From<$number> for Arg<'_> {
            fn from(number: $number) -> Self {
                Self::Num(number as f64)
            }
        }
    )*};
}

numbers!(f64, u32, u64, usize, i64);

type Bundle = FluentBundle<FluentResource>;

pub struct Catalog {
    language: Language,
    /// The domains the app's catalogs answer.
    core: Vec<String>,
    /// The overrides, then the language's file, then English.
    stack: Vec<Bundle>,
    /// Every other domain's bundles, the language's first, then English.
    domains: Vec<(String, Vec<Bundle>)>,
}

impl Catalog {
    /// `core`: the app's domain and each built-in source's, answered by the embedded `locales/`; `overrides`: Fluent
    /// sources over them, read by the caller, the first winning. `domains`: every other domain's files, a language tag
    /// and its source each. `pseudo` accents and stretches every message's own text, to find cuts and literals left.
    pub fn new<'a, S: AsRef<str> + 'a>(
        language: Language,
        pseudo: bool,
        core: impl IntoIterator<Item = &'a str>,
        overrides: &[&str],
        domains: impl IntoIterator<Item = (&'a str, &'a [(S, S)])>,
    ) -> Self {
        let english = Language::english().tag;
        let tags = if language.tag == english { vec![english] } else { vec![language.tag, english] };
        let shipped = tags.iter().filter_map(|tag| bundled(tag).map(|source| bundle(tag, &source, pseudo)));
        let stack = overrides.iter().map(|source| bundle(language.tag, source, pseudo)).chain(shipped).collect();
        let domains = domains
            .into_iter()
            .map(|(name, files)| {
                let source = |tag: &&str| {
                    files.iter().find(|(file, _)| file.as_ref() == *tag).map(|(_, source)| bundle(tag, source.as_ref(), pseudo))
                };
                (name.to_owned(), tags.iter().filter_map(source).collect())
            })
            .collect();
        Self { language, core: core.into_iter().map(str::to_owned).collect(), stack, domains }
    }

    pub fn language(&self) -> Language {
        self.language
    }

    /// A domain's message from the first layer that formats it whole (one lacking it or a variable it names falls to
    /// the next), else its key.
    pub fn text(&self, domain: &str, key: &str, args: &[(&str, Arg)]) -> String {
        let args: Option<FluentArgs> = (!args.is_empty()).then(|| args.iter().map(|(name, arg)| (*name, value(arg))).collect());
        let bundles = if self.core.iter().any(|core| core == domain) {
            &self.stack[..]
        } else {
            self.domains.iter().find(|(name, _)| name == domain).map_or(&[][..], |(_, bundles)| bundles)
        };
        for bundle in bundles {
            let Some(pattern) = bundle.get_message(key).and_then(|message| message.value()) else { continue };
            let mut errors = Vec::new();
            let text = bundle.format_pattern(pattern, args.as_ref(), &mut errors);
            if errors.is_empty() {
                return text.into_owned();
            }
        }
        key.to_owned()
    }
}

fn value<'a>(arg: &Arg<'a>) -> FluentValue<'a> {
    match *arg {
        Arg::Str(text) => text.into(),
        Arg::Num(number) => number.into(),
    }
}

fn bundle(tag: &str, source: &str, pseudo: bool) -> Bundle {
    let id: LanguageIdentifier = tag.parse().unwrap_or_default();
    let mut bundle = FluentBundle::new(vec![id]);
    // GPUI draws the isolation marks as boxes; no language we ship runs right to left.
    bundle.set_use_isolating(false);
    if pseudo {
        bundle.set_transform(Some(pseudo::stretch));
    }
    // A file that does not parse keeps the messages that do; `checks` parses every shipped file.
    let resource = FluentResource::try_new(source.to_owned()).unwrap_or_else(|(resource, _)| resource);
    bundle.add_resource(resource).ok();
    bundle
}

#[cfg(test)]
mod tests;
