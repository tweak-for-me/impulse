//! The release feed: a GitHub-shaped JSON array (Gitea, Forgejo and a static copy answer alike), reduced to the
//! releases that can be installed.

use std::{fmt, time::Duration};

use anyhow::{Result, bail, ensure};
use semver::Version;
use serde::{Deserialize, Serialize};

/// The portable executable, the asset of releases up to 0.9.0. Builds up to 0.8.1 look only for it.
const ASSET: &str = "Impulse.exe";
/// The executable zipped, a shorter download: preferred when its digest is good.
const ASSET_ZIP: &str = "Impulse.zip";
/// A feed is read for its newest entries and a bounded text of each: the answer is kept on disk and parsed on a thread
/// that must not stall.
const MAX_RELEASES: usize = 30;
const MAX_NOTES: usize = 16 << 10;

/// Which releases are offered. A pre-release is a tag with a semver suffix (`v1.30.1-pre`) or one the host marks.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Channel {
    #[default]
    Stable,
    /// Pre-releases and releases, whichever is newer.
    Pre,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Release {
    pub version: Version,
    pub pre: bool,
    /// `YYYY-MM-DD`.
    pub date: String,
    /// Markdown, the release page's text.
    pub notes: String,
    pub url: String,
    /// Lowercase hex, of the asset at `url`.
    pub sha256: String,
    /// The asset is `Impulse.zip`, not `Impulse.exe`. Absent from an update.json an older build wrote.
    #[serde(default)]
    pub zip: bool,
}

#[derive(Deserialize)]
struct Raw {
    tag_name: String,
    #[serde(default)]
    draft: bool,
    #[serde(default)]
    prerelease: bool,
    body: Option<String>,
    published_at: Option<String>,
    #[serde(default)]
    assets: Vec<Asset>,
}

#[derive(Deserialize)]
struct Asset {
    name: String,
    browser_download_url: String,
    digest: Option<String>,
}

impl Asset {
    /// `None` without a valid digest and a secure address: nothing unverified is ever offered.
    fn file(self) -> Option<File> {
        let sha256 = self.digest?.strip_prefix("sha256:")?.to_ascii_lowercase();
        let digest = sha256.len() == 64 && sha256.bytes().all(|byte| byte.is_ascii_hexdigit());
        (digest && secure(&self.browser_download_url)).then_some(File { name: self.name, url: self.browser_download_url, sha256 })
    }
}

/// A release's asset that can be verified.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct File {
    pub name: String,
    pub url: String,
    /// Lowercase hex.
    pub sha256: String,
}

/// A release of any repository of ours, as its feed lists it.
pub struct Listed {
    pub version: Version,
    pub pre: bool,
    date: String,
    notes: String,
    files: Vec<File>,
}

impl Listed {
    pub fn file(&self, name: &str) -> Option<&File> {
        self.files.iter().find(|file| file.name == name)
    }

    /// Impulse's: `None` without a zip or an executable. The zip wins; a bad one falls back to the executable.
    fn release(self) -> Option<Release> {
        let (file, zip) = self.file(ASSET_ZIP).map(|file| (file, true)).or_else(|| Some((self.file(ASSET)?, false)))?;
        let File { url, sha256, .. } = file.clone();
        let Self { version, pre, date, notes, .. } = self;
        Some(Release { version, pre, date, notes, url, sha256, zip })
    }
}

impl Raw {
    /// `None` for a draft and a tag that is not semver.
    fn listed(self) -> Option<Listed> {
        let version = Version::parse(self.tag_name.trim_start_matches('v')).ok()?;
        if self.draft {
            return None;
        }
        let date = self.published_at.unwrap_or_default().chars().take(10).collect();
        let notes = self.body.unwrap_or_default();
        let notes = match notes.char_indices().find(|(at, _)| *at >= MAX_NOTES) {
            Some((at, _)) => notes[..at].to_owned(),
            None => notes,
        };
        let files = self.assets.into_iter().filter_map(Asset::file).collect();
        Some(Listed { pre: self.prerelease || !version.pre.is_empty(), version, date, notes, files })
    }
}

