//! Public files over HTTPS: a blocking GET for CDNs (catalog, art, trainer DLLs), through the proxy in force.

mod guarded;
mod proxy;

use std::{
    io::{self, Read, Write},
    sync::OnceLock,
    time::{Duration, SystemTime, UNIX_EPOCH},
};

use anyhow::{Context, Result, anyhow, bail, ensure};
use model::{
    Failure, FailureKind,
    trouble::{self, Trouble},
};
use ureq::{
    Agent, RequestBuilder,
    config::{AutoHeaderValue, ConfigBuilder},
    http::HeaderValue,
    typestate::{AgentScope, WithoutBody},
};
use url::{Host, Url};

pub use guarded::{Refused, TooLong, guarded, guarded_chunks, guarded_since};
pub use proxy::{Proxied, set_proxy};

// Public CDNs send no CORS headers, so the null-origin bridge cannot read them.
static AGENT: Proxied = Proxied::new(config);

fn config() -> ConfigBuilder<AgentScope> {
    Agent::config_builder()
        .http_status_as_error(false)
        // Redirect hops are checked by hand so HTTPS never downgrades to HTTP.
        .max_redirects(0)
        .user_agent(USER_AGENT)
        // A server that stalls must not hold a worker, or a run, forever; a slow one that keeps sending is waited for.
        .timeout_resolve(Some(STALL))
        .timeout_connect(Some(STALL))
        .timeout_per_read(Some(STALL))
        // Map tiles load 12 at a time; a reopened connection costs a TLS handshake.
        .max_idle_connections(16)
        .max_idle_connections_per_host(12)
        .max_idle_age(Duration::from_secs(90))
}

// A domain and the User-Agent its requests carry instead (`name_as`).
static NAMED: OnceLock<(String, String)> = OnceLock::new();

const USER_AGENT: &str = concat!("Impulse/", env!("CARGO_PKG_VERSION"));
/// The most bytes a body may have.
pub const MAX_BODY: u64 = 64 << 20;
const MAX_REDIRECTS: usize = 5;
const STALL: Duration = Duration::from_secs(30);
// Windows refuses the socket: a firewall's or antivirus's rule for this app.
const WSAEACCES: i32 = 10013;

pub struct Response {
    pub status: u16,
    pub etag: Option<String>,
    pub body: Vec<u8>,
    /// Who answered an error (`server`, `cf-ray`, `cf-cache-status`), for the log; empty for a success.
    pub edge: String,
    /// A refusal's wait before the next request: `retry-after`, or a spent rate limit's `x-ratelimit-reset`.
    pub wait: Option<Duration>,
}

impl Response {
    fn of(answer: &Answer, body: Vec<u8>) -> Self {
        let (status, headers) = (answer.status().as_u16(), answer.headers());
        let header = |name| headers.get(name).and_then(|v| v.to_str().ok());
        let etag = header("etag").map(|v| v.trim_start_matches("W/").trim_matches('"').to_owned());
        let named = |name| header(name).map(|v| format!("{name} {v}"));
        let edge = if status < 400 { Vec::new() } else { ["server", "cf-ray", "cf-cache-status"].into_iter().filter_map(named).collect() };
        let seconds = |name| header(name).and_then(|v| v.trim().parse::<u64>().ok());
        let after = || {
            let when = chrono::DateTime::parse_from_rfc2822(header("retry-after")?).ok()?.timestamp();
            let now = SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default();
            Some(Duration::from_secs(when.try_into().unwrap_or(0)).saturating_sub(now))
        };
        let wait = match status {
            403 | 429 => seconds("retry-after").map(Duration::from_secs).or_else(after).or_else(|| {
                let reset = seconds("x-ratelimit-reset").filter(|_| seconds("x-ratelimit-remaining") == Some(0))?;
                let now = SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default();
                Some(Duration::from_secs(reset).saturating_sub(now))
            }),
            _ => None,
        };
        Self { status, etag, body, edge: edge.join(", "), wait }
    }
}

type Answer = ureq::http::Response<ureq::Body>;

