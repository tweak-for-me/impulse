//! The app's texts in the user's language: the `Texts` global over the catalogs, set by `Settings`.

use std::{
    cell::RefCell,
    env,
    hash::{Hash, Hasher},
    ops::Range,
    sync::{
        Arc,
        atomic::{AtomicU64, Ordering},
    },
};

use chrono::Datelike;
use gpui_kit::{App, Global, SharedString};
use i18n::{Arg, Catalog, Key, Language};
use model::{Failure, FailureKind, Files, Locale, SourceId, Text};
use rustc_hash::{FxHashMap, FxHasher};

use super::key;

const APP: &str = SourceId::APP;

pub struct Texts {
    catalog: Catalog,
    // What sources are asked in: the language's tag.
    locale: Locale,
    // Bumped on every commit so caches keyed on `revision` drop stale overrides after a reload.
    revision: u64,
    // The overrides' `panel-*` share: all the remote panel needs of them, cut once here.
    panel: Vec<String>,
    // Messages without arguments by domain, each made once per language.
    made: RefCell<FxHashMap<String, FxHashMap<Arc<str>, SharedString>>>,
    // Messages with arguments by a hash of key and arguments, checked against the copy kept, so a redraw formats nothing.
    formatted: RefCell<FxHashMap<u64, (Made, SharedString)>>,
}

/// A message's key and arguments, owned.
#[derive(PartialEq)]
struct Made {
    key: &'static str,
    args: Vec<(String, Owned)>,
}

#[derive(PartialEq)]
enum Owned {
    Str(String),
    Num(u64),
}

/// Bounds the formatted messages kept; past it they are made again.
const FORMATTED: usize = 1024;

impl Global for Texts {}

static NEXT_REVISION: AtomicU64 = AtomicU64::new(1);

impl Texts {
    /// The app's catalogs answer its own domain and each source with none of its own (`None`); every other source's
    /// under its id. `overrides` are pre-read Fluent sources layered before the language's shipped file.
    pub fn new(language: Language, overrides: &[&str], sources: &[(SourceId, Option<Files>)]) -> Self {
        // `IMPULSE_LOCALE=pseudo` in a debug build shows cuts and English left in the code.
        let pseudo = cfg!(debug_assertions) && env::var_os("IMPULSE_LOCALE").is_some_and(|value| value == "pseudo");
        let core = [APP].into_iter().chain(sources.iter().filter(|(_, files)| files.is_none()).map(|(id, _)| id.as_str()));
        let domains = sources.iter().filter_map(|(id, files)| files.as_ref().map(|files| (id.as_str(), &files[..])));
        let (locale, revision, made, formatted) =
            (Locale::new(language.tag), NEXT_REVISION.fetch_add(1, Ordering::Relaxed), RefCell::default(), RefCell::default());
        let panel = overrides.iter().map(|source| i18n::panel_projection(source)).filter(|share| !share.is_empty()).collect();
        Self { catalog: Catalog::new(language, pseudo, core, overrides, domains), locale, revision, panel, made, formatted }
    }

    pub fn revision(&self) -> u64 {
        self.revision
    }

    pub fn language(&self) -> Language {
        self.catalog.language()
    }

    pub fn panel_layers(&self) -> &[String] {
        &self.panel
    }

    fn made(&self, domain: &str, key: &str) -> SharedString {
        let mut made = self.made.borrow_mut();
        if let Some(text) = made.get(domain).and_then(|keys| keys.get(key)) {
            return text.clone();
        }
        let text: SharedString = self.catalog.text(domain, key, &[]).into();
        made.entry(domain.to_owned()).or_default().insert(key.into(), text.clone());
        text
    }

