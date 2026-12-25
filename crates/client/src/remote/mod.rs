//! The remote panel's devices: a one-time code the window shows, which a device trades for a token it keeps as a
//! cookie. Only the token's hash is kept. Pairing runs on the monotonic clock. And the networks it may listen on.

mod layers;

use std::{
    net::Ipv4Addr,
    time::{Duration, Instant},
};

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use crate::storage::{hex, random_hex};

pub const CODE_LIFE: Duration = Duration::from_secs(5 * 60);
/// What Impulse's Android app adds to its WebView's User-Agent, and the client it is named by.
const APP: &str = "ImpulseApp";
const APP_CLIENT: &str = "Impulse";
/// Wrong codes in a row that lock pairing for `LOCK`.
const TRIES: u32 = 5;
const LOCK: Duration = Duration::from_secs(60);

/// An address this PC has on a private network or Tailscale's, with its adapter's name.
#[derive(Clone, Debug, PartialEq)]
pub struct Network {
    pub adapter: String,
    pub ip: Ipv4Addr,
    /// The one the route outside takes: the server's unless another is chosen.
    pub routed: bool,
}

/// The code on screen and the wrong tries against it.
#[derive(Default)]
pub struct Pairing {
    code: Option<(String, Instant)>,
    wrong: u32,
    locked: Option<Instant>,
}

impl Pairing {
    /// The code to show: the current one, or a new one once it expired or was used.
    pub fn code(&mut self, now: Instant) -> &str {
        if self.code.as_ref().is_none_or(|(_, made)| now >= *made + CODE_LIFE) {
            self.code = Some((random_hex::<16>(), now));
        }
        &self.code.as_ref().expect("made above").0
    }

    /// Uses the code once; wrong tries lock pairing for a while.
    pub fn redeem(&mut self, code: &str, now: Instant) -> bool {
        if self.locked.is_some_and(|until| now < until) {
            return false;
        }
        let valid = self.code.as_ref().is_some_and(|(kept, made)| now < *made + CODE_LIFE && same(kept.as_bytes(), code.as_bytes()));
        if valid {
            (self.code, self.wrong) = (None, 0);
        } else {
            self.wrong += 1;
            if self.wrong == TRIES {
                (self.wrong, self.locked) = (0, Some(now + LOCK));
            }
        }
        valid
    }
}

#[derive(Serialize, Deserialize, Clone, PartialEq, Debug)]
pub struct Device {
    pub id: u32,
    /// The phone's model where known, else its system; empty when unknown.
    pub name: String,
    /// The app or browser it paired through, by its own name; empty when unknown.
    #[serde(default)]
    pub client: String,
    // SHA-256 of its token, hex.
    hash: String,
    #[serde(default, flatten, deserialize_with = "layers::read")]
    choices: layers::Choices,
}

impl Device {
    /// Paired through Impulse's Android app.
    pub fn in_app(&self) -> bool {
        self.client == APP_CLIENT
    }
}

/// The paired devices, a `Stored` file.
#[derive(Serialize, Deserialize, Default)]
#[serde(default)]
pub struct Devices {
    list: Vec<Device>,
    next: u32,
}

impl Devices {
    pub fn list(&self) -> &[Device] {
        &self.list
    }

    pub fn has(&self, id: u32) -> bool {
        self.list.iter().any(|device| device.id == id)
    }

    /// A new device named from its User-Agent; its token, to give it once.
    pub fn add(&mut self, user_agent: &str) -> String {
        // A file without `next` still never gives a kept id twice.
        let id = self.next.max(self.list.iter().map(|device| device.id.saturating_add(1)).max().unwrap_or(0));
        self.next = id.saturating_add(1);
        let token = random_hex::<32>();
        self.list.push(Device {
            id,
            name: name(user_agent),
            client: client(user_agent).to_owned(),
            hash: hash(&token),
            choices: layers::Choices::default(),
        });
        token
    }

    pub fn find(&self, token: &str) -> Option<u32> {
        let hash = hash(token);
        self.list.iter().find(|device| device.hash == hash).map(|device| device.id)
    }

    pub fn revoke(&mut self, id: u32) {
        self.list.retain(|device| device.id != id);
    }
}

/// What a person would call the device, empty when unknown; a User-Agent is remote data.
fn name(user_agent: &str) -> String {
    const KNOWN: [&str; 6] = ["iPhone", "iPad", "Android", "Windows", "Mac OS", "Linux"];
    model(user_agent).or_else(|| KNOWN.into_iter().find(|known| user_agent.contains(known))).unwrap_or_default().to_owned()
}

/// An Android model where the User-Agent still names it, before ` Build/`: a WebView's does, Chrome's says `K`,
/// Firefox's `Mobile`.
fn model(user_agent: &str) -> Option<&str> {
    let model = user_agent.split([';', '(', ')']).find_map(|field| field.split_once(" Build/"))?.0.trim();
    let plain = model.chars().all(|c| c.is_ascii_alphanumeric() || " -_.+".contains(c));
    (plain && (2..=40).contains(&model.len())).then_some(model)
}

