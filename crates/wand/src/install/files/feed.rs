//! WeMod's public Squirrel feed: the packages of Wand.

use anyhow::{Context, Result, anyhow, ensure};
use model::{Failure, FailureKind};

const FEED: &str = "https://storage-cdn.wemod.com/app/releases/stable/";

/// A package of the feed.
#[derive(Clone, Debug, PartialEq)]
pub struct Release {
    pub label: String,
    pub(super) url: String,
    version: Vec<u32>,
    pub(super) size: u64,
}

impl Release {
    pub fn version(&self) -> &[u32] {
        &self.version
    }

    #[cfg(test)]
    pub fn named(label: &str) -> Self {
        let version = label.split('.').map(|part| part.parse().unwrap()).collect();
        Self { label: label.to_owned(), url: String::new(), version, size: 1 }
    }
}

/// The feed names every package ever made, and its CDN keeps the last few.
const KEPT: usize = 4;

/// The packages that can be downloaded, newest first (blocking).
pub fn available() -> Result<Vec<Release>> {
    let mut newest = releases()?;
    newest.truncate(KEPT);
    newest.retain(|release| fetch::range(&release.url, 0, 1).is_ok_and(|answer| answer.status == 206));
    ensure!(!newest.is_empty(), "no package of Wand's release list can be downloaded");
    Ok(newest)
}

/// The feed's full packages, newest first.
fn releases() -> Result<Vec<Release>> {
    // A new query each time: the CDN keeps a repeated one for days, past its packages' removal.
    let now = crate::now().as_secs();
    let answer = fetch::get(&format!("{FEED}RELEASES?id=Wand&t={now}"), None)
        .context("Wand's release list")
        .context(Failure::new(FailureKind::Offline))?;
    if answer.status != 200 {
        return Err(anyhow!("Wand's release list answered {}", answer.status).context(Failure::new(FailureKind::Server)));
    }
    Ok(newest_first(&String::from_utf8_lossy(&answer.body)))
}

/// `<SHA1> <file> <size>` per line: the full packages by number (12.100 beats 12.76). A line that does not read is
/// skipped, and a delta is not a package.
fn newest_first(feed: &str) -> Vec<Release> {
    let mut releases: Vec<Release> = feed.lines().filter_map(release).collect();
    releases.sort_by(|a, b| b.version.cmp(&a.version));
    releases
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
    fn full_packages_come_newest_first_by_number_and_deltas_and_bad_lines_are_skipped() {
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
        let found = newest_first(&feed);
        assert_eq!(found.iter().map(|release| &*release.label).collect::<Vec<_>>(), ["12.100.0", "12.76.0", "12.9.0"]);
        assert_eq!((found[0].size, &found[0].url), (1000, &format!("{FEED}Wand-12.100.0-full.nupkg")));
        assert_eq!(newest_first("nothing readable\n"), []);
        assert_eq!(newest_first(&line("Wand-1.0.0-beta-full.nupkg")), [], "a label that is not a number names no folder");
    }
}
