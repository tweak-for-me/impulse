//! Windows Firewall as the remote panel needs it: whether a device on this network reaches a program, a way to let it
//! in, and the page where the network's profile is chosen.

mod elevate;
mod network;
mod policy;

use std::{net::SocketAddr, path::Path};

pub use elevate::{allow, open_network_settings};

const DOMAIN: i32 = 1;
const PRIVATE: i32 = 2;
const PUBLIC: i32 = 4;
const TCP: i32 = 6;
const ANY_PROTOCOL: i32 = 256;

/// Whether a device on this network reaches the program.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Reach {
    Open,
    /// A rule or the default keeps it out of a private network.
    Blocked,
    /// The network is Public, where nothing lets it in.
    Public,
}

/// What the policy says of `program` listening on TCP `address`, by its network's profile (every active one when that
/// cannot be told); `None` when it cannot be read.
pub fn reach(program: &Path, address: SocketAddr) -> Option<Reach> {
    match policy::read(&program.to_string_lossy(), address) {
        Ok(policy) => Some(judge(&policy)),
        Err(e) => {
            log::warn!("firewall policy not read: {e:#}");
            None
        }
    }
}

/// A network profile the computer is on now.
struct Profile {
    kind: i32,
    on: bool,
    block_all: bool,
    allow_by_default: bool,
}

/// An enabled inbound rule that covers the program's port.
struct Rule {
    profiles: i32,
    allow: bool,
}

struct Policy {
    active: Vec<Profile>,
    rules: Vec<Rule>,
}

/// A block wins over an allow, a rule over the profile's default.
fn judge(policy: &Policy) -> Reach {
    let open = |profile: &Profile| {
        let covering = || policy.rules.iter().filter(|rule| rule.profiles & profile.kind != 0);
        let (blocked, allowed) = (covering().any(|rule| !rule.allow), covering().any(|rule| rule.allow));
        !profile.on || !profile.block_all && !blocked && (allowed || profile.allow_by_default)
    };
    let mut closed = policy.active.iter().filter(|profile| !open(profile));
    match closed.next() {
        None => Reach::Open,
        Some(first) if first.kind == PUBLIC || closed.any(|profile| profile.kind == PUBLIC) => Reach::Public,
        Some(_) => Reach::Blocked,
    }
}

/// What traffic a rule covers, as the policy lists it.
#[derive(Default)]
struct Scope {
    /// Empty: every program.
    app: String,
    protocol: i32,
    ports: String,
    local: String,
    remote: String,
    interface_types: String,
    /// Kept to a service, a packaged app, a user or named interfaces.
    narrowed: bool,
}