/// From now on [`get`] and [`range`] of `domain` or a host under it send `agent` as their User-Agent; the first call
/// holds.
pub fn name_as(domain: &str, agent: &str) {
    let _ = NAMED.set((domain.to_ascii_lowercase(), agent.to_owned()));
}

/// A GET of `url`, its User-Agent as [`name_as`] gave its host.
fn ask(url: &Url) -> RequestBuilder<WithoutBody> {
    let request = AGENT.agent().get(url.as_str());
    match (NAMED.get(), url.host_str()) {
        (Some((domain, agent)), Some(host)) if under(host, domain) => request.header("User-Agent", agent),
        _ => request,
    }
}

/// `request` made conditional by `etag`, as `Response` gives it.
fn since(request: RequestBuilder<WithoutBody>, etag: Option<&str>) -> RequestBuilder<WithoutBody> {
    match etag.and_then(|tag| HeaderValue::from_str(&format!("\"{tag}\"")).ok()) {
        Some(tag) => request.header("If-None-Match", tag),
        None => request,
    }
}

fn under(host: &str, domain: &str) -> bool {
    host.strip_suffix(domain).is_some_and(|rest| rest.is_empty() || rest.ends_with('.'))
}

/// Follows redirects by hand: `check` judges the first URL and every hop, `call` asks one (`true` for the first).
fn follow(
    mut current: Url,
    check: impl Fn(&Url) -> Result<()>,
    mut call: impl FnMut(&Url, bool) -> Result<Answer, ureq::Error>,
) -> Result<(Url, Answer)> {
    for hop in 0..=MAX_REDIRECTS {
        check(&current)?;
        let answer = call(&current, hop == 0).map_err(|e| failed("GET", &current, e))?;
        let location = answer.headers().get("location").and_then(|v| v.to_str().ok());
        match redirect_target(&current, answer.status().as_u16(), location)? {
            Some(next) => current = next,
            None => return Ok((current, answer)),
        }
    }
    bail!("too many redirects")
}

fn redirect_target(base: &Url, status: u16, location: Option<&str>) -> Result<Option<Url>> {
    if !matches!(status, 301 | 302 | 303 | 307 | 308) {
        return Ok(None);
    }
    let Some(location) = location else { return Ok(None) };
    // Relative locations resolve against the hop that sent them.
    let next = base.join(location).map_err(|_| anyhow!("redirect to an invalid URL"))?;
    Ok(Some(next))
}

/// `error` named by its host alone: a URL's query may hold a private feed's token.
fn failed(op: &str, url: &Url, error: ureq::Error) -> anyhow::Error {
    let host = url.host_str().unwrap_or_default();
    match error {
        ureq::Error::Other(inner) if inner.is::<Refused>() => {
            anyhow::Error::new(Refused).context(format!("{op} {host}: no public address"))
        }
        ureq::Error::BadUri(_) | ureq::Error::RequireHttpsOnly(_) => anyhow!("{op} {host}: bad URL"),
        other => {
            if matches!(&other, ureq::Error::Io(e) if e.raw_os_error() == Some(WSAEACCES)) {
                trouble::report(Trouble::NetworkBlocked);
            }
            anyhow::Error::new(other).context(format!("{op} {host}"))
        }
    }
}

fn loopback(url: &Url) -> bool {
    match url.host() {
        Some(Host::Ipv4(ip)) => ip.is_loopback(),
        Some(Host::Ipv6(ip)) => ip.is_loopback(),
        Some(Host::Domain(host)) => host.eq_ignore_ascii_case("localhost"),
        None => false,
    }
}

fn parse(url: &str) -> Result<Url> {
    Url::parse(url).map_err(|_| anyhow!("not a valid URL"))
}

/// Blocking GET; `etag` makes it conditional (304 has an empty body).
pub fn get(url: &str, etag: Option<&str>) -> Result<Response> {
    answer(url, etag, false)
}

/// [`get`] with no header of its own: no User-Agent, Accept or Accept-Encoding.
pub fn get_bare(url: &str) -> Result<Response> {
    answer(url, None, true)
}

