//! `guarded`: the HTTPS GET behind a plugin's `http_get`. Every hop is checked by hand and
//! only public addresses are dialled, so a plugin reaches its allowed hosts and nothing else.

use std::{
    io::{self, ErrorKind, Read},
    net::{IpAddr, Ipv4Addr, Ipv6Addr},
    sync::LazyLock,
    time::{Duration, Instant},
};

use anyhow::{Result, anyhow};
use ureq::{
    Agent,
    http::Uri,
    unversioned::{
        resolver::{DefaultResolver, ResolvedSocketAddrs, Resolver},
        transport::{DefaultConnector, NextTimeout},
    },
};
use url::Url;

use crate::{Response, STALL, USER_AGENT};

/// A URL, hop or host outside what the caller allowed; found by `error.chain().any(|e| e.is::<fetch::Refused>())`.
#[derive(Debug)]
pub struct Refused;

impl std::fmt::Display for Refused {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("outside the plugin's scope")
    }
}

impl std::error::Error for Refused {}

/// The [`Refused`] of a body longer than the bytes asked for.
#[derive(Debug)]
pub struct TooLong(pub u64);

impl TooLong {
    pub fn error(limit: u64) -> anyhow::Error {
        anyhow::Error::new(Refused).context(Self(limit))
    }
}

impl std::fmt::Display for TooLong {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "a body past {} bytes", self.0)
    }
}

/// Drops every address that is not public. It runs on each hop, so redirects and IP-literal hosts are covered.
#[derive(Debug, Default)]
struct PublicOnly(DefaultResolver);

impl Resolver for PublicOnly {
    fn resolve(&self, uri: &Uri, config: &ureq::config::Config, timeout: NextTimeout) -> Result<ResolvedSocketAddrs, ureq::Error> {
        let all = self.0.resolve(uri, config, timeout)?;
        let mut kept = self.empty();
        for addr in all.iter().filter(|addr| public(addr.ip())) {
            kept.push(*addr);
        }
        if kept.is_empty() {
            // Not HostNotFound: the caller must tell "refused" from a DNS failure.
            return Err(ureq::Error::Other(Box::new(Refused)));
        }
        Ok(kept)
    }
}

// Its own agent: `get` follows redirects and reads the proxy settings, a plugin's request must do neither.
static AGENT: LazyLock<Agent> = LazyLock::new(|| {
    let config = Agent::config_builder()
        .http_status_as_error(false)
        .https_only(true)
        // A proxy would make the resolver check the proxy's address instead of the origin's.
        .proxy(None)
        .max_redirects(0)
        .user_agent(USER_AGENT)
        // A large package has a long deadline: a server that stalls must not hold its worker till then.
        .timeout_resolve(Some(STALL))
        .timeout_connect(Some(STALL))
        .timeout_per_read(Some(STALL))
        .build();
    Agent::with_parts(config, DefaultConnector::default(), PublicOnly::default())
});

/// Blocking GET for a plugin: https only, every hop's host passes `allowed`, public addresses only, at most
/// 5 redirects, `timeout` for the whole call. A 2xx body is read up to `limit`; other statuses return an empty body.
/// A refused URL, hop or host is an error carrying [`Refused`].
pub fn guarded(url: &str, allowed: &dyn Fn(&str) -> bool, limit: u64, timeout: Duration) -> Result<Response> {
    guarded_since(url, allowed, None, limit, timeout).map(|(_, response)| response)
}

/// [`guarded`] made conditional by `etag` (a 304 has an empty body), with the address that answered. Every hop is asked
/// with the tag: it came from the last one.
pub fn guarded_since(
    url: &str,
    allowed: &dyn Fn(&str) -> bool,
    etag: Option<&str>,
    limit: u64,
    timeout: Duration,
) -> Result<(String, Response)> {
    let (at, mut answer) = request(url, allowed, etag, timeout)?;
    let body = match answer.status().as_u16() {
        200..=299 => answer.body_mut().with_config().limit(limit).read_to_vec().map_err(|e| match e {
            ureq::Error::BodyExceedsLimit(_) => TooLong::error(limit),
            other => crate::failed("read", &at, other),
        })?,
        _ => Vec::new(),
    };
    Ok((at.into(), Response::of(&answer, body)))
}

/// [`guarded`] for a body too large to hold: a 200's body is handed to `chunk` as it is read, at most `limit` bytes
/// in all (a body past it is [`TooLong`]), and an `Err` from `chunk` stops the read and is returned.
/// Any other status calls `chunk` never. Returns the status.
pub fn guarded_chunks(
    url: &str,
    allowed: &dyn Fn(&str) -> bool,
    limit: u64,
    timeout: Duration,
    chunk: impl FnMut(&[u8]) -> Result<()>,
) -> Result<u16> {
    let (at, mut answer) = request(url, allowed, None, timeout)?;
    let status = answer.status().as_u16();
    if status == 200 {
        pump(&mut answer.body_mut().as_reader(), limit, |e| crate::failed("read", &at, e.into()), chunk)?;
    }
    Ok(status)
}

