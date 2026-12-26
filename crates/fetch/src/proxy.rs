//! The proxy a request takes: the user's address, else the environment's (`ALL_PROXY`, `HTTPS_PROXY`, `HTTP_PROXY`,
//! `NO_PROXY`), else Windows' own setting; this machine always directly. Asked per request, so a proxy app switched on
//! while Impulse runs applies at once.

use std::{env, sync::Once};

use anyhow::{Result, anyhow};
use parking_lot::{Mutex, RwLock};
use ureq::{Agent, Proxy, config::ConfigBuilder, typestate::AgentScope};

const SETTINGS: &str = r"Software\Microsoft\Windows\CurrentVersion\Internet Settings";
/// Never through a proxy: a local feed under test, Drive's fake.
const LOOPBACK: [&str; 4] = ["localhost", "127.0.0.1", "::1", "[::1]"];

static CHOSEN: RwLock<Option<Proxy>> = RwLock::new(None);
static SCRIPT: Once = Once::new();

/// The user's proxy (`host:port`, `http://`, `socks5://`, credentials before an `@`); empty follows the environment and
/// Windows. One that does not parse is an error, and what was in force stays.
pub fn set_proxy(address: &str) -> Result<()> {
    let chosen = match address.trim() {
        "" => None,
        address => Some(parse(address).ok_or_else(|| anyhow!("not a proxy address"))?),
    };
    *CHOSEN.write() = chosen;
    Ok(())
}

/// `address` as a proxy with this machine left out; an error never quotes it, as it may hold a password.
fn parse(address: &str) -> Option<Proxy> {
    // ureq takes a port past 65535 and falls back to the scheme's own.
    let authority = address.split_once("://").map_or(address, |(_, rest)| rest).split('/').next()?;
    let host = authority.rsplit_once('@').map_or(authority, |(_, host)| host);
    let port = host.rsplit_once(']').map_or(host, |(_, port)| port).rsplit_once(':').map(|(_, port)| port);
    if !port.is_none_or(|port| port.parse::<u16>().is_ok_and(|port| port > 0)) {
        return None;
    }
    excepting(&Proxy::new(address).ok()?, [])
}

/// `proxy` with `exceptions` and this machine bypassing it.
fn excepting<'a>(proxy: &Proxy, exceptions: impl IntoIterator<Item = &'a str>) -> Option<Proxy> {
    let mut builder = Proxy::builder(proxy.protocol()).host(proxy.host()).port(proxy.port());
    if let Some(user) = proxy.username() {
        builder = builder.username(user);
    }
    if let Some(password) = proxy.password() {
        builder = builder.password(password);
    }
    for host in LOOPBACK.into_iter().chain(exceptions).map(str::trim).filter(|host| !host.is_empty()) {
        builder = builder.no_proxy(host);
    }
    builder.build().ok()
}

/// An agent of the options `config` gives, through the proxy in force, built again when that changes.
pub struct Proxied {
    config: fn() -> ConfigBuilder<AgentScope>,
    made: Mutex<Option<(Option<Proxy>, Agent)>>,
}

impl Proxied {
    pub const fn new(config: fn() -> ConfigBuilder<AgentScope>) -> Self {
        Self { config, made: Mutex::new(None) }
    }

    pub fn agent(&self) -> Agent {
        let proxy = current();
        let mut made = self.made.lock();
        match &*made {
            Some((was, agent)) if *was == proxy => agent.clone(),
            _ => {
                let agent: Agent = (self.config)().proxy(proxy.clone()).build().into();
                *made = Some((proxy, agent.clone()));
                agent
            }
        }
    }
}

fn current() -> Option<Proxy> {
    let chosen = CHOSEN.read().clone();
    chosen.or_else(environment).or_else(windows)
}

/// As ureq reads it, with this machine left out.
fn environment() -> Option<Proxy> {
    let var = |names: &[&str]| names.iter().find_map(|name| env::var(name).ok().filter(|value| !value.trim().is_empty()));
    let address = var(&["ALL_PROXY", "all_proxy", "HTTPS_PROXY", "https_proxy", "HTTP_PROXY", "http_proxy"])?;
    let exceptions = var(&["NO_PROXY", "no_proxy"]).unwrap_or_default();
    excepting(&Proxy::new(&address).ok()?, exceptions.split(','))
}

