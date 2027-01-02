//! What a plugin may reach: the hosts it fetches from, the hosts its links open, and its media under its source.

use anyhow::{Result, ensure};
use model::SourceId;
use url::Url;

/// Host patterns: `api.example.com`, or `*.example.com` for that domain and every host below it.
#[derive(Clone, Debug, Default)]
pub struct Hosts(Vec<String>);

impl Hosts {
    pub fn parse(patterns: &[String]) -> Result<Self> {
        let plain = |host: &str| {
            host.split('.').count() >= 2
                && host.split('.').all(|label| {
                    !label.is_empty()
                        && label.len() <= 63
                        && label.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
                })
        };
        for pattern in patterns {
            ensure!(plain(pattern.strip_prefix("*.").unwrap_or(pattern)), "not a host or *.domain: {pattern:?}");
        }
        Ok(Self(patterns.to_vec()))
    }

    /// `host` as a URL gives it: lower case.
    pub fn allows(&self, host: &str) -> bool {
        self.0.iter().any(|pattern| model::market::covers(pattern, host))
    }
}

#[derive(Clone)]
pub struct Scope {
    pub source: SourceId,
    pub hosts: Hosts,
    pub links: Hosts,
}

impl Scope {
    /// An https URL on one of the plugin's hosts, its scheme replaced by the source id so the app fetches it under
    /// this plugin's scope: `plugin-<id>://host/path`. Keeping `//host` lets GPUI's `img()` build a URI from it.
    /// `None` for any other URL.
    pub fn media(&self, url: &str) -> Option<String> {
        let kept = url.starts_with("https://") && on(url, &["https"], &self.hosts);
        kept.then(|| format!("{}:{}", self.source.as_str(), &url["https:".len()..]))
    }

    /// Whether a description's web link may open: http or https on one of its link hosts.
    pub fn opens(&self, url: &str) -> bool {
        on(url, &["http", "https"], &self.links)
    }
}

fn on(url: &str, schemes: &[&str], hosts: &Hosts) -> bool {
    Url::parse(url).is_ok_and(|url| schemes.contains(&url.scheme()) && url.host_str().is_some_and(|host| hosts.allows(host)))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn hosts(patterns: &[&str]) -> Hosts {
        Hosts::parse(&patterns.iter().map(|pattern| (*pattern).to_owned()).collect::<Vec<_>>()).unwrap()
    }

    #[test]
    fn a_pattern_names_one_host_or_a_domain_and_below_it() {
        let hosts = hosts(&["api.example.com", "*.cdn.net"]);
        assert!(hosts.allows("api.example.com") && hosts.allows("cdn.net") && hosts.allows("a.b.cdn.net"));
        assert!(!hosts.allows("example.com") && !hosts.allows("evilcdn.net") && !hosts.allows("cdn.net.evil.org"));
        for bad in ["*", "*.com", "Example.com", "a..b", "host:443", "", "*.a.b/c"] {
            assert!(Hosts::parse(&[bad.to_owned()]).is_err(), "{bad}");
        }
    }

    #[test]
    fn media_must_be_https_on_a_host_and_links_on_a_link_host() {
        let scope = Scope { source: SourceId::new("plugin-maps").unwrap(), hosts: hosts(&["*.tiles.io"]), links: hosts(&["wiki.io"]) };
        assert_eq!(scope.media("https://a.tiles.io/{z}/{x}/{y}.jpg").as_deref(), Some("plugin-maps://a.tiles.io/{z}/{x}/{y}.jpg"));
        for refused in
            ["http://a.tiles.io/x.png", "https://other.io/x.png", "file:///c:/x.png", "https://a.tiles.io.evil/x", "https:a.tiles.io/x"]
        {
            assert_eq!(scope.media(refused), None, "{refused}");
        }
        assert!(scope.opens("http://wiki.io/page") && !scope.opens("https://a.tiles.io/page") && !scope.opens("javascript:alert(1)"));
    }
}