/// The checked GET behind [`guarded`] and [`guarded_chunks`]: the last URL and its answer, the body unread.
fn request(url: &str, allowed: &dyn Fn(&str) -> bool, etag: Option<&str>, timeout: Duration) -> Result<(Url, crate::Answer)> {
    let deadline = Instant::now() + timeout;
    let first = Url::parse(url).map_err(|_| anyhow!("not a valid URL"))?;
    crate::follow(
        first,
        |hop| check(hop, allowed),
        |hop, _| match deadline.saturating_duration_since(Instant::now()) {
            Duration::ZERO => Err(ureq::Error::Timeout(ureq::Timeout::Global)),
            left => crate::since(AGENT.get(hop.as_str()), etag).config().timeout_global(Some(left)).build().call(),
        },
    )
}

/// Reads `body` in blocks to `chunk`, never asking for more than one byte past `limit`; that byte is an error.
fn pump(
    body: &mut impl Read,
    limit: u64,
    read_failed: impl Fn(io::Error) -> anyhow::Error,
    mut chunk: impl FnMut(&[u8]) -> Result<()>,
) -> Result<()> {
    let mut block = vec![0; 16 << 10];
    let mut done = 0u64;
    loop {
        let room = limit - done;
        let ask = block.len().min(usize::try_from(room.saturating_add(1)).unwrap_or(usize::MAX));
        let read = match body.read(&mut block[..ask]) {
            Ok(0) => return Ok(()),
            Ok(read) => read,
            Err(e) if e.kind() == ErrorKind::Interrupted => continue,
            Err(e) => return Err(read_failed(e)),
        };
        if read as u64 > room {
            return Err(TooLong::error(limit));
        }
        done += read as u64;
        chunk(&block[..read])?;
    }
}

/// The scheme and host rule for the first URL and for every redirect hop.
fn check(url: &Url, allowed: &dyn Fn(&str) -> bool) -> Result<()> {
    if url.scheme() != "https" {
        return Err(anyhow::Error::new(Refused).context(format!("scheme {} is not https", url.scheme())));
    }
    if !url.username().is_empty() || url.password().is_some() {
        return Err(anyhow::Error::new(Refused).context("URL credentials are not allowed"));
    }
    match url.host_str() {
        Some(host) if allowed(host) => Ok(()),
        Some(host) => Err(anyhow::Error::new(Refused).context(format!("host {host} is not allowed"))),
        None => Err(anyhow::Error::new(Refused).context("URL has no host")),
    }
}

/// True for an address a plugin may reach: not loopback, private, link-local, shared, reserved or multicast.
fn public(ip: IpAddr) -> bool {
    match ip {
        IpAddr::V4(ip) => public_v4(ip),
        IpAddr::V6(ip) => public_v6(ip),
    }
}

fn public_v4(ip: Ipv4Addr) -> bool {
    let [a, b, c, _] = ip.octets();
    !(ip.is_unspecified()
        || ip.is_loopback()
        || ip.is_private()
        || ip.is_link_local()
        || ip.is_documentation()
        || ip.is_multicast()
        || ip.is_broadcast()
        || a == 0
        || (a == 100 && b & 0xc0 == 64)
        || (a == 192 && b == 0 && c == 0)
        || (a == 198 && b & 0xfe == 18)
        || a >= 240)
}

fn public_v6(ip: Ipv6Addr) -> bool {
    let s = ip.segments();
    let embedded = || {
        let [.., a, b, c, d] = ip.octets();
        Ipv4Addr::new(a, b, c, d)
    };
    // Mapped and NAT64 addresses reach the IPv4 host inside them.
    if s[..5] == [0; 5] && s[5] == 0xffff || s[0] == 0x64 && s[1] == 0xff9b && s[2..6] == [0; 4] {
        return public_v4(embedded());
    }
    // Global unicast only: every local, compatible and reserved range lies outside 2000::/3, but documentation.
    let documentation = s[0] == 0x2001 && s[1] == 0x0db8 || s[0] == 0x3fff && s[1] < 0x1000;
    s[0] & 0xe000 == 0x2000 && !documentation
}

#[cfg(test)]
mod tests {
    use super::*;

    fn v4(text: &str) -> bool {
        public(IpAddr::V4(text.parse().expect("test address")))
    }