/// The releases of a feed's answer; an entry that does not read is skipped, as a remote file's bad field is.
fn listed(json: &[u8]) -> Result<Vec<Listed>> {
    let entries: Vec<serde_json::Value> = serde_json::from_slice(json)?;
    Ok(entries.into_iter().filter_map(|entry| serde_json::from_value::<Raw>(entry).ok()?.listed()).collect())
}

/// Those of Impulse that can be installed.
fn installable(releases: Vec<Listed>) -> Vec<Release> {
    releases.into_iter().take(MAX_RELEASES).filter_map(Listed::release).collect()
}

/// The releases of `channel` newer than `current`, newest first. Never a downgrade, whatever the dates say; build
/// metadata (`1.0.0+mirror`) does not make a version newer.
pub fn newer(releases: &[Release], current: &Version, channel: Channel) -> Vec<Release> {
    let newer = |release: &&Release| release.version.cmp_precedence(current).is_gt() && (channel == Channel::Pre || !release.pre);
    let mut found: Vec<Release> = releases.iter().filter(newer).cloned().collect();
    found.sort_by(|a, b| b.version.cmp_precedence(&a.version));
    found
}

pub struct Fetched {
    pub etag: Option<String>,
    pub releases: Vec<Release>,
}

pub enum Check {
    /// The `etag` still names the feed's answer.
    Same,
    New(Fetched),
}

/// https, or plain http to this machine (a feed under test): the feed and its files are the publisher, so they
/// are never read over a wire that others can change.
pub(crate) fn secure(url: &str) -> bool {
    let Some(rest) = url.strip_prefix("http://") else { return url.starts_with("https://") };
    // `http://localhost@elsewhere/` names `elsewhere`.
    let authority = rest.split(['/', '?', '#']).next().unwrap_or_default();
    !authority.contains('@') && matches!(authority.split(':').next(), Some("127.0.0.1" | "localhost"))
}

/// The feed's host refused for its rate limit (GitHub's: 60 an hour per address, a 304 too, unsigned): the next check
/// waits this long.
#[derive(Debug)]
pub struct Limited(pub Duration);

impl fmt::Display for Limited {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "the release feed's rate limit for this address is spent for {} min", self.0.as_secs().div_ceil(60))
    }
}

impl std::error::Error for Limited {}

/// Asks a feed with the `etag` of its last answer: the new etag and the releases, `None` while the last one stands.
pub fn ask(feed: &str, etag: Option<&str>) -> Result<Option<(Option<String>, Vec<Listed>)>> {
    ensure!(secure(feed), "the release feed is not https");
    let response = fetch::get(feed, etag)?;
    match (response.status, response.wait) {
        (304, _) if etag.is_some() => Ok(None),
        (200, _) => Ok(Some((response.etag, listed(&response.body)?))),
        (_, Some(wait)) => Err(Limited(wait).into()),
        (status, None) => bail!("the release feed answered {status}"),
    }
}

