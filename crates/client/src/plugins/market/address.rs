//! Where a repository or a plugin lives: one form for everything the user may type.

use std::fmt;

use model::unseen;
use serde::{Deserialize, Serialize};
use url::{Host, Url};

const RAW: &str = "raw.githubusercontent.com";
const INDEX: &str = "index.json";
const MANIFEST: &str = "manifest.json";

/// The https address of an `index.json`, there or not: a plugin's `manifest.json` is looked for beside it. A GitHub
/// repository is its raw file on the default branch, its name in lower case.
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Address(String);

impl Address {
    /// Impulse's own repository.
    pub fn official() -> Self {
        Self::github_of("tweak-for-me", "impulse-plugins").expect("a repository's name")
    }

    /// What the user typed: `owner/name`, a GitHub link of any shape, or the address of an `index.json`, its folder or a
    /// `manifest.json`. `None` when it is no address.
    pub fn parse(typed: &str) -> Option<Self> {
        let typed = typed.trim();
        if typed.len() > 2048 || typed.contains(unseen) || typed.contains(char::is_whitespace) {
            return None;
        }
        if let [owner, name] = typed.trim_end_matches('/').split('/').collect::<Vec<_>>()[..]
            && !owner.contains('.')
        {
            return Self::github_of(owner, name);
        }
        let rest = match (typed.strip_prefix("git@github.com:"), typed.split_once("://")) {
            (Some(repository), _) => format!("github.com/{repository}"),
            (None, Some((scheme, rest))) => {
                let web = ["https", "http"].iter().any(|known| scheme.eq_ignore_ascii_case(known));
                web.then(|| rest.to_owned())?
            }
            (None, None) => typed.to_owned(),
        };
        let mut url = Url::parse(&format!("https://{rest}")).ok()?;
        url.set_fragment(None);
        let Some(Host::Domain(host)) = url.host() else { return None };
        if !host.contains('.') || !url.username().is_empty() || url.password().is_some() {
            return None;
        }
        match host {
            "github.com" | "www.github.com" => Self::github_link(&url),
            RAW => Self::raw_link(&url),
            _ => Self::at(url),
        }
    }

    fn github_of(owner: &str, name: &str) -> Option<Self> {
        let name = name.strip_suffix(".git").unwrap_or(name);
        let plain = |text: &str| !text.is_empty() && text.bytes().all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.'));
        if !plain(owner) || !plain(name) || name.bytes().all(|b| b == b'.') {
            return None;
        }
        Some(Self(format!("https://{RAW}/{}/{}/HEAD/{INDEX}", owner.to_ascii_lowercase(), name.to_ascii_lowercase())))
    }

    /// A page of a repository is the repository; a page of its folder or file is that folder.
    fn github_link(url: &Url) -> Option<Self> {
        let path: Vec<_> = url.path_segments()?.filter(|part| !part.is_empty()).collect();
        match path[..] {
            [owner, name, "tree" | "blob" | "raw", ref rest @ ..] if !rest.is_empty() => {
                let at = Url::parse(&format!("https://{RAW}/{owner}/{name}/{}", rest.join("/"))).ok()?;
                Self::raw_link(&at)
            }
            [owner, name, ..] => Self::github_of(owner, name),
            _ => None,
        }
    }

    fn raw_link(url: &Url) -> Option<Self> {
        let path: Vec<_> = url.path_segments()?.filter(|part| !part.is_empty()).collect();
        let (owner, name, path) = match path[..] {
            [owner, name, "refs", "heads", ref path @ ..] | [owner, name, ref path @ ..] => (owner, name, path),
            _ => return None,
        };
        let (branch, file) = path.split_first().map_or(("HEAD", &[][..]), |(branch, file)| (*branch, file));
        // One address for the branch everybody means: two spellings of it are one repository.
        let branch = if matches!(branch, "main" | "master") { "HEAD" } else { branch };
        let repository = Self::github_of(owner, name)?;
        let base = repository.0.strip_suffix(&format!("HEAD/{INDEX}"))?;
        Self::at(Url::parse(&format!("{base}{branch}/{}", file.join("/"))).ok()?)
    }

    /// `url` with the file an index is in at its end.
    fn at(mut url: Url) -> Option<Self> {
        let path = url.path();
        let (folder, file) = path.rsplit_once('/')?;
        let path = match file {
            "" | MANIFEST => format!("{folder}/{INDEX}"),
            file if file.ends_with(".json") => path.to_owned(),
            file if file.ends_with(".zip") => return None,
            _ => format!("{path}/{INDEX}"),
        };
        url.set_path(&path);
        Some(Self(url.into()))
    }

    pub fn url(&self) -> &str {
        &self.0
    }

    /// Where a plugin that is no repository has its manifest.
    pub fn manifest(&self) -> String {
        self.beside(MANIFEST)
    }

    pub(super) fn beside(&self, name: &str) -> String {
        Url::parse(&self.0).and_then(|url| url.join(name)).map(String::from).unwrap_or_default()
    }