    fn formatted(&self, key: Key, args: &[(&str, Arg)]) -> SharedString {
        let mut hasher = FxHasher::default();
        key.0.hash(&mut hasher);
        for (name, arg) in args {
            name.hash(&mut hasher);
            match arg {
                Arg::Str(text) => text.hash(&mut hasher),
                Arg::Num(number) => number.to_bits().hash(&mut hasher),
            }
        }
        let hash = hasher.finish();
        let same = |made: &Made| {
            made.key == key.0
                && made.args.len() == args.len()
                && made.args.iter().zip(args).all(|((name, kept), (given, arg))| {
                    name == given
                        && match (kept, arg) {
                            (Owned::Str(kept), Arg::Str(text)) => kept == text,
                            (Owned::Num(kept), Arg::Num(number)) => *kept == number.to_bits(),
                            _ => false,
                        }
                })
        };
        let mut formatted = self.formatted.borrow_mut();
        if let Some((_, text)) = formatted.get(&hash).filter(|(made, _)| same(made)) {
            return text.clone();
        }
        if formatted.len() >= FORMATTED {
            formatted.clear();
        }
        let text: SharedString = self.catalog.text(APP, key.0, args).into();
        let owned = |arg: &Arg| match arg {
            Arg::Str(text) => Owned::Str((*text).to_owned()),
            Arg::Num(number) => Owned::Num(number.to_bits()),
        };
        let made = Made { key: key.0, args: args.iter().map(|(name, arg)| ((*name).to_owned(), owned(arg))).collect() };
        formatted.insert(hash, (made, text.clone()));
        text
    }

    fn digits(&self, printed: &str) -> String {
        let (group, decimal) = (self.made(APP, key::NUMBER_GROUP.0), self.made(APP, key::NUMBER_DECIMAL.0));
        let mut out = String::with_capacity(printed.len() + 2);
        for mark in printed.chars() {
            match mark {
                ',' => out.push_str(&group),
                '.' => out.push_str(&decimal),
                digit => out.push(digit),
            }
        }
        out
    }
}

/// The language content is asked in.
pub fn content_locale(cx: &App) -> Locale {
    cx.global::<Texts>().locale.clone()
}

pub fn t(cx: &App, key: Key) -> SharedString {
    cx.global::<Texts>().made(APP, key.0)
}

/// A message with arguments, formatted once per distinct arguments.
pub fn tf(cx: &App, key: Key, args: &[(&str, Arg)]) -> SharedString {
    cx.global::<Texts>().formatted(key, args)
}

pub fn played(secs: u64, cx: &App) -> SharedString {
    match secs {
        0..3600 => tf(cx, key::TRAINER_PLAYED_MIN, &[("count", Arg::Num((secs / 60) as f64))]),
        _ => {
            let hours = secs as f64 / 3600.;
            tf(cx, key::TRAINER_PLAYED_HOURS, &[("hours", Arg::Str(&digits(cx, &format!("{hours:.1}")))), ("count", Arg::Num(hours))])
        }
    }
}

/// `2 h 10 min`.
pub fn spent(cx: &App, secs: u64) -> SharedString {
    let (hours, minutes) = (secs / 3600, secs / 60 % 60);
    let args = [("hours", Arg::Num(hours as f64)), ("minutes", Arg::Num(minutes as f64))];
    tf(cx, if hours > 0 { key::SPENT_HOURS } else { key::SPENT_MINUTES }, &args)
}

/// A Unix time as one remembers it: today, yesterday, its day.
pub fn lately(cx: &App, secs: u64) -> Option<SharedString> {
    match days_since(secs)? {
        ..=0 => Some(t(cx, key::TODAY)),
        1 => Some(t(cx, key::YESTERDAY)),
        _ => day(cx, secs),
    }
}

/// Where `folded`, a range of `text` in lower case, is in `text` itself: lowercasing can change the length of what is before
/// or inside it.
pub fn unfolded(text: &str, folded: Range<usize>) -> Option<Range<usize>> {
    let (mut before, mut from) = (0, None);
    for (at, ch) in text.char_indices() {
        before += ch.to_lowercase().map(char::len_utf8).sum::<usize>();
        if before > folded.start {
            from.get_or_insert(at);
        }
        if before >= folded.end {
            return Some(from?..at + ch.len_utf8());
        }
    }
    None
}