/// Edge, Opera and Samsung's say Chrome too, and Chrome's says Safari: the first match wins.
fn client(user_agent: &str) -> &'static str {
    const KNOWN: [(&str, &str); 10] = [
        (APP, APP_CLIENT),
        ("Edg", "Edge"),
        ("OPR/", "Opera"),
        ("OPT/", "Opera"),
        ("SamsungBrowser/", "Samsung Internet"),
        ("Firefox/", "Firefox"),
        ("FxiOS/", "Firefox"),
        ("CriOS/", "Chrome"),
        ("Chrome/", "Chrome"),
        ("Safari/", "Safari"),
    ];
    KNOWN.iter().find(|(mark, _)| user_agent.contains(mark)).map_or("", |(_, name)| name)
}

fn hash(token: &str) -> String {
    hex(&Sha256::digest(token.as_bytes()))
}

/// Equal without a time that tells how much of `a` matched.
fn same(a: &[u8], b: &[u8]) -> bool {
    a.len() == b.len() && a.iter().zip(b).fold(0, |diff, (a, b)| diff | (a ^ b)) == 0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_code_works_once_and_not_after_five_minutes() {
        let (mut pairing, start) = (Pairing::default(), Instant::now());
        let at = |seconds| start + Duration::from_secs(seconds);
        let code = pairing.code(start).to_owned();
        assert_eq!(pairing.code(at(299)), code);
        assert!(pairing.redeem(&code, at(100)) && !pairing.redeem(&code, at(101)));
        let late = pairing.code(at(200)).to_owned();
        assert!(late != code && !pairing.redeem(&late, at(200) + CODE_LIFE));
    }

    #[test]
    fn five_wrong_codes_lock_pairing_for_a_minute_from_the_fifth() {
        let (mut pairing, start) = (Pairing::default(), Instant::now());
        let at = |seconds| start + Duration::from_secs(seconds);
        let code = pairing.code(start).to_owned();
        assert!(!pairing.redeem("wrong", start));
        for _ in 1..TRIES {
            assert!(!pairing.redeem("wrong", at(59)));
        }
        assert!(!pairing.redeem(&code, at(59) + LOCK - Duration::from_secs(1)));
        assert!(pairing.redeem(&code, at(59) + LOCK));
    }

    #[test]
    fn a_token_finds_its_device_until_revoked() {
        let mut devices = Devices::default();
        let token = devices.add("Mozilla/5.0 (Linux; Android 14)");
        let other = devices.add("Mozilla/5.0 (iPhone; CPU iPhone OS 17_0)");
        assert_eq!(devices.find(&token), Some(0));
        assert_eq!((devices.list[0].name.as_str(), devices.list[1].name.as_str()), ("Android", "iPhone"));
        assert!(!serde_json::to_string(&devices).unwrap().contains(&token));
        devices.revoke(0);
        assert_eq!((devices.find(&token), devices.find(&other)), (None, Some(1)));
        let mut kept: Devices = serde_json::from_str(r#"{ "list": [{ "id": 4, "name": "", "hash": "" }] }"#).unwrap();
        kept.add("");
        assert_eq!(kept.list[1].id, 5);
    }

    #[test]
    fn a_device_is_named_by_its_model_or_system_and_its_client() {
        let named = |agent| {
            let mut devices = Devices::default();
            devices.add(agent);
            let device = devices.list.remove(0);
            (device.name, device.client)
        };
        let app = "Mozilla/5.0 (Linux; Android 14; Pixel 8 Build/AP2A.240805.005; wv) AppleWebKit/537.36 (KHTML, like Gecko) \
                   Version/4.0 Chrome/131.0.0.0 Mobile Safari/537.36 ImpulseApp";
        assert_eq!(named(app), ("Pixel 8".into(), "Impulse".into()));
        let chrome = "Mozilla/5.0 (Linux; Android 10; K) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/131.0.0.0 Mobile Safari/537.36";
        assert_eq!(named(chrome), ("Android".into(), "Chrome".into()));
        let edge =
            "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/131.0.0.0 Safari/537.36 Edg/131.0.0.0";
        assert_eq!(named(edge), ("Windows".into(), "Edge".into()));
        let safari = "Mozilla/5.0 (iPhone; CPU iPhone OS 17_0 like Mac OS X) AppleWebKit/605.1.15 (KHTML, like Gecko) Version/17.0 Mobile/15E148 Safari/604.1";
        assert_eq!(named(safari), ("iPhone".into(), "Safari".into()));
        let firefox = "Mozilla/5.0 (Android 15; Mobile; rv:136.0) Gecko/136.0 Firefox/136.0";
        assert_eq!(named(firefox), ("Android".into(), "Firefox".into()));
        let localized = "Mozilla/5.0 (Linux; U; Android 16; en-US; motorola edge Build/U1ENR37H.52-81-4; wv) AppleWebKit/537.36";
        assert_eq!(named(localized).0, "motorola edge");
    }

    #[test]
    fn only_a_device_paired_through_the_app_is_in_app() {
        let mut devices = Devices::default();
        devices.add("Mozilla/5.0 (Linux; Android 14; Pixel 8 Build/AP2A.240805.005; wv) Chrome/131.0.0.0 Mobile Safari/537.36 ImpulseApp");
        devices.add("Mozilla/5.0 (Linux; Android 10; K) Chrome/131.0.0.0 Mobile Safari/537.36");
        assert_eq!(devices.list.iter().map(Device::in_app).collect::<Vec<_>>(), [true, false]);
    }
}
