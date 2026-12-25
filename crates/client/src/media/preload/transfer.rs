use std::{
    fs,
    io::Write,
    sync::{
        Arc, Weak,
        atomic::{AtomicU64, Ordering::Relaxed},
    },
    task::Context,
    time::{Duration, Instant},
};

use anyhow::{Result, ensure};
use async_io::Timer;
use futures::FutureExt;

use super::{Budget, Media, Paths, Progress, Registry, file, web};
use crate::media::{ABSENT, Download, TIMEOUT, claim::Claim, present, request};

pub(super) struct Batch {
    paths: Paths,
    registry: Arc<Registry>,
    budget: Arc<Budget>,
    live: Weak<()>,
    received: AtomicU64,
    discarded: AtomicU64,
}

pub(super) enum Saved {
    New(u64),
    Cached(u64),
    Missing,
    Full,
}

impl Batch {
    pub fn new(paths: Paths, registry: Arc<Registry>, budget: Arc<Budget>, live: Weak<()>) -> Self {
        Self { paths, registry, budget, live, received: AtomicU64::new(0), discarded: AtomicU64::new(0) }
    }

    pub fn snapshot(&self, step: &mut Progress) {
        step.bytes = self.received.load(Relaxed).saturating_sub(self.discarded.load(Relaxed));
        step.available = self.budget.left();
    }

    fn check(&self) -> Result<()> {
        ensure!(self.live.strong_count() != 0, "cancelled");
        Ok(())
    }

    pub fn save(&self, kind: Media, url: &str) -> Result<Saved> {
        let cache = kind.dir(&self.paths);
        let path = file(&cache, url);
        let _claim = Claim::take(&path, TIMEOUT)?;
        if let Some(meta) = disk::found(fs::metadata(&path))? {
            return Ok(if meta.len() == 0 { Saved::Missing } else { Saved::Cached(meta.len()) });
        }
        self.check()?;
        if self.budget.left() == 0 {
            return Ok(Saved::Full);
        }
        let mut staged = disk::stage(&cache)?;
        let mut reservation = self.budget.reservation();
        let mut size = 0;
        let mut full = false;
        let response = self.receive(url, |bytes| {
            self.check()?;
            let len = bytes.len() as u64;
            full = !reservation.reserve(len);
            ensure!(!full, "download limit reached");
            size += len;
            self.received.fetch_add(len, Relaxed);
            staged.write_all(bytes)?;
            Ok(())
        });
        let result = response.and_then(|status| {
            let exists = present(url, &ABSENT, status, size == 0)?;
            self.check()?;
            staged.publish(&path)?;
            reservation.keep();
            Ok(if exists { Saved::New(size) } else { Saved::Missing })
        });
        if full || result.is_err() {
            self.discarded.fetch_add(size, Relaxed);
        }
        if full { Ok(Saved::Full) } else { result }
    }

    fn receive(&self, url: &str, mut write: impl FnMut(&[u8]) -> Result<()>) -> Result<u16> {
        if web(url) {
            return fetch::guarded_chunks(url, &|_| true, fetch::MAX_BODY, TIMEOUT, write);
        }
        let (status, body) = request(url, &self.registry, Download::Persist)?;
        if status == 200 {
            write(&body)?;
        }
        Ok(status)
    }
}

const INTERVAL: Duration = Duration::from_millis(500);

pub(super) struct Speed {
    timer: Timer,
    since: Instant,
    bytes: u64,
}

impl Default for Speed {
    fn default() -> Self {
        Self { timer: Timer::after(INTERVAL), since: Instant::now(), bytes: 0 }
    }
}

impl Speed {
    pub fn sample(&mut self, cx: &mut Context<'_>, batch: &Batch, step: &mut Progress) -> bool {
        if self.timer.poll_unpin(cx).is_pending() {
            return false;
        }
        self.timer.set_after(INTERVAL);
        cx.waker().wake_by_ref();
        self.update(batch.received.load(Relaxed), step, Instant::now());
        batch.snapshot(step);
        true
    }

    fn update(&mut self, bytes: u64, step: &mut Progress, now: Instant) {
        let elapsed = now.duration_since(self.since);
        if bytes == self.bytes && elapsed < Duration::from_secs(2) {
            return;
        }
        let rate = (bytes - self.bytes) as f64 / elapsed.as_secs_f64();
        let weight = if step.per_second == 0 || rate == 0. { 1. } else { 1. - (-elapsed.as_secs_f64()).exp() };
        step.per_second = (step.per_second as f64 * (1. - weight) + rate * weight).round() as u64;
        self.bytes = bytes;
        self.since = now;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stalled_transfers_stop_showing_a_rate_or_eta() {
        let mut step = Progress { total: 1, estimate: Some(2000), available: 3000, ..Progress::default() };
        let mut speed = Speed::default();
        let start = speed.since;
        speed.update(500, &mut step, start + INTERVAL);
        assert_eq!(step.per_second, 1000);
        speed.update(500, &mut step, start + Duration::from_secs(3));
        assert_eq!(step.per_second, 0);
        assert_eq!(step.seconds_left(), None);
    }
}