/// Windows' manual proxy, when it is on.
fn windows() -> Option<Proxy> {
    let key = windows_registry::CURRENT_USER.open(SETTINGS).ok()?;
    if key.get_string("AutoConfigURL").is_ok_and(|script| !script.is_empty()) {
        SCRIPT.call_once(|| log::info!("fetch: Windows' proxy setup script is not read"));
    }
    if key.get_u32("ProxyEnable").ok()? == 0 {
        return None;
    }
    system(&key.get_string("ProxyServer").ok()?, &key.get_string("ProxyOverride").unwrap_or_default())
}

/// `ProxyServer` (`host:port`, or per scheme: `http=host:port;https=host:port;socks=host:port`) as an https request
/// takes it, as WinINet does: its own entry, else SOCKS, else none. `ProxyOverride`'s hosts are exceptions (`<local>`,
/// single-label names, is left out: none is asked).
fn system(server: &str, exceptions: &str) -> Option<Proxy> {
    let entry = |scheme: &str| server.split(';').find_map(|entry| entry.trim().strip_prefix(scheme)?.strip_prefix('='));
    let (protocol, address) = match server.contains('=') {
        true => entry("https").map(|address| ("http", address)).or_else(|| entry("socks").map(|address| ("socks4", address)))?,
        false => ("http", server),
    };
    let address = address.trim();
    let address = if address.contains("://") { address.to_owned() } else { format!("{protocol}://{address}") };
    excepting(&Proxy::new(&address).ok()?, exceptions.split(';').filter(|host| host.trim() != "<local>"))
}

#[cfg(test)]
mod tests {
    use ureq::{ProxyProtocol, http::Uri};

    use super::*;

    fn of(server: &str) -> Option<(ProxyProtocol, String, u16)> {
        system(server, "").map(|proxy| (proxy.protocol(), proxy.host().to_owned(), proxy.port()))
    }

    fn uri(host: &str) -> Uri {
        format!("https://{host}/").parse().unwrap()
    }

    #[test]
    fn windows_proxy_server_is_read_as_an_https_request_takes_it() {
        let http = |host: &str, port| Some((ProxyProtocol::Http, host.to_owned(), port));
        assert_eq!(of("127.0.0.1:7890"), http("127.0.0.1", 7890));
        assert_eq!(of("http=a:1;https=b:2;ftp=c:3"), http("b", 2));
        assert_eq!(of("https=http://b:2"), http("b", 2));
        assert_eq!(of("http=a:1;socks=s:1080"), Some((ProxyProtocol::Socks4, "s".to_owned(), 1080)));
        assert_eq!(of("http=a:1"), None, "an http-only proxy is not asked for https");
    }

    #[test]
    fn windows_exceptions_and_this_machine_bypass_the_proxy() {
        let proxy = system("p:1", "*.lan;192.168.*;<local>;example.com").unwrap();
        assert!(proxy.is_no_proxy(&uri("nas.lan")) && proxy.is_no_proxy(&uri("192.168.1.5")));
        assert!(proxy.is_no_proxy(&uri("example.com")) && !proxy.is_no_proxy(&uri("github.com")));
        assert!(["localhost", "127.0.0.1", "[::1]"].iter().all(|host| proxy.is_no_proxy(&uri(host))));
    }

    #[test]
    fn a_chosen_address_parses_or_is_refused_without_quoting_it() {
        for address in ["127.0.0.1:7890", "host", "socks5://user:secret@host:1080", "http://[::1]:8080/"] {
            assert!(parse(address).is_some(), "{address}");
        }
        for address in ["http://user:secret@", "127.0.0.1:65536", "host:0", "host:port"] {
            assert!(parse(address).is_none(), "{address}");
        }
        let refused = format!("{:#}", set_proxy("http://user:secret@").unwrap_err());
        assert!(!refused.contains("secret"), "{refused}");
    }
}
