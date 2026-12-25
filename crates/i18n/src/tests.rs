use super::{languages::closest, *};

const PLUGIN: &[(&str, &str)] = &[
    ("en", "title = Settings\nplayed = { $hours ->\n    [one] { $hours } hour\n   *[other] { $hours } hours\n}\n"),
    ("xx", "title = Réglages\n"),
];

fn xx() -> Language {
    Language { tag: "xx", ..Language::english() }
}

fn find(tag: &str) -> Language {
    Language::find(tag).unwrap()
}

#[test]
fn a_message_falls_back_to_english_then_to_its_key() {
    let catalog = Catalog::new(xx(), false, [], &[], [("plugin", PLUGIN)]);
    assert_eq!(catalog.text("plugin", "title", &[]), "Réglages");
    assert_eq!(catalog.text("plugin", "played", &[("hours", Arg::Num(3.))]), "3 hours");
    assert_eq!(catalog.text("plugin", "gone", &[]), "gone");
    assert_eq!(catalog.text("other", "title", &[]), "title");
}

#[test]
fn a_message_that_cannot_format_falls_back_to_english_then_to_its_key() {
    const LEVEL: &[(&str, &str)] = &[("en", "level = Level { $name }\n"), ("xx", "level = Stufe { $name }\n")];
    let catalog = Catalog::new(xx(), false, [], &[], [("plugin", LEVEL)]);
    assert_eq!(catalog.text("plugin", "level", &[("name", Arg::Str("Ann"))]), "Stufe Ann");
    assert_eq!(catalog.text("plugin", "level", &[("other", Arg::Str("Ann"))]), "level");
    const PARTIAL: &[(&str, &str)] = &[("en", "level = Level\n"), ("xx", "level = Stufe { $name }\n")];
    let catalog = Catalog::new(xx(), false, [], &[], [("plugin", PARTIAL)]);
    assert_eq!(catalog.text("plugin", "level", &[]), "Level");
}

#[test]
fn the_core_domains_share_the_app_catalog_and_a_plugin_never_reads_it() {
    let catalog = Catalog::new(find("fr"), false, ["app", "wand"], &[], [("plugin", PLUGIN)]);
    assert_eq!(catalog.text("app", "settings", &[]), "Paramètres");
    assert_ne!(catalog.text("wand", "wand-folder", &[]), "wand-folder");
    assert_eq!(catalog.text("plugin", "settings", &[]), "settings", "no fall into the app's messages");
}

#[test]
fn an_override_wins_and_one_that_cannot_format_falls_through() {
    let overrides = ["settings = Mes réglages\non = { $broken }\n"];
    let catalog = Catalog::new(find("fr"), false, ["app"], &overrides, PLUGINS_NONE);
    assert_eq!(catalog.text("app", "settings", &[]), "Mes réglages");
    assert_ne!(catalog.text("app", "on", &[]), "on", "the shipped file answers instead");
}

const PLUGINS_NONE: [(&str, &[(&str, &str)]); 0] = [];

#[test]
fn english_is_the_shipped_message_past_overrides_and_none_in_english() {
    let overrides = ["settings = Mes réglages\n"];
    let catalog = Catalog::new(find("fr"), false, ["app"], &overrides, PLUGINS_NONE);
    assert_eq!(catalog.english("app", "settings").as_deref(), Some("Settings"));
    assert_eq!(catalog.english("app", "gone"), None);
    assert_eq!(Catalog::new(Language::english(), false, ["app"], &[], PLUGINS_NONE).english("app", "settings"), None);
    let domain = Catalog::new(xx(), false, [], &[], [("plugin", PLUGIN)]);
    assert_eq!(domain.english("plugin", "title").as_deref(), Some("Settings"), "a source's domain too");
    let no_english = Catalog::new(xx(), false, [], &[], [("plugin", &PLUGIN[1..])]);
    assert_eq!(no_english.english("plugin", "title"), None, "its own language is no English");
}

#[test]
fn plurals_follow_the_number() {
    let catalog = Catalog::new(Language::english(), false, [], &[], [("plugin", PLUGIN)]);
    assert_eq!(catalog.text("plugin", "played", &[("hours", Arg::Num(1.))]), "1 hour");
    assert_eq!(catalog.text("plugin", "played", &[("hours", Arg::Num(1.5))]), "1.5 hours");
}

#[test]
fn french_plurals_count_zero_as_one() {
    const MODS: &[(&str, &str)] = &[("fr", "mods = { $count ->\n    [one] { $count } mod\n   *[other] { $count } mods\n}\n")];
    let catalog = Catalog::new(find("fr"), false, [], &[], [("plugin", MODS)]);
    assert_eq!(catalog.text("plugin", "mods", &[("count", Arg::Num(0.))]), "0 mod");
    assert_eq!(catalog.text("plugin", "mods", &[("count", Arg::Num(2.))]), "2 mods");
}

#[test]
fn the_pseudo_locale_stretches_the_message_but_not_its_arguments() {
    const HELLO: &[(&str, &str)] = &[("en", "hello = Hi { $name }!\n")];
    let catalog = Catalog::new(Language::english(), true, [], &[], [("plugin", HELLO)]);
    assert_eq!(catalog.text("plugin", "hello", &[("name", Arg::Str("Ann"))]), "[Hî ~]Ann[!]");
}