/// The same inside a sentence, with today's hour.
pub fn lately_said(cx: &App, secs: u64) -> Option<SharedString> {
    let then = std::time::UNIX_EPOCH + std::time::Duration::from_secs(secs);
    match days_since(secs)? {
        ..=0 => Some(tf(cx, key::LATELY_TODAY, &[("time", Arg::Str(&clock(then)))])),
        1 => Some(t(cx, key::LATELY_YESTERDAY)),
        _ => day(cx, secs),
    }
}

fn days_since(secs: u64) -> Option<i64> {
    let then = journal::local(chrono::DateTime::from_timestamp(secs.try_into().ok()?, 0)?).date_naive();
    Some(journal::local(chrono::Utc::now()).date_naive().signed_duration_since(then).num_days())
}

/// A moment of today, on the log's clock.
pub fn clock(at: std::time::SystemTime) -> String {
    journal::local(at.into()).format("%H:%M").to_string()
}

/// A Unix time's day in the local calendar.
pub fn day(cx: &App, secs: u64) -> Option<SharedString> {
    let day = journal::local(chrono::DateTime::from_timestamp(secs.try_into().ok()?, 0)?);
    // The year as text: a number would take the language's thousands mark.
    let year = day.year().to_string();
    let args = [("day", Arg::Num(day.day().into())), ("month", Arg::Num(day.month().into())), ("year", Arg::Str(&year))];
    Some(tf(cx, key::DAY, &args))
}

/// `3`, `0.5`, `0.25`: the value's own decimals, four at most, so a field left as shown sends nothing.
pub fn number(value: f64) -> String {
    let text = format!("{value:.4}");
    match text.trim_end_matches('0').trim_end_matches('.') {
        "-0" => "0".to_owned(),
        text => text.to_owned(),
    }
}

/// What follows a number of metres, with its space.
pub fn metre(cx: &App) -> String {
    const NUMBER: &str = "\0";
    let worded = tf(cx, key::OVERLAY_NEARBY_METRES, &[("n", Arg::Str(NUMBER))]);
    worded.split_once(NUMBER).map_or_else(String::new, |(_, unit)| unit.replace(' ', "\u{a0}"))
}

/// A number as Rust prints it (`,` between thousands, `.` before decimals) with the language's marks.
pub fn digits(cx: &App, printed: &str) -> String {
    cx.global::<Texts>().digits(printed)
}

const UNITS: [Key; 5] =
    [key::RESOURCES_BYTES, key::RESOURCES_KILOBYTES, key::RESOURCES_MEGABYTES, key::RESOURCES_GIGABYTES, key::RESOURCES_TERABYTES];

/// A size worded: the number with the language's marks, the unit from the catalog.
pub fn sized(cx: &App, bytes: u64) -> SharedString {
    let (number, unit) = size(bytes);
    tf(cx, UNITS[unit], &[("size", Arg::Str(&digits(cx, &number)))])
}

fn size(bytes: u64) -> (String, usize) {
    let (mut value, mut unit) = (bytes as f64, 0);
    while value >= 1024. && unit < UNITS.len() - 1 {
        value /= 1024.;
        unit += 1;
    }
    let number = if unit == 0 || value >= 10. { format!("{value:.0}") } else { format!("{value:.1}") };
    (number, unit)
}

/// `key`'s message as shipped in English, lower case, for a search to find it by in any language; empty in English.
pub fn english(cx: &App, key: Key) -> String {
    english_of(cx, &app_text(key))
}

/// `text` as shipped in English, as `english` gives it; empty for content as given or with arguments.
pub fn english_of(cx: &App, text: &Text) -> String {
    let Text::Key { domain, key, args } = text else { return String::new() };
    let english = args.is_empty().then(|| cx.global::<Texts>().catalog.english(domain.as_str(), key)).flatten();
    english.map(|english| english.to_lowercase()).unwrap_or_default()
}

