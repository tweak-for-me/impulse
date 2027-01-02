//! Every hop uses the same host policy, including a server's request to wait.

use std::{
    cell::{Cell, RefCell},
    collections::{HashMap, VecDeque},
    sync::Arc,
    time::{Duration, Instant},
};

use model::extensions::Lifetime;
use parking_lot::Mutex;
use sdk::wire::{self, ErrorKind};

use crate::{discovery::Paces, runtime::Net, scope::Scope};

/// To a host that asks for no pace of its own.
const USUAL: (usize, Duration) = (1, Duration::from_millis(100));

#[derive(Default)]
struct Pace {
    paces: Paces,
    /// When the last requests to each host went or will go, as many as its pace counts.
    sent: HashMap<String, VecDeque<Instant>>,
    pauses: HashMap<String, (Instant, u16)>,
}

impl Pace {
    fn reserve(&mut self, host: &str, now: Instant, media: bool) -> Option<Duration> {
        if self.pauses.get(host).is_some_and(|(at, _)| *at > now) {
            return None;
        }
        // The native tile and offline queues already limit concurrency.
        if media {
            return Some(Duration::ZERO);
        }
        let own = self.paces.get(host).map(|pace| (pace.requests as usize, Duration::from_secs(pace.seconds.into())));
        let (most, within) = own.unwrap_or(USUAL);
        if self.sent.len() >= 256 {
            self.sent.retain(|host, sent| self.paces.contains_key(host) || sent.back().is_some_and(|at| *at + USUAL.1 > now));
            if self.sent.len() >= 256 && !self.sent.contains_key(host) {
                return None;
            }
        }
        let sent = self.sent.entry(host.to_owned()).or_default();
        let at = if sent.len() < most { now } else { now.max(sent[sent.len() - most] + within) };
        let delay = at - now;
        if delay > within.max(Duration::from_secs(1)) {
            return None;
        }
        sent.push_back(at);
        if sent.len() > most {
            sent.pop_front();
        }
        Some(delay)
    }

    fn response(&mut self, host: &str, status: u16, wait: Option<Duration>, now: Instant, media: bool) {
        let minimum = match status {
            403 if !media => Duration::from_secs(300),
            429 => Duration::from_secs(60),
            _ => Duration::ZERO,
        };
        let delay = if status == 429 { wait.unwrap_or(minimum) } else { minimum.max(wait.unwrap_or_default()) };
        let delay = delay.min(Duration::from_secs(u32::MAX.into()));
        if !delay.is_zero() {
            self.pauses.retain(|_, (at, _)| *at > now);
            let next = self.pauses.entry(host.to_owned()).or_insert((now, status));
            if now + delay > next.0 {
                *next = (now + delay, status);
            }
        }
    }
}

pub fn net(scope: Arc<Scope>, paces: Paces, life: Arc<Lifetime>) -> (Net, Net) {
    let pace = Arc::new(Mutex::new(Pace { paces, ..Pace::default() }));
    (transport(scope.clone(), life.clone(), pace.clone(), false), transport(scope, life, pace, true))
}

fn transport(scope: Arc<Scope>, life: Arc<Lifetime>, pace: Arc<Mutex<Pace>>, media: bool) -> Net {
    Arc::new(move |url, limit, left| {
        let deadline = Instant::now() + left;
        let last = RefCell::new(String::new());
        let limited = Cell::new(false);
        let allowed = |host: &str| {
            if !scope.hosts.allows(host) || !life.live() {
                return false;
            }
            last.replace(host.to_owned());
            let now = Instant::now();
            // What a site allows is asked of it before anything else, and is no page of it.
            let delay = pace.lock().reserve(host, now, media || url.ends_with("/robots.txt"));
            let Some(delay) = delay.filter(|d| now + *d < deadline) else {
                limited.set(true);
                return false;
            };
            if !delay.is_zero() {
                std::thread::sleep(delay);
                if pace.lock().pauses.get(host).is_some_and(|(at, _)| *at > Instant::now()) {
                    limited.set(true);
                    return false;
                }
            }
            life.live()
        };
        let error = |kind, message: String| Err(wire::Error::new(kind, message));
        match fetch::guarded(url, &allowed, limit, left) {
            Ok(response) => {
                // GitHub answers a spent limit with 403: with a time to wait it is no refusal.
                let status = if response.wait.is_some() { 429 } else { response.status };
                pace.lock().response(&last.into_inner(), status, response.wait, Instant::now(), media);
                if (200..300).contains(&status) {
                    Ok(response.body)
                } else {
                    error(status_kind(status), status_message(status, response.wait))
                }
            }
            Err(_) if limited.get() => {
                if let Some(&(until, status)) = pace.lock().pauses.get(&last.into_inner()) {
                    let wait = until.saturating_duration_since(Instant::now());
                    error(status_kind(status), status_message(status, Some(Duration::from_secs(wait.as_secs_f64().ceil() as u64))))
                } else {
                    error(ErrorKind::Offline, "host cooldown".into())
                }
            }
            Err(e) if e.downcast_ref::<fetch::Refused>().is_some() => error(ErrorKind::Refused, format!("{e:#}")),
            Err(e) => error(ErrorKind::Offline, format!("{e:#}")),
        }
    })
}