#[test]
fn a_system_tag_matches_ours_by_language_then_script() {
    let tag = |tag: &str| closest(tag).map(|language| language.tag);
    assert_eq!(tag("en-GB"), Some("en"));
    assert_eq!(tag("EN_us"), Some("en"));
    assert_eq!(tag("fr-CA"), Some("fr"));
    assert_eq!(tag("pt-PT"), Some("pt-BR"));
    assert_eq!(tag("uk-UA"), Some("uk"));
    assert_eq!(tag("zh"), Some("zh-CN"));
    assert_eq!(tag("zh-CN"), Some("zh-CN"));
    assert_eq!(tag("zh-Hans"), Some("zh-CN"));
    assert_eq!(tag("zh-Hans-CN"), Some("zh-CN"));
    assert_eq!(tag("zh-SG"), Some("zh-CN"));
    assert_eq!(tag("zh-TW"), Some("zh-TW"));
    assert_eq!(tag("zh_TW"), Some("zh-TW"));
    assert_eq!(tag("zh-Hant"), Some("zh-TW"));
    assert_eq!(tag("zh-Hant-TW"), Some("zh-TW"));
    assert_eq!(tag("zh-HK"), Some("zh-TW"));
    assert_eq!(tag("zh-MO"), Some("zh-TW"));
    assert_eq!(tag("ja-JP"), Some("ja"));
    assert_eq!(tag("JA_jp"), Some("ja"));
    assert_eq!(tag("th-TH"), Some("th"));
    assert_eq!(tag("xx-YY"), None);
}

#[test]
fn every_shipped_language_has_its_file_and_english_comes_first() {
    assert_eq!(LANGUAGES[0].tag, "en");
    for language in LANGUAGES.iter() {
        assert!(bundled(language.tag).is_some(), "locales/{}.ftl", language.tag);
        assert!(!language.fonts.is_empty(), "{}: a font", language.tag);
    }
    let own: Vec<_> = LANGUAGES.iter().filter(|language| language.needs_font()).map(|language| language.tag).collect();
    assert_eq!(own, ["zh-CN", "zh-TW", "ja", "ko", "ru", "uk", "hi"]);
}

#[test]
fn coverage_counts_what_a_translation_lacks_breaks_and_adds() {
    let english = "a = A\nb = B { $n }\npanel-c = C\nwand-d = D\n-term = T\n";
    let ftl = "a = Ä\nb = B { $m }\npanel-c = { a }\nx = X\n";
    let coverage = coverage(english, ftl);
    assert_eq!(coverage.all, Count { total: 4, valid: 1, missing: 1, extra: 1, broken: 2, outdated: 0 });
    assert_eq!(coverage.panel, Count { total: 1, broken: 1, ..Count::default() });
    assert_eq!(coverage.wand, Count { total: 1, missing: 1, ..Count::default() });
    assert_eq!(coverage.percent(), 25);
    assert_eq!(coverage.problems.len(), 3, "{:?}", coverage.problems);
}

#[test]
fn a_repeated_empty_or_dangling_message_is_broken() {
    let english = "a = A\nb = B\nc = C\n";
    let coverage = coverage(english, "a = A\na = A2\nb = { \"\" }\nc = { a.gone }\n");
    assert_eq!(coverage.all.broken, 3, "{:?}", coverage.problems);
    assert!(coverage.problems.iter().any(|problem| problem.contains("twice")));
    assert!(coverage.problems.iter().any(|problem| problem.contains("a.gone")));
}

#[test]
fn a_panel_term_names_only_the_panel() {
    let english = "settings = S\npanel-brand = { -panel-brand }\n-panel-brand = B\n";
    let coverage = coverage(english, "settings = S\npanel-brand = { -panel-brand }\n-panel-brand = { settings }\n");
    assert_eq!(coverage.problems, ["-panel-brand: names settings, outside the panel"]);
}

#[test]
fn the_panel_projection_keeps_only_its_messages() {
    let ftl =
        "## Page\npage = P\npanel-count = { $count ->\n    [one] one\n   *[other] many\n}\n# note\nwand-x = W\n-panel-brand = Impulse\n";
    assert_eq!(panel_projection(ftl), "panel-count = { $count ->\n    [one] one\n   *[other] many\n}\n-panel-brand = Impulse\n");
}

#[test]
fn the_shipped_files_are_whole_against_english() {
    let english = bundled("en").unwrap();
    let own = coverage(&english, &english);
    assert!(own.problems.is_empty() && own.all.valid == own.all.total, "{:?}", own.problems);
    for language in LANGUAGES.iter() {
        let coverage = coverage(&english, &bundled(language.tag).unwrap());
        assert!(coverage.problems.is_empty(), "{}: {:?}", language.tag, coverage.problems);
    }
}

#[test]
fn every_shipped_language_has_a_percent_and_english_is_whole() {
    assert_eq!(percent("en"), Some(100));
    assert!(LANGUAGES.iter().all(|language| percent(language.tag).is_some_and(|percent| percent <= 100)));
    assert_eq!(percent("xx"), None);
}