/// A GET whose body the caller reads (and bounds): a 200's reader, an empty one for any other status.
pub struct Stream {
    pub status: u16,
    /// The Content-Length, when the server gave one.
    pub len: Option<u64>,
    pub body: Box<dyn Read + Send>,
}

/// Blocking GET as [`get`] makes it, the body left unread: no `MAX_BODY` here, the caller reads and bounds it.
pub fn open(url: &str) -> Result<Stream> {
    let (_, answer) = send(url, None, false)?;
    let status = answer.status().as_u16();
    if status != 200 {
        return Ok(Stream { status, len: None, body: Box::new(io::empty()) });
    }
    let len = answer.headers().get("content-length").and_then(|v| v.to_str().ok()).and_then(|v| v.parse().ok());
    Ok(Stream { status, len, body: Box::new(answer.into_body().into_reader()) })
}

/// `url`'s body written to `out` as it comes, at most `limit` bytes: a stream is bounded by its caller, not by
/// `MAX_BODY`. `progress(done, total)` after every read, so a cancel is heard on a slow line too; `false` stops it.
pub fn save(url: &str, limit: u64, out: &mut impl Write, mut progress: impl FnMut(u64, Option<u64>) -> bool) -> Result<u64> {
    let offline = || Failure::new(FailureKind::Offline);
    let host = parse(url).ok().and_then(|url| url.host_str().map(str::to_owned)).unwrap_or_default();
    let mut stream = open(url).context(offline())?;
    if stream.status != 200 {
        return Err(anyhow!("{host} answered {}", stream.status).context(Failure::new(FailureKind::Server)));
    }
    ensure!(stream.len.is_none_or(|len| len <= limit), "the download is larger than {limit} bytes");
    let mut block = vec![0; 1 << 20];
    let mut done = 0u64;
    loop {
        let read = stream.body.read(&mut block).with_context(|| format!("read from {host}")).context(offline())?;
        if read == 0 {
            break;
        }
        done += read as u64;
        ensure!(done <= limit, "the download is larger than {limit} bytes");
        out.write_all(&block[..read]).context("write the download")?;
        ensure!(progress(done, stream.len), "the download was stopped");
    }
    Ok(done)
}

fn answer(url: &str, etag: Option<&str>, bare: bool) -> Result<Response> {
    let (at, mut answer) = send(url, etag, bare)?;
    // An error's body is never used: one past the limit must not hide its status. A 304 sends none, yet may name an
    // encoding (GitHub's does): reading it would fail in the decoder.
    let body = match answer.status().as_u16() {
        304 | 400.. => Vec::new(),
        _ => answer.body_mut().with_config().limit(MAX_BODY).read_to_vec().map_err(|e| failed("read", &at, e))?,
    };
    Ok(Response::of(&answer, body))
}

/// The GET through the redirect loop: the last URL and its answer, the body unread.
fn send(url: &str, etag: Option<&str>, bare: bool) -> Result<(Url, Answer)> {
    let first = parse(url)?;
    // Plain http only to this machine (a feed under test), and never after https.
    let plain = first.scheme() == "http";
    let check = |hop: &Url| match hop.scheme() {
        "https" => Ok(()),
        "http" if plain && loopback(hop) => Ok(()),
        scheme => bail!("{} over {scheme} refused", hop.host_str().unwrap_or_default()),
    };
    follow(first, check, |hop, first| {
        let none = || AutoHeaderValue::None;
        let request = if bare {
            AGENT.agent().get(hop.as_str()).config().user_agent(none()).accept(none()).accept_encoding(none()).build()
        } else {
            ask(hop)
        };
        since(request, etag.filter(|_| first)).call()
    })
}

