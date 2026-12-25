//! WeMod's public Squirrel feed: the newest package of Wand.

use anyhow::{Context, Result, anyhow};
use model::{Failure, FailureKind};

const FEED: &str = "https://storage-cdn.wemod.com/app/releases/stable/";

/// A package of the feed.
#[derive(Clone, Debug, PartialEq)]
pub struct Release {
    pub label: String,
    pub(super) url: String,
    pub(super) version: Vec<u32>,
    pub(super) size: u64,
}

/// The feed's newest full package (blocking).
pub fn latest() -> Result<Release> {
    // A new query each time: the CDN keeps a repeated one for days, past its packages' removal.
    let now = crate::now().as_secs();
    let answer = fetch::get(&format!("{FEED}RELEASES?id=Wand&t={now}"), None)
        .context("Wand's release list")
        .context(Failure::new(FailureKind::Offline))?;
    if answer.status != 200 {
        return Err(anyhow!("Wand's release list answered {}", answer.status).context(Failure::new(FailureKind::Server)));
    }
    pick_latest(&String::from_utf8_lossy(&answer.body)).context("Wand's release list names no package")
}

/// `<SHA1> <file> <size>` per line: the full package of the highest version, by number (12.100 beats 12.76). A line
/// that does not read is skipped, and a delta is not a package.
fn pick_latest(feed: &str) -> Option<Release> {
    feed.lines().filter_map(release).max_by(|a, b| a.version.cmp(&b.version))
}

fn release(line: &str) -> Option<Release> {
    let mut words = line.trim_start_matches('\u{feff}').split_whitespace();
    let (Some(sha), Some(file), Some(size), None) = (words.next(), words.next(), words.next(), words.next()) else { return None };
    if sha.len() != 40 || !sha.bytes().all(|b| b.is_ascii_hexdigit()) {
        return None;
    }
    let label = file.strip_prefix("Wand-")?.strip_suffix("-full.nupkg")?;
    // The label names a folder: digits and dots only.
    if !label.bytes().all(|b| b.is_ascii_digit() || b == b'.') {
        return None;
    }
    let version = label.split('.').map(str::parse).collect::<Result<Vec<u32>, _>>().ok()?;
    let size = size.parse().ok().filter(|size| *size > 0)?;
    Some(Release { label: label.to_owned(), url: format!("{FEED}{file}"), version, size })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn line(file: &str) -> String {
        format!("0123456789ABCDEF0123456789ABCDEF01234567 {file} 1000\r\n")
    }

    #[test]
    fn the_newest_full_package_wins_by_number_and_deltas_and_bad_lines_are_skipped() {
        let feed = format!(
            "\u{feff}{}{}{}{}{}{}{}",
            line("Wand-12.76.0-full.nupkg"),
            line("Wand-12.100.0-full.nupkg"),
            line("Wand-12.101.0-delta.nupkg"),
            line("WeMod-13.0.0-full.nupkg"),
            "short line\r\nZZ Wand-99.0.0-full.nupkg 5\r\n",
            "0123456789ABCDEF0123456789ABCDEF01234567 Wand-98.0.0-full.nupkg many\r\n",
            line("Wand-12.9.0-full.nupkg"),
        );
        let found = pick_latest(&feed).unwrap();
        assert_eq!((&*found.label, found.size, found.url), ("12.100.0", 1000, format!("{FEED}Wand-12.100.0-full.nupkg")));
        assert_eq!(pick_latest("nothing readable\n"), None);
        assert_eq!(pick_latest(&line("Wand-1.0.0-beta-full.nupkg")), None, "a label that is not a number names no folder");
    }
}