/// The app's own message as a `Text`, for what a source would say.
pub fn app_text(key: Key) -> Text {
    Text::app(key.0)
}

pub fn text(cx: &App, text: &Text) -> SharedString {
    match text {
        Text::Plain(plain) => plain.clone().into(),
        Text::Key { domain, key, args } if args.is_empty() => cx.global::<Texts>().made(domain.as_str(), key),
        Text::Key { domain, key, args } => {
            let args: Vec<(&str, Arg)> = args
                .iter()
                .map(|(name, arg)| match arg {
                    model::Arg::Str(value) => (&**name, Arg::Str(value)),
                    model::Arg::Num(value) => (&**name, Arg::Num(*value)),
                })
                .collect();
            cx.global::<Texts>().catalog.text(domain.as_str(), key, &args).into()
        }
    }
}

/// A message whose `why` is the failure, worded.
pub fn failed(cx: &App, key: Key, failure: &Failure) -> SharedString {
    tf(cx, key, &[("why", Arg::Str(&why(cx, failure)))])
}

/// What went wrong: the source's words, else its kind's.
pub fn said(cx: &App, failure: &Failure) -> SharedString {
    failure.message.as_ref().map_or_else(|| t(cx, kind(failure.kind)), |message| text(cx, message))
}

/// What went wrong and, for a missing setting, where to fix it.
pub fn why(cx: &App, failure: &Failure) -> SharedString {
    match (failure.kind, &failure.message) {
        (FailureKind::SetupNeeded, Some(_)) => tf(cx, key::FAILURE_PLACE, &[("why", Arg::Str(&said(cx, failure)))]),
        _ => said(cx, failure),
    }
}

fn kind(kind: FailureKind) -> Key {
    match kind {
        FailureKind::Offline => key::FAILURE_OFFLINE,
        FailureKind::Server => key::FAILURE_SERVER,
        FailureKind::NoBrowser => key::FAILURE_NO_BROWSER,
        FailureKind::SignedOut => key::FAILURE_SIGNED_OUT,
        FailureKind::Full => key::FAILURE_FULL,
        FailureKind::NotFound => key::FAILURE_NOT_FOUND,
        FailureKind::Unsupported => key::FAILURE_UNSUPPORTED,
        FailureKind::SetupNeeded => key::FAILURE_SETUP_NEEDED,
        FailureKind::GameNotFound => key::FAILURE_GAME_NOT_FOUND,
        FailureKind::LaunchFailed => key::FAILURE_LAUNCH_FAILED,
        FailureKind::NotStarted => key::FAILURE_NOT_STARTED,
        FailureKind::NotRunning => key::FAILURE_NOT_RUNNING,
        FailureKind::ExternalLaunch => key::FAILURE_EXTERNAL_LAUNCH,
        FailureKind::GameExited => key::FAILURE_GAME_EXITED,
        FailureKind::Refused => key::FAILURE_REFUSED,
        FailureKind::Elevation => key::FAILURE_ELEVATED,
        FailureKind::Protected => key::FAILURE_PROTECTED,
        FailureKind::Architecture { needs_x64: true } => key::FAILURE_NEEDS_64,
        FailureKind::Architecture { needs_x64: false } => key::FAILURE_NEEDS_32,
        FailureKind::LoadFailed => key::FAILURE_LOAD_FAILED,
        FailureKind::TrainerFailed => key::FAILURE_TRAINER_FAILED,
        FailureKind::Cleanup => key::RUN_UNSTOPPED,
        FailureKind::Restart => key::FAILURE_RESTART,
        FailureKind::Internal => key::FAILURE_INTERNAL,
    }
}

#[cfg(test)]
mod tests {
    use i18n::{Arg, Language};

    use super::{APP, Texts, key, number};