/// Blocking GET of `len` bytes from `from`: a 206 starting there (shorter only at the file's end). A server that
/// ignores the range is an error, its body unread; another status (a redirect too: none is followed) comes back with
/// no body.
pub fn range(url: &str, from: u64, len: u64) -> Result<Response> {
    let url = parse(url)?;
    let host = url.host_str().unwrap_or_default();
    ensure!(url.scheme() == "https" || loopback(&url), "{host} over {} refused", url.scheme());
    ensure!(len > 0 && len <= MAX_BODY, "GET {host}: a range of {len} bytes");
    let last = from.checked_add(len - 1).ok_or_else(|| anyhow!("GET {host}: a range past the end"))?;
    // Offsets count the stored bytes: an encoded answer would shift them.
    let request = ask(&url).header("Range", format!("bytes={from}-{last}")).header("Accept-Encoding", "identity");
    let mut answer = request.call().map_err(|e| failed("GET", &url, e))?;
    let status = answer.status().as_u16();
    if status != 206 {
        ensure!(status >= 300, "GET {host}: the server ignores ranges");
        return Ok(Response::of(&answer, Vec::new()));
    }
    let span = answer.headers().get("content-range").and_then(|v| v.to_str().ok()).and_then(content_range);
    // All that was asked, or less only up to the file's end.
    let whole = |&(first, end, size): &(u64, u64, Option<u64>)| {
        first == from && first <= end && (end == last || end < last && size == Some(end + 1))
    };
    let Some((first, end, _)) = span.filter(whole) else { bail!("GET {host}: a range other than {from}-{last}") };
    let body = answer.body_mut().with_config().limit(len).read_to_vec().map_err(|e| failed("read", &url, e))?;
    ensure!(body.len() as u64 == end - first + 1, "GET {host}: {} bytes of {from}-{end}", body.len());
    Ok(Response::of(&answer, body))
}

/// `bytes <first>-<last>/<size>`, the size past `last`; `None` when the server does not know it (`*`).
fn content_range(value: &str) -> Option<(u64, u64, Option<u64>)> {
    let (span, size) = value.strip_prefix("bytes ")?.split_once('/')?;
    let (first, last) = span.split_once('-')?;
    let last = last.parse().ok()?;
    let size = match size {
        "*" => None,
        size => Some(size.parse().ok().filter(|size| *size > last)?),
    };
    Some((first.parse().ok()?, last, size))
}

#[cfg(test)]
mod tests {
    use std::{
        io::{Read, Write},
        net::TcpListener,
        thread,
    };

    use super::*;

    const OK: &[u8] = b"HTTP/1.1 200 OK\r\nContent-Length: 2\r\nConnection: close\r\n\r\nok";

    /// GitHub answers a conditional request with a 304 that names an encoding and sends no body.
    #[test]
    fn a_not_modified_answer_that_names_an_encoding_has_no_body() {
        let (url, server) = serve(b"HTTP/1.1 304 Not Modified\r\nETag: \"x\"\r\nContent-Encoding: gzip\r\nConnection: close\r\n\r\n");
        let response = get(&url, Some("x")).unwrap();
        server.join().unwrap();
        assert_eq!((response.status, response.etag.as_deref(), response.body.len()), (304, Some("x"), 0));
    }

    #[test]
    fn a_bad_etag_asks_unconditionally_and_errors_name_the_host_alone() {
        let (url, server) = serve(OK);
        let response = get(&url, Some("bad\ntag")).unwrap();
        server.join().unwrap();
        assert_eq!((response.status, response.body.as_slice()), (200, b"ok".as_slice()));
        let addr = url.trim_start_matches("http://").trim_end_matches("/file");
        let err = get(&format!("https://user:secret@{addr}/feed?token=SECRET"), None).err().unwrap();
        let msg = format!("{err:#}");
        assert!(!msg.contains("secret") && !msg.contains("SECRET") && !msg.contains("user"), "{msg}");
        assert!(get("http://example.com/feed", None).is_err());
    }

    #[test]
    fn a_named_domain_is_asked_as_its_agent_and_a_bare_get_as_none() {
        name_as("127.0.0.1", "Named/1");
        let (url, server) = serve(OK);
        get(&url, None).unwrap();
        assert!(server.join().unwrap().contains("user-agent: named/1"));

        let (url, server) = serve(OK);
        assert_eq!(get_bare(&url).unwrap().body, b"ok");
        let asked = server.join().unwrap();
        assert!(["user-agent", "accept"].iter().all(|name| !asked.contains(name)), "{asked}");
    }