    fn v6(text: &str) -> bool {
        public(IpAddr::V6(text.parse().expect("test address")))
    }

    fn url(text: &str) -> Url {
        Url::parse(text).expect("test url")
    }

    fn refused(error: &anyhow::Error) -> bool {
        error.downcast_ref::<Refused>().is_some() && error.chain().any(|e| e.is::<Refused>())
    }

    #[test]
    fn public_v4_addresses_pass() {
        for ip in [
            "8.8.8.8",
            "1.1.1.1",
            "172.15.255.255",
            "172.32.0.0",
            "100.63.255.255",
            "100.128.0.0",
            "198.17.255.255",
            "198.20.0.0",
            "223.255.255.255",
        ] {
            assert!(v4(ip), "{ip}");
        }
    }

    #[test]
    fn special_v4_ranges_are_refused() {
        for ip in [
            "0.0.0.0",
            "0.1.2.3",
            "127.0.0.1",
            "127.255.255.255",
            "10.0.0.1",
            "172.16.0.1",
            "172.31.255.255",
            "192.168.1.1",
            "100.64.0.1",
            "100.127.255.255",
            "169.254.169.254",
            "192.0.0.1",
            "192.0.2.1",
            "198.51.100.1",
            "203.0.113.1",
            "198.18.0.1",
            "198.19.255.255",
            "224.0.0.1",
            "239.255.255.255",
            "240.0.0.1",
            "255.255.255.255",
        ] {
            assert!(!v4(ip), "{ip}");
        }
    }

    #[test]
    fn public_v6_addresses_pass() {
        for ip in ["2606:4700:4700::1111", "2001:4860:4860::8888", "2001:db9::1", "3fff:1000::1", "::ffff:8.8.8.8", "64:ff9b::808:808"] {
            assert!(v6(ip), "{ip}");
        }
    }

    #[test]
    fn special_v6_ranges_are_refused() {
        let special = [
            "::",
            "::1",
            "::127.0.0.1",
            "::10.0.0.1",
            "100::1",
            "ff02::1",
            "fc00::1",
            "fe80::1",
            "fec0::1",
            "2001:db8::1",
            "3fff::1",
            "4000::1",
        ];
        for ip in special {
            assert!(!v6(ip), "{ip}");
        }
    }

    #[test]
    fn mapped_and_nat64_addresses_follow_their_ipv4() {
        for ip in ["::ffff:127.0.0.1", "::ffff:10.0.0.1", "::ffff:169.254.169.254", "64:ff9b::7f00:1", "64:ff9b::a00:1"] {
            assert!(!v6(ip), "{ip}");
        }
    }

    #[test]
    fn a_hop_needs_https_and_an_allowed_host() {
        let allowed = |host: &str| host == "cdn.example.com";
        assert!(check(&url("https://cdn.example.com/a"), &allowed).is_ok());
        for bad in
            ["http://cdn.example.com/a", "https://evil.example.com/a", "ftp://cdn.example.com/a", "https://cdn.example.com.evil.net/"]
        {
            let error = check(&url(bad), &allowed).expect_err(bad);
            assert!(refused(&error), "{bad}");
        }
    }

    #[test]
    fn the_host_is_given_in_lower_case() {
        assert!(check(&url("https://CDN.Example.com/"), &|host| host == "cdn.example.com").is_ok());
    }

    #[test]
    fn a_relative_location_resolves_against_the_current_url() {
        let base = url("https://cdn.example.com/a/b?q=1");
        let next = |location| crate::redirect_target(&base, 302, Some(location)).expect("valid").expect("redirect");
        assert_eq!(next("/c").as_str(), "https://cdn.example.com/c");
        assert_eq!(next("d").as_str(), "https://cdn.example.com/a/d");
        assert_eq!(next("//other.example.com/e").as_str(), "https://other.example.com/e");
        assert_eq!(next("http://cdn.example.com/f").as_str(), "http://cdn.example.com/f");
    }

    #[test]
    fn a_redirect_to_http_or_another_host_fails_the_hop_check() {
        let base = url("https://cdn.example.com/a");
        let allowed = |host: &str| host == "cdn.example.com";
        for location in ["http://cdn.example.com/x", "https://evil.example.com/x", "//evil.example.com/x"] {
            let next = crate::redirect_target(&base, 301, Some(location)).expect("valid").expect("redirect");
            assert!(check(&next, &allowed).is_err(), "{location}");
        }
        let same = crate::redirect_target(&base, 301, Some("/x")).expect("valid").expect("redirect");
        assert!(check(&same, &allowed).is_ok());
    }