    /// The owner and the name of a whole GitHub repository on its default branch.
    pub fn github(&self) -> Option<(&str, &str)> {
        let path = self.0.strip_prefix("https://")?.strip_prefix(RAW)?.strip_prefix('/')?;
        path.strip_suffix(INDEX)?.strip_suffix("/HEAD/")?.split_once('/')
    }

    pub fn host(&self) -> &str {
        host(&self.0)
    }
}

/// The host of an https address, GitHub's own by the name people know.
pub(super) fn host(url: &str) -> &str {
    let host = url.strip_prefix("https://").and_then(|rest| rest.split('/').next()).unwrap_or_default();
    if host == RAW { "github.com" } else { host }
}

/// As people write it: `github.com/owner/name`, or the address without its scheme.
impl fmt::Display for Address {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.github() {
            Some((owner, name)) => write!(f, "github.com/{owner}/{name}"),
            None => f.write_str(self.0.strip_prefix("https://").unwrap_or(&self.0)),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(typed: &str) -> Option<String> {
        Address::parse(typed).map(|address| address.0)
    }

    #[test]
    fn every_shape_of_a_github_repository_is_one_address() {
        let one = "https://raw.githubusercontent.com/some-one/my.plugins/HEAD/index.json";
        for typed in [
            "some-one/my.plugins",
            " Some-One/My.Plugins/ ",
            "github.com/some-one/my.plugins",
            "https://github.com/Some-One/my.plugins.git",
            "http://www.github.com/some-one/my.plugins/?tab=readme-ov-file#install",
            "git@github.com:some-one/my.plugins.git",
            "https://github.com/some-one/my.plugins/releases/tag/v1.0.0",
            "https://github.com/some-one/my.plugins/issues",
            "https://github.com/some-one/my.plugins/tree/main",
            "https://github.com/some-one/my.plugins/blob/main/index.json",
            "https://github.com/some-one/my.plugins/blob/master/manifest.json",
            "https://raw.githubusercontent.com/Some-One/my.plugins/main/index.json",
            "https://raw.githubusercontent.com/some-one/my.plugins/refs/heads/main/index.json",
            "https://raw.githubusercontent.com/some-one/my.plugins/HEAD/",
        ] {
            assert_eq!(at(typed).as_deref(), Some(one), "{typed}");
        }
        let address = Address::parse("some-one/my.plugins").unwrap();
        assert_eq!((address.github(), address.host()), (Some(("some-one", "my.plugins")), "github.com"));
        assert_eq!(address.to_string(), "github.com/some-one/my.plugins");
        assert_eq!(address.manifest(), "https://raw.githubusercontent.com/some-one/my.plugins/HEAD/manifest.json");
    }

    #[test]
    fn a_folder_and_another_branch_of_a_repository_are_their_own_addresses() {
        let folder = "https://raw.githubusercontent.com/a/b/HEAD/plugins/radar/index.json";
        for typed in ["https://github.com/a/b/tree/main/plugins/radar", "github.com/A/b/blob/main/plugins/radar/manifest.json"] {
            assert_eq!(at(typed).as_deref(), Some(folder), "{typed}");
        }
        for typed in ["https://github.com/a/b/blob/next/index.json", "https://github.com/a/b/tree/next"] {
            let branch = Address::parse(typed).unwrap();
            assert_eq!(branch.url(), "https://raw.githubusercontent.com/a/b/next/index.json");
            assert_eq!(branch.github(), None);
        }
    }

    #[test]
    fn another_host_is_its_index_or_its_folders() {
        assert_eq!(at("plugins.example/index.json").as_deref(), Some("https://plugins.example/index.json"));
        assert_eq!(at("http://Plugins.Example").as_deref(), Some("https://plugins.example/index.json"));
        assert_eq!(at("https://a.example/some/manifest.json").as_deref(), Some("https://a.example/some/index.json"));
        assert_eq!(at("https://a.example/some/folder").as_deref(), Some("https://a.example/some/folder/index.json"));
        assert_eq!(at("https://a.example/list.json?key=1").as_deref(), Some("https://a.example/list.json?key=1"));
        assert_eq!(Address::parse("plugins.example").unwrap().to_string(), "plugins.example/index.json");
    }

    #[test]
    fn what_is_no_web_address_is_none() {
        for typed in [
            "",
            "radar",
            "two words/name",
            "owner/..",
            "file:///c:/plugins/index.json",
            "C:\\plugins\\radar.zip",
            "ftp://a.example/index.json",
            "https://a.example/radar.zip",
            "https://me:secret@a.example/index.json",
            "https://127.0.0.1/index.json",
            "https://[::1]/index.json",
            "https://github.com/only-owner",
            "own\u{202e}er/name",
            "https://localhost/index.json",
        ] {
            assert_eq!(at(typed), None, "{typed:?}");
        }
    }
}