    #[test]
    fn a_socket_windows_refuses_is_reported_as_blocked() {
        let url = parse("https://example.com/feed").unwrap();
        failed("GET", &url, ureq::Error::Io(io::Error::from_raw_os_error(WSAEACCES)));
        assert_eq!(trouble::heard().unwrap().try_recv().ok(), Some(Trouble::NetworkBlocked));
    }

    #[test]
    fn a_chosen_proxy_carries_requests_but_this_machines() {
        let (proxy, asked) = serve(b"HTTP/1.1 403 Forbidden\r\nContent-Length: 0\r\nConnection: close\r\n\r\n");
        set_proxy(proxy.trim_start_matches("http://").trim_end_matches("/file")).unwrap();
        let (url, server) = serve(OK);
        let direct = get(&url, None).map(|response| response.status);
        let proxied = get("https://example.com/feed", None).map(|response| response.status);
        set_proxy("").unwrap();
        assert_eq!(direct.unwrap(), 200);
        assert!(server.join().unwrap().starts_with("get /file"));
        let asked = asked.join().unwrap();
        assert!(proxied.is_err() && asked.starts_with("connect example.com:443"), "{proxied:?} {asked}");
    }

    #[test]
    fn a_rate_limited_refusal_says_how_long_to_wait() {
        let refused = |answer: &[u8]| {
            let (url, server) = serve(answer);
            let response = get(&url, None).unwrap();
            server.join().unwrap();
            (response.status, response.wait.map(|wait| wait.as_secs().div_ceil(60)))
        };
        assert_eq!(refused(b"HTTP/1.1 429 Too Many\r\nRetry-After: 120\r\nContent-Length: 0\r\nConnection: close\r\n\r\n"), (429, Some(2)));
        let reset = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_secs() + 600;
        let date = chrono::DateTime::from_timestamp(reset as i64, 0).unwrap().format("%a, %d %b %Y %H:%M:%S GMT").to_string();
        let later = format!("HTTP/1.1 429 Too Many\r\nRetry-After: {date}\r\nContent-Length: 0\r\nConnection: close\r\n\r\n");
        assert_eq!(refused(later.as_bytes()), (429, Some(10)));
        let spent = format!(
            "HTTP/1.1 403 Forbidden\r\nX-RateLimit-Remaining: 0\r\nX-RateLimit-Reset: {reset}\r\nContent-Length: 0\r\nConnection: close\r\n\r\n"
        );
        assert_eq!(refused(spent.as_bytes()), (403, Some(10)));
        let forbidden = b"HTTP/1.1 403 Forbidden\r\nX-RateLimit-Remaining: 12\r\nX-RateLimit-Reset: 1\r\nContent-Length: 0\r\nConnection: close\r\n\r\n";
        assert_eq!(refused(forbidden), (403, None));
    }

    #[test]
    fn a_host_is_under_its_domain_and_its_subdomains_only() {
        assert!(under("wemod.com", "wemod.com") && under("storage-cdn.wemod.com", "wemod.com"));
        assert!(!under("notwemod.com", "wemod.com") && !under("wemod.com.evil.io", "wemod.com"));
    }

    /// Serves one request with `answer`, giving back what was asked.
    fn serve(answer: &[u8]) -> (String, thread::JoinHandle<String>) {
        let answer = answer.to_vec();
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let url = format!("http://{}/file", listener.local_addr().unwrap());
        let server = thread::spawn(move || {
            let (mut stream, _) = listener.accept().unwrap();
            let (mut asked, mut chunk) = (Vec::new(), [0; 1024]);
            // A head may come in pieces.
            while !asked.windows(4).any(|end| end == b"\r\n\r\n") {
                match stream.read(&mut chunk).unwrap() {
                    0 => break,
                    read => asked.extend_from_slice(&chunk[..read]),
                }
            }
            stream.write_all(&answer).unwrap();
            String::from_utf8_lossy(&asked).to_lowercase()
        });
        (url, server)
    }