fn status_message(status: u16, wait: Option<Duration>) -> String {
    if status == 429 { format!("HTTP 429 Retry-After: {}", wait.map_or(60, |w| w.as_secs())) } else { format!("HTTP {status}") }
}

fn status_kind(status: u16) -> ErrorKind {
    match status {
        404 | 410 => ErrorKind::NotFound,
        401 | 403 => ErrorKind::Refused,
        429 | 500.. => ErrorKind::Offline,
        _ => ErrorKind::Internal,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_refusal_or_retry_after_pauses_that_host_only() {
        let mut pace = Pace::default();
        let t = Instant::now();
        assert_eq!(pace.reserve("a", t, false), Some(Duration::ZERO));
        assert_eq!(pace.reserve("a", t, false), Some(Duration::from_millis(100)));
        pace.response("a", 429, Some(Duration::from_secs(200)), t, false);
        assert!(pace.reserve("a", t + Duration::from_secs(100), false).is_none());
        assert_eq!(pace.reserve("b", t, false), Some(Duration::ZERO));
        pace.response("b", 403, None, t, false);
        assert!(pace.reserve("b", t + Duration::from_secs(200), false).is_none());
        assert_eq!(pace.reserve("a", t + Duration::from_secs(200), false), Some(Duration::ZERO));
    }

    #[test]
    fn a_site_with_a_pace_of_its_own_takes_that_many_at_once_then_waits_out_its_time() {
        let pace = |requests, seconds| sdk::manifest::Pace { requests, seconds };
        let mut pace = Pace { paces: [("a".to_owned(), pace(3, 10))].into(), ..Pace::default() };
        let t = Instant::now();
        let mut after = |seconds| pace.reserve("a", t + Duration::from_secs(seconds), false).map(|delay| delay.as_secs());
        assert_eq!([0, 1, 2, 3, 3, 4].map(&mut after), [0, 0, 0, 7, 8, 8].map(Some));
        assert_eq!(after(5), None, "the fourth in line would wait past one turn");
        assert_eq!(after(40), Some(0));
    }

    #[test]
    fn native_tile_bursts_do_not_spend_guest_slots_but_respect_a_server_pause() {
        let mut pace = Pace::default();
        let now = Instant::now();
        for _ in 0..16 {
            assert_eq!(pace.reserve("tiles", now, true), Some(Duration::ZERO));
        }
        pace.response("tiles", 403, None, now, true);
        assert_eq!(pace.reserve("tiles", now, true), Some(Duration::ZERO));
        assert_eq!(pace.reserve("tiles", now, false), Some(Duration::ZERO));
        pace.response("tiles", 429, None, now, true);
        assert!(pace.reserve("tiles", now, true).is_none());
        assert!(pace.reserve("tiles", now, false).is_none());
    }

    #[test]
    fn a_status_becomes_the_kind_that_says_whether_to_try_again() {
        let kinds = [(404, ErrorKind::NotFound), (410, ErrorKind::NotFound), (401, ErrorKind::Refused), (403, ErrorKind::Refused)];
        let again = [(429, ErrorKind::Offline), (500, ErrorKind::Offline), (503, ErrorKind::Offline), (418, ErrorKind::Internal)];
        for (status, kind) in kinds.into_iter().chain(again) {
            assert_eq!(status_kind(status), kind, "HTTP {status}");
        }
    }
}