    fn texts(tag: &str) -> Texts {
        Texts::new(Language::find(tag).unwrap(), &[], &[])
    }

    #[test]
    fn a_value_prints_its_own_decimals_up_to_four() {
        assert_eq!([3., 0.5, 0.25, -1.5, 100., 0.1 + 0.2, -0.].map(number), ["3", "0.5", "0.25", "-1.5", "100", "0.3", "0"]);
    }

    #[test]
    fn an_override_goes_to_the_panel_as_its_panel_messages_only() {
        let source = "close = Custom Close\npanel-brand = Custom Brand\n";
        let texts = Texts::new(Language::find("en").unwrap(), &[source, "close = Only the app\n"], &[]);
        assert_eq!(texts.panel_layers(), ["panel-brand = Custom Brand\n"]);
    }

    #[test]
    fn disk_overrides_win_over_shipped_and_fall_back_on_missing() {
        let texts = Texts::new(Language::find("en").unwrap(), &["close = Custom Close\n"], &[]);
        assert_eq!(texts.made(APP, key::CLOSE.0).as_ref(), "Custom Close");
        assert_eq!(texts.made(APP, key::OFF.0).as_ref(), "Off");
    }

    #[test]
    fn japanese_formats_session_counts_with_the_same_wording() {
        let texts = texts("ja");
        assert_eq!(texts.formatted(key::TRAINER_SESSIONS, &[("count", Arg::Num(1.))]).as_ref(), "1 セッション");
        assert_eq!(texts.formatted(key::TRAINER_SESSIONS, &[("count", Arg::Num(3.))]).as_ref(), "3 セッション");
        assert_eq!(texts.digits("3,645 1.5"), "3,645 1.5");
    }

    #[test]
    fn a_number_takes_the_language_marks() {
        assert_eq!(texts("en").digits("3,645 1.5"), "3,645 1.5");
        assert_eq!(texts("zh-CN").digits("3,645 1.5"), "3,645 1.5");
        assert_eq!(texts("zh-TW").digits("3,645 1.5"), "3,645 1.5");
        assert_eq!(texts("fr").digits("3,645 1.5"), "3\u{a0}645 1,5");
        assert_eq!(texts("de").digits("3,645 1.5"), "3.645 1,5");
        assert_eq!(texts("es").digits("3,645 1.5"), "3.645 1,5");
        assert_eq!(texts("it").digits("3,645 1.5"), "3.645 1,5");
        assert_eq!(texts("pt-BR").digits("3,645 1.5"), "3.645 1,5");
        assert_eq!(texts("pl").digits("3,645 1.5"), "3\u{a0}645 1,5");
        assert_eq!(texts("tr").digits("3,645 1.5"), "3.645 1,5");
        assert_eq!(texts("ru").digits("3,645 1.5"), "3\u{a0}645 1,5");
        assert_eq!(texts("uk").digits("3,645 1.5"), "3\u{a0}645 1,5");
    }

    #[test]
    fn a_message_is_made_again_only_for_other_arguments() {
        let texts = texts("en");
        let made = |count: f64| texts.formatted(key::TRAINER_MODS, &[("count", Arg::Num(count))]);
        assert_eq!(made(28.).as_ref(), "28 mods");
        assert_eq!(made(28.).as_ref(), "28 mods");
        assert_eq!(made(3.).as_ref(), "3 mods");
        assert_eq!(texts.formatted.borrow().len(), 2);
    }

    #[test]
    fn sizes_read_like_a_file_manager() {
        let sizes = [0, 900, 1536, 5 << 20, 121 << 20, 3 << 30, 2 << 40].map(super::size);
        assert_eq!(
            sizes.map(|(number, unit)| (number, unit)),
            [("0", 0), ("900", 0), ("1.5", 1), ("5.0", 2), ("121", 2), ("3.0", 3), ("2.0", 4)].map(|(n, u)| (n.to_owned(), u))
        );
    }
}