    #[test]
    fn only_redirect_statuses_with_a_location_are_followed() {
        let base = url("https://cdn.example.com/a");
        for status in [301, 302, 303, 307, 308] {
            assert!(crate::redirect_target(&base, status, Some("/x")).expect("valid").is_some(), "{status}");
            assert!(crate::redirect_target(&base, status, None).expect("valid").is_none(), "{status}");
        }
        for status in [200, 204, 300, 304, 305, 404, 500] {
            assert!(crate::redirect_target(&base, status, Some("/x")).expect("valid").is_none(), "{status}");
        }
    }

    #[test]
    fn a_refused_first_url_fails_before_any_request() {
        let allowed = |host: &str| host == "cdn.example.com";
        let timeout = Duration::from_secs(5);
        for bad in [
            "http://cdn.example.com/a",
            "https://evil.example.com/a",
            "file:///c:/x",
            "https://u:p@cdn.example.com/a",
            "https://u@cdn.example.com/a",
        ] {
            let error = guarded(bad, &allowed, 1024, timeout).err().expect(bad);
            assert!(refused(&error), "{bad}");
        }
        let nothing = |_: &str| false;
        assert!(refused(&guarded("https://cdn.example.com/a", &nothing, 1024, timeout).err().expect("nothing is allowed")));
    }

    #[test]
    fn a_host_with_only_private_addresses_is_refused() {
        // IP literals resolve without DNS, and the resolver refuses them before any connection.
        let any = |_: &str| true;
        for literal in ["https://127.0.0.1/", "https://10.1.2.3:8443/x", "https://[::1]/", "https://[::ffff:192.168.0.1]/"] {
            let error = guarded(literal, &any, 1024, Duration::from_secs(5)).err().expect(literal);
            assert!(refused(&error), "{literal}: {error:#}");
        }
    }

    /// Gives `data` a few bytes per read and notes the largest read asked and the bytes handed out.
    struct Slow<'a> {
        data: &'a [u8],
        asked: usize,
        given: usize,
    }

    impl Read for Slow<'_> {
        fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
            self.asked = self.asked.max(buf.len());
            let n = buf.len().min(3).min(self.data.len() - self.given);
            buf[..n].copy_from_slice(&self.data[self.given..self.given + n]);
            self.given += n;
            Ok(n)
        }
    }

    fn pumped(data: &[u8], limit: u64, stop_after: usize) -> (Slow<'_>, Vec<u8>, Result<()>) {
        let mut body = Slow { data, asked: 0, given: 0 };
        let (mut seen, mut calls) = (Vec::new(), 0);
        let result = pump(
            &mut body,
            limit,
            |e| anyhow!(e),
            |bytes| {
                calls += 1;
                anyhow::ensure!(calls <= stop_after, "stop");
                seen.extend_from_slice(bytes);
                Ok(())
            },
        );
        (body, seen, result)
    }

    #[test]
    fn a_body_is_read_in_bounded_chunks() {
        let (body, seen, result) = pumped(b"0123456789", 10, usize::MAX);
        assert!(result.is_ok());
        assert_eq!(seen, b"0123456789");
        assert!(body.asked <= 11, "asked {}", body.asked);
        let big = vec![7u8; 40 << 10];
        let (body, seen, result) = pumped(&big, u64::MAX, usize::MAX);
        assert!(result.is_ok() && seen == big && body.asked <= 16 << 10);
    }

    #[test]
    fn a_chunk_error_stops_the_read_at_once() {
        let (body, seen, result) = pumped(b"0123456789", 100, 2);
        assert_eq!(result.expect_err("stopped").to_string(), "stop");
        assert_eq!(seen, b"012345");
        assert_eq!(body.given, 9, "the third chunk was read and refused, no more");
    }

    #[test]
    fn a_body_past_the_limit_is_refused_and_never_handed_over() {
        let (_, seen, result) = pumped(b"0123456789", 9, usize::MAX);
        assert!(refused(&result.expect_err("past the limit")));
        assert_eq!(seen, b"012345678");
        let (body, seen, result) = pumped(b"0123456789", 0, usize::MAX);
        assert!(refused(&result.expect_err("past zero")) && seen.is_empty() && body.given <= 1);
    }

    #[test]
    fn a_refused_url_gives_no_chunk() {
        let mut called = false;
        let result = guarded_chunks("http://cdn.example.com/a", &|_| true, 1024, Duration::from_secs(5), |_| {
            called = true;
            Ok(())
        });
        assert!(refused(&result.expect_err("http")) && !called);
    }

    #[test]
    fn a_bad_url_is_an_error_but_not_refused() {
        let error = guarded("not a url", &|_| true, 1024, Duration::from_secs(5)).err().expect("bad url");
        assert!(!refused(&error));
    }
}