/// `ask` for Impulse's own releases.
pub fn check(feed: &str, etag: Option<&str>) -> Result<Check> {
    Ok(match ask(feed, etag)? {
        Some((etag, releases)) => Check::New(Fetched { etag, releases: installable(releases) }),
        None => Check::Same,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    const DIGEST: &str = "sha256:0123456789abcdef0123456789abcdef0123456789abcdef0123456789ABCDEF";

    fn entry(tag: &str, extra: &str) -> String {
        format!(
            r#"{{"tag_name":"{tag}","body":"notes","published_at":"2026-11-20T10:00:00Z","assets":[{{"name":"Impulse.exe","browser_download_url":"https://x/{tag}","digest":"{DIGEST}"}}]{extra}}}"#
        )
    }

    fn feed(entries: &[String]) -> Vec<u8> {
        format!("[{}]", entries.join(",")).into_bytes()
    }

    fn parse(json: &[u8]) -> Result<Vec<Release>> {
        listed(json).map(installable)
    }

    fn releases(tags: &[&str]) -> Vec<Release> {
        parse(&feed(&tags.iter().map(|tag| entry(tag, "")).collect::<Vec<_>>())).unwrap()
    }

    fn versions(found: &[Release]) -> Vec<String> {
        found.iter().map(|release| release.version.to_string()).collect()
    }

    #[test]
    fn a_release_reads_its_version_date_notes_and_digest() {
        let release = &releases(&["v1.30.1"])[0];
        assert_eq!(release.version, Version::new(1, 30, 1));
        assert_eq!((release.date.as_str(), release.notes.as_str(), release.url.as_str()), ("2026-11-20", "notes", "https://x/v1.30.1"));
        assert_eq!(release.sha256, DIGEST.strip_prefix("sha256:").unwrap().to_ascii_lowercase());
        assert!(!release.pre);
    }

    #[test]
    fn a_tag_suffix_or_the_hosts_flag_makes_a_pre_release() {
        assert!(releases(&["v1.30.1-pre"])[0].pre);
        let flagged = parse(&feed(&[entry("v1.30.1", r#","prerelease":true"#)])).unwrap();
        assert!(flagged[0].pre);
    }

    #[test]
    fn drafts_odd_tags_and_releases_without_a_verified_executable_are_skipped() {
        let no_digest = r#"{"tag_name":"v1.0.0","assets":[{"name":"Impulse.exe","browser_download_url":"u"}]}"#;
        let other_asset = r#"{"tag_name":"v1.0.1","assets":[{"name":"x.zip","browser_download_url":"u","digest":"sha256:00"}]}"#;
        let short_digest = r#"{"tag_name":"v1.0.2","assets":[{"name":"Impulse.exe","browser_download_url":"u","digest":"sha256:00"}]}"#;
        let json = feed(&[
            entry("v1.1.0", r#","draft":true"#),
            entry("nightly", ""),
            no_digest.into(),
            other_asset.into(),
            short_digest.into(),
            "7".into(),
            entry("v1.2.0", ""),
        ]);
        assert_eq!(versions(&parse(&json).unwrap()), ["1.2.0"]);
        assert!(parse(b"not json").is_err());
    }

    fn asset(name: &str, digest: &str) -> String {
        format!(r#"{{"name":"{name}","browser_download_url":"https://x/{name}","digest":"{digest}"}}"#)
    }

    fn with_assets(assets: &[String]) -> Vec<Release> {
        parse(&feed(&[format!(r#"{{"tag_name":"v1.0.0","assets":[{}]}}"#, assets.join(","))])).unwrap()
    }

    #[test]
    fn a_release_with_both_assets_offers_the_zip() {
        let found = with_assets(&[asset("Impulse.exe", DIGEST), asset("Impulse.zip", &DIGEST.replace('0', "f"))]);
        assert_eq!((found[0].zip, found[0].url.as_str()), (true, "https://x/Impulse.zip"));
        assert_eq!(found[0].sha256, DIGEST.replace('0', "f").strip_prefix("sha256:").unwrap().to_ascii_lowercase());
    }

    #[test]
    fn a_release_with_only_the_executable_offers_it() {
        let found = with_assets(&[asset("Impulse.exe", DIGEST)]);
        assert_eq!((found[0].zip, found[0].url.as_str()), (false, "https://x/Impulse.exe"));
    }

    #[test]
    fn a_zip_without_a_valid_digest_falls_back_to_the_executable() {
        let found = with_assets(&[asset("Impulse.zip", "sha256:00"), asset("Impulse.exe", DIGEST)]);
        assert_eq!((found[0].zip, found[0].url.as_str()), (false, "https://x/Impulse.exe"));
    }

    #[test]
    fn a_release_with_only_an_invalid_zip_is_not_offered() {
        assert!(with_assets(&[asset("Impulse.zip", "sha256:00")]).is_empty());
    }

    #[test]
    fn a_saved_release_without_the_zip_field_reads_as_the_executable() {
        let saved = r#"{"version":"1.0.0","pre":false,"date":"","notes":"","url":"https://x/Impulse.exe","sha256":"00"}"#;
        assert!(!serde_json::from_str::<Release>(saved).unwrap().zip);
    }

    #[test]
    fn stable_ignores_pre_releases_and_pre_takes_both_newest_first() {
        let all = releases(&["v1.30.0-pre", "v1.29.2", "v1.30.1-pre", "v1.29.1"]);
        let current = Version::new(1, 29, 1);
        assert_eq!(versions(&newer(&all, &current, Channel::Stable)), ["1.29.2"]);
        assert_eq!(versions(&newer(&all, &current, Channel::Pre)), ["1.30.1-pre", "1.30.0-pre", "1.29.2"]);
    }

    #[test]
    fn a_release_beats_its_own_pre_release_and_a_downgrade_is_never_offered() {
        let all = releases(&["v1.30.1", "v1.30.1-pre", "v1.28.0"]);
        assert_eq!(versions(&newer(&all, &Version::parse("1.30.1-pre").unwrap(), Channel::Stable)), ["1.30.1"]);
        assert!(newer(&all, &Version::new(1, 30, 1), Channel::Pre).is_empty());
        assert!(newer(&all, &Version::parse("2.0.0-pre").unwrap(), Channel::Stable).is_empty());
    }

    #[test]
    fn only_https_or_this_machine_is_trusted_with_a_feed() {
        assert!(secure("https://api.github.com/repos/o/r/releases"));
        assert!(secure("http://127.0.0.1:8000/releases.json") && secure("http://localhost/x"));
        assert!(!secure("http://api.github.com/x") && !secure("http://127.0.0.1.evil.com/x") && !secure("ftp://x") && !secure(""));
        assert!(!secure("http://localhost:80@evil.com/x") && !secure("http://127.0.0.1@evil.com") && !secure("http://evil.com#@localhost"));
    }

    #[test]
    fn build_metadata_is_not_newer_and_an_insecure_asset_is_not_offered() {
        let all = releases(&["v1.0.0+mirror", "v1.1.0"]);
        assert_eq!(versions(&newer(&all, &Version::new(1, 0, 0), Channel::Stable)), ["1.1.0"]);
        let digest = DIGEST.to_ascii_lowercase();
        let insecure = format!(
            r#"{{"tag_name":"v9.0.0","assets":[{{"name":"Impulse.exe","browser_download_url":"http://evil.com/x","digest":"{digest}"}}]}}"#
        );
        assert_eq!(versions(&parse(&feed(&[insecure, entry("v1.2.0", "")])).unwrap()), ["1.2.0"]);
    }

    #[test]
    fn a_feed_is_read_to_its_limits() {
        let long = "x".repeat(MAX_NOTES + 500);
        let big = entry("v1.0.0", "").replace("\"notes\"", &format!("\"{long}\""));
        assert_eq!(parse(&feed(&[big])).unwrap()[0].notes.len(), MAX_NOTES);
        let many: Vec<String> = (0..MAX_RELEASES + 5).map(|minor| entry(&format!("v1.{minor}.0"), "")).collect();
        assert_eq!(parse(&feed(&many)).unwrap().len(), MAX_RELEASES);
    }

    #[test]
    fn the_channel_is_saved_by_name() {
        assert_eq!(serde_json::to_string(&Channel::Pre).unwrap(), r#""pre""#);
        assert_eq!(serde_json::from_str::<Channel>(r#""stable""#).unwrap(), Channel::Stable);
    }
}