impl Scope {
    /// Covers `program` on TCP `address` for a device on its network. A narrower rule counts for nothing: one that lets
    /// every program in only on another address (a VPN's) must not read as open.
    fn covers(&self, program: &str, address: SocketAddr) -> bool {
        let port = address.port();
        // Listed as `address/mask` or `first-last`.
        let served = |listed: &str| listed.trim().split(['/', '-']).next().is_some_and(|ip| ip.parse() == Ok(address.ip()));
        let any = |list: &str| matches!(list.trim(), "" | "*");
        let ported = |range: &str| match range.split_once('-') {
            Some((low, high)) => {
                low.trim().parse().is_ok_and(|low: u16| low <= port) && high.trim().parse().is_ok_and(|high: u16| port <= high)
            }
            None => range.trim().parse() == Ok(port),
        };
        let subnet = |address: &str| address.trim().eq_ignore_ascii_case("LocalSubnet");
        !self.narrowed
            && (self.app.is_empty() || self.app.eq_ignore_ascii_case(program))
            && matches!(self.protocol, TCP | ANY_PROTOCOL)
            && (any(&self.ports) || self.ports.split(',').any(ported))
            && (any(&self.local) || self.local.split(',').any(served))
            && (any(&self.remote) || self.remote.split(',').any(subnet))
            && matches!(self.interface_types.trim(), "" | "All")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXE: &str = r"C:\Apps\Impulse.exe";

    fn private(rules: Vec<Rule>) -> Policy {
        Policy { active: vec![Profile { kind: PRIVATE, on: true, block_all: false, allow_by_default: false }], rules }
    }

    #[test]
    fn a_block_wins_over_an_allow_and_a_rule_over_the_default() {
        assert_eq!(judge(&private(vec![])), Reach::Blocked);
        assert_eq!(judge(&private(vec![Rule { profiles: PRIVATE, allow: true }])), Reach::Open);
        let both = vec![Rule { profiles: PRIVATE, allow: true }, Rule { profiles: PRIVATE | PUBLIC, allow: false }];
        assert_eq!(judge(&private(both)), Reach::Blocked);
        assert_eq!(judge(&private(vec![Rule { profiles: PUBLIC, allow: true }])), Reach::Blocked, "another profile's rule");
        let off = Policy { active: vec![Profile { kind: PRIVATE, on: false, block_all: true, allow_by_default: false }], rules: vec![] };
        assert_eq!(judge(&off), Reach::Open);
    }

    #[test]
    fn a_public_network_that_keeps_it_out_says_so() {
        let public = Profile { kind: PUBLIC, on: true, block_all: false, allow_by_default: false };
        let private = Profile { kind: PRIVATE, on: true, block_all: false, allow_by_default: false };
        let policy = Policy { active: vec![private, public], rules: vec![Rule { profiles: PRIVATE | DOMAIN, allow: true }] };
        assert_eq!(judge(&policy), Reach::Public);
    }

    /// Reads this machine's policy: `IMPULSE_FIREWALL=<exe>@<ip>:<port> cargo test -p firewall -- --ignored --nocapture`.
    #[test]
    #[ignore]
    fn reads_this_machines_policy() {
        let asked = std::env::var("IMPULSE_FIREWALL").expect("IMPULSE_FIREWALL=<exe>@<ip>:<port>");
        let (exe, address) = asked.rsplit_once('@').expect("<exe>@<ip>:<port>");
        let address: SocketAddr = address.parse().expect("an address");
        let SocketAddr::V4(v4) = address else { panic!("an IPv4 address") };
        let _com = policy::Com::start();
        println!("{asked}: {:?}, the network's profile {:?}", reach(Path::new(exe), address), network::kind(*v4.ip()));
    }

    #[test]
    fn a_rule_covers_its_program_protocol_ports_and_the_lan() {
        let at = |port| SocketAddr::from(([192, 168, 8, 10], port));
        let rule = |app: &str, protocol, ports: &str| Scope { app: app.into(), protocol, ports: ports.into(), ..Scope::default() };
        assert!(rule(r"c:\apps\impulse.exe", TCP, "").covers(EXE, at(8742)), "a path's case");
        assert!(rule("", ANY_PROTOCOL, "*").covers(EXE, at(8742)), "every program");
        assert!(rule(EXE, TCP, "80, 8742-8761").covers(EXE, at(8750)));
        assert!(!rule(EXE, TCP, "8743-8761").covers(EXE, at(8742)));
        assert!(!rule(EXE, 17, "").covers(EXE, at(8742)), "UDP");
        assert!(!rule(EXE, TCP, "RPC").covers(EXE, at(8742)), "a keyword");
        assert!(!rule(r"C:\Other.exe", TCP, "").covers(EXE, at(8742)));
        let vpn = Scope { local: "fd7a::1,100.64.0.2/255.255.255.255".into(), ..rule("", ANY_PROTOCOL, "*") };
        assert!(vpn.covers(EXE, SocketAddr::from(([100, 64, 0, 2], 8742))), "served on it");
        assert!(!vpn.covers(EXE, at(8742)), "another address's");
        assert!(Scope { remote: "LocalSubnet".into(), ..rule(EXE, TCP, "") }.covers(EXE, at(8742)));
        assert!(!Scope { narrowed: true, ..rule("", ANY_PROTOCOL, "") }.covers(EXE, at(8742)), "a packaged app's");
    }
}
