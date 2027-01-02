//! A `CHANGELOG.md` cut into its versions.

use std::cmp::Ordering;

use model::market::{Day, later, version};

/// What one version changed.
#[derive(Clone, Debug, PartialEq)]
pub struct Changes {
    /// As its heading has it.
    pub version: String,
    pub date: Option<Day>,
    /// Markdown.
    pub text: String,
}

/// The versions of `text`, as it lists them: a heading with a version in it opens one, and a deeper heading stays inside.
pub fn split(text: &str) -> Vec<Changes> {
    let mut all: Vec<Changes> = Vec::new();
    let (mut level, mut fenced, mut inside) = (usize::MAX, false, false);
    for line in text.lines() {
        fenced ^= line.trim_start().starts_with("```");
        let depth = line.bytes().take_while(|&b| b == b'#').count();
        let heading = if fenced || !(1..=6).contains(&depth) { None } else { line[depth..].strip_prefix(' ') };
        let opens = heading.filter(|_| depth <= level);
        if let Some((version, date)) = opens.and_then(title) {
            (level, inside) = (depth, true);
            all.push(Changes { version, date, text: String::new() });
        } else if let Some(changes) = all.last_mut().filter(|_| inside) {
            if opens.is_some() {
                inside = false;
                continue;
            }
            changes.text.push_str(line);
            changes.text.push('\n');
        }
    }
    all.iter_mut().for_each(|changes| changes.text = changes.text.trim().to_owned());
    all
}

/// The version and the date of `## [1.2.0] - 2026-12-28`, `## v1.2.0 (2026-12-28)` and the like.
fn title(heading: &str) -> Option<(String, Option<Day>)> {
    let mut words = heading.split_whitespace().map(|word| word.trim_matches(|c: char| !c.is_alphanumeric()));
    let named = |word: &&str| {
        let number = word.strip_prefix('v').unwrap_or(word);
        number.contains('.') && version(number).is_some()
    };
    let found = words.find(|word| named(word))?;
    let number = found.strip_prefix('v').unwrap_or(found);
    Some((number.to_owned(), words.find_map(|word| serde_json::from_value(word.into()).ok())))
}

/// What is new after `from` up to `to`.
pub fn between<'a>(all: &'a [Changes], from: &str, to: &str) -> Vec<&'a Changes> {
    let new = |changes: &&Changes| later(&changes.version, from) == Ordering::Greater && later(&changes.version, to) != Ordering::Greater;
    all.iter().filter(new).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    const LOG: &str = "# Changelog\n\nAll of it.\n\n## [Unreleased]\n- soon\n\n## [1.2.0] - 2026-12-28\n### Added\n- a dock\n\n```\n## 9.9.9\n```\n\n## v1.1.0 (2026-11-02)\n- faster\n## 1.0.0\n## Links\n- none\n";

    #[test]
    fn each_heading_with_a_version_opens_one_and_a_fence_does_not() {
        let all = split(LOG);
        assert_eq!(all.iter().map(|changes| changes.version.as_str()).collect::<Vec<_>>(), ["1.2.0", "1.1.0", "1.0.0"]);
        assert_eq!(all[0].date, Some(Day { year: 2026, month: 12, day: 28 }));
        assert_eq!(all[0].text, "### Added\n- a dock\n\n```\n## 9.9.9\n```");
        assert_eq!((all[1].date.map(|day| day.month), all[1].text.as_str(), all[2].text.as_str()), (Some(11), "- faster", ""));
    }

    #[test]
    fn versions_without_a_changelog_give_nothing() {
        assert_eq!(split("just words\n## Notes\nmore 1.2.3"), []);
    }

    #[test]
    fn an_update_shows_what_came_after_the_version_in_place() {
        let all = split(LOG);
        let versions = |from, to| between(&all, from, to).iter().map(|changes| changes.version.as_str()).collect::<Vec<_>>();
        assert_eq!(versions("1.0.0", "1.2.0"), ["1.2.0", "1.1.0"]);
        assert_eq!(versions("1.1.0", "1.1.0"), Vec::<&str>::new());
    }
}