    #[test]
    fn an_open_stream_is_the_body_unread_and_another_status_has_none() {
        let (url, server) = serve(b"HTTP/1.1 200 OK\r\nContent-Length: 5\r\nConnection: close\r\n\r\nhello");
        let mut stream = open(&url).unwrap();
        server.join().unwrap();
        let mut body = String::new();
        stream.body.read_to_string(&mut body).unwrap();
        assert_eq!((stream.status, stream.len, body.as_str()), (200, Some(5), "hello"));

        let (url, server) = serve(b"HTTP/1.1 404 Not Found\r\nContent-Length: 4\r\nConnection: close\r\n\r\ngone");
        let mut stream = open(&url).unwrap();
        server.join().unwrap();
        let mut body = Vec::new();
        stream.body.read_to_end(&mut body).unwrap();
        assert_eq!((stream.status, stream.len, body.len()), (404, None, 0));
    }

    #[test]
    fn a_saved_body_is_whole_and_within_its_limit_or_an_error() {
        let saved = |answer: &[u8], limit| {
            let (url, server) = serve(answer);
            let mut out = Vec::new();
            let done = save(&url, limit, &mut out, |_, _| true);
            server.join().unwrap();
            done.map(|done| (done, out))
        };
        let hello = b"HTTP/1.1 200 OK\r\nContent-Length: 5\r\nConnection: close\r\n\r\nhello";
        assert_eq!(saved(hello, 5).unwrap(), (5, b"hello".to_vec()));
        assert!(saved(hello, 4).is_err());
        let cut = b"HTTP/1.1 200 OK\r\nContent-Length: 9\r\nConnection: close\r\n\r\nhello";
        assert!(saved(cut, 9).is_err());
    }

    #[test]
    fn a_range_is_its_bytes_and_a_server_that_ignores_it_an_error() {
        let (url, server) =
            serve(b"HTTP/1.1 206 Partial Content\r\nContent-Range: bytes 10-13/100\r\nContent-Length: 4\r\nConnection: close\r\n\r\nabcd");
        let response = range(&url, 10, 4).unwrap();
        let asked = server.join().unwrap();
        assert!(asked.contains("range: bytes=10-13") && asked.contains("accept-encoding: identity"), "{asked}");
        assert_eq!((response.status, response.body.as_slice()), (206, &b"abcd"[..]));

        let (url, server) = serve(b"HTTP/1.1 200 OK\r\nContent-Length: 4\r\nConnection: close\r\n\r\nabcd");
        assert!(range(&url, 10, 4).is_err());
        server.join().unwrap();

        let (url, server) =
            serve(b"HTTP/1.1 206 Partial Content\r\nContent-Range: bytes 0-3/100\r\nContent-Length: 4\r\nConnection: close\r\n\r\nabcd");
        assert!(range(&url, 10, 4).is_err(), "another range than asked");
        server.join().unwrap();

        let (url, server) =
            serve(b"HTTP/1.1 206 Partial Content\r\nContent-Range: bytes 10-11/100\r\nContent-Length: 2\r\nConnection: close\r\n\r\nab");
        assert!(range(&url, 10, 4).is_err(), "short before the end");
        server.join().unwrap();

        let (url, server) =
            serve(b"HTTP/1.1 206 Partial Content\r\nContent-Range: bytes 10-13/12\r\nContent-Length: 4\r\nConnection: close\r\n\r\nabcd");
        assert!(range(&url, 10, 4).is_err(), "a size before its end");
        server.join().unwrap();

        let (url, server) =
            serve(b"HTTP/1.1 206 Partial Content\r\nContent-Range: bytes 10-11/12\r\nContent-Length: 2\r\nConnection: close\r\n\r\nab");
        assert_eq!(range(&url, 10, 4).unwrap().body, b"ab", "short at the end");
        server.join().unwrap();

        let (url, server) = serve(b"HTTP/1.1 404 Not Found\r\nContent-Length: 0\r\nConnection: close\r\n\r\n");
        assert_eq!(range(&url, 0, 4).unwrap().status, 404);
        server.join().unwrap();
    }
}
