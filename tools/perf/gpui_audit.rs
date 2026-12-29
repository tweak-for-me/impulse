//! TEMPORARY counters, `perf/audit-tools` only.
#![allow(missing_docs)]

use std::{
    collections::BTreeMap,
    fmt::Write as _,
    sync::{
        Mutex,
        atomic::{AtomicU64, Ordering::Relaxed},
    },
};

/// Frame requests the platform delivered, windows drawn, frames presented.
pub static REQUESTS: AtomicU64 = AtomicU64::new(0);
pub static DRAWS: AtomicU64 = AtomicU64::new(0);
pub static PRESENTS: AtomicU64 = AtomicU64::new(0);
/// Microseconds spent in `Window::draw`.
pub static DRAWN: AtomicU64 = AtomicU64::new(0);
/// Draws by the time they took, a quarter of a millisecond a step; the last step holds the longer ones.
static TOOK: [AtomicU64; 161] = [const { AtomicU64::new(0) }; 161];
/// Bytes of the renderer's textures made for a blur or a pour; pixels a pour's pass shaded.
pub static TEXTURES: AtomicU64 = AtomicU64::new(0);
pub static POURED: AtomicU64 = AtomicU64::new(0);
static VIEWS: Mutex<BTreeMap<&'static str, u64>> = Mutex::new(BTreeMap::new());
/// Counted by the app's allocator.
pub static ALLOCS: AtomicU64 = AtomicU64::new(0);
/// What each view and component spends itself, without those inside: nanoseconds and allocations.
static COSTS: Mutex<Costs> = Mutex::new(BTreeMap::new());
static NAMES: Mutex<BTreeMap<u64, &'static str>> = Mutex::new(BTreeMap::new());

struct Open {
    name: &'static str,
    entity: Option<u64>,
    inside: (u64, u64),
}

thread_local!(static OPEN: std::cell::RefCell<Vec<Open>> = const { std::cell::RefCell::new(Vec::new()) });

pub struct Scope(std::time::Instant, u64, &'static str);

impl Scope {
    pub fn enter(name: &'static str, entity: Option<u64>, phase: &'static str) -> Self {
        let known = entity.and_then(|id| NAMES.lock().ok()?.get(&id).copied());
        OPEN.with_borrow_mut(|open| open.push(Open { name: known.unwrap_or(name), entity, inside: (0, 0) }));
        Self(std::time::Instant::now(), ALLOCS.load(Relaxed), phase)
    }
}

impl Drop for Scope {
    fn drop(&mut self) {
        let (time, allocs) = (self.0.elapsed().as_nanos() as u64, ALLOCS.load(Relaxed) - self.1);
        let Some(scope) = OPEN.with_borrow_mut(|open| {
            let scope = open.pop();
            if let Some(outer) = open.last_mut() {
                outer.inside.0 += time;
                outer.inside.1 += allocs;
            }
            scope
        }) else {
            return;
        };
        if let Ok(mut costs) = COSTS.lock() {
            let cost = costs.entry((scope.name, self.2)).or_default();
            cost.0 += time.saturating_sub(scope.inside.0);
            cost.1 += allocs.saturating_sub(scope.inside.1);
        }
    }
}

fn short(name: &str) -> String {
    let mut out = String::new();
    for part in name.split_inclusive(['<', '>', ',', ' ']) {
        out.push_str(part.rsplit("::").next().unwrap_or(part));
    }
    out.retain(|c| !c.is_whitespace());
    out.truncate(60);
    out
}

type Costs = BTreeMap<(&'static str, &'static str), (u64, u64)>;

/// Counts a draw, and its time once dropped; one longer than `IMPULSE_AUDIT_SLOW` milliseconds says what it spent on.
pub struct Draw(std::time::Instant, Option<Costs>);

static SLOW: std::sync::LazyLock<Option<u64>> = std::sync::LazyLock::new(|| {
    std::env::var("IMPULSE_AUDIT_SLOW").ok().and_then(|ms| ms.parse::<f64>().ok()).map(|ms| (ms * 1e3) as u64)
});
static CAUSE: Mutex<String> = Mutex::new(String::new());

impl Draw {
    pub fn begin() -> Self {
        DRAWS.fetch_add(1, Relaxed);
        let before = SLOW.is_some().then(|| COSTS.lock().map(|costs| costs.clone()).unwrap_or_default());
        Self(std::time::Instant::now(), before)
    }
}

impl Drop for Draw {
    fn drop(&mut self) {
        let took = self.0.elapsed().as_micros() as u64;
        DRAWN.fetch_add(took, Relaxed);
        TOOK[(took / 250).min(160) as usize].fetch_add(1, Relaxed);
        let (Some(before), Some(slow)) = (self.1.take(), *SLOW) else { return };
        if took < slow {
            return;
        }
        let mut spent: BTreeMap<&str, u64> = BTreeMap::new();
        if let Ok(costs) = COSTS.lock() {
            for (key, (time, _)) in costs.iter() {
                *spent.entry(key.0).or_default() += (time - before.get(key).map_or(0, |(time, _)| *time)) / 1000;
            }
        }
        let mut spent: Vec<_> = spent.into_iter().collect();
        spent.sort_by_key(|(_, time)| std::cmp::Reverse(*time));
        let mut line = format!("audit: slow draw {:.1} ms, {}:", took as f64 / 1e3, CAUSE.lock().map(|cause| cause.clone()).unwrap_or_default());
        for (name, time) in spent.iter().take(12) {
            let _ = write!(line, " {}={time}", short(name));
        }
        eprintln!("{line}");
    }
}

/// What each draw was asked for by: notified entities, or a refresh.
static CAUSES: Mutex<BTreeMap<String, u64>> = Mutex::new(BTreeMap::new());

pub fn named<T: 'static>(id: u64) {
    if let Ok(mut names) = NAMES.lock() {
        names.insert(id, std::any::type_name::<T>());
    }
}

pub fn notified(id: u64, at: &std::panic::Location) {
    let name = NAMES.lock().ok().and_then(|names| names.get(&id).copied()).map_or_else(|| "?".into(), short);
    let file = at.file().rsplit(['/', '\\']).next().unwrap_or("");
    if let Ok(mut causes) = CAUSES.lock() {
        *causes.entry(format!("@{name}:{file}:{}", at.line())).or_default() += 1;
    }
}

pub fn dirtied(views: &gpui_util::collections::FxHashSet<crate::EntityId>, refreshing: bool) {
    let mut names: Vec<_> = views
        .iter()
        .map(|id| {
            let id = id.as_u64();
            NAMES.lock().ok().and_then(|names| names.get(&id).copied()).map_or_else(|| "?".into(), short)
        })
        .collect();
    names.sort();
    names.dedup();
    if refreshing {
        names.insert(0, "REFRESH".into());
    }
    if SLOW.is_some()
        && let Ok(mut cause) = CAUSE.lock()
    {
        *cause = names.join("+");
    }
    if let Ok(mut causes) = CAUSES.lock() {
        *causes.entry(names.join("+")).or_default() += 1;
    }
}

pub fn view(name: &'static str) {
    OPEN.with_borrow_mut(|open| {
        if let Some(open) = open.last_mut()
            && let Some(id) = open.entity
        {
            open.name = name;
            if let Ok(mut names) = NAMES.lock() {
                names.insert(id, name);
            }
        }
    });
    if let Ok(mut views) = VIEWS.lock() {
        *views.entry(name).or_default() += 1;
    }
}

pub fn report() -> String {
    let mut out = format!(
        "requests={} draws={} presents={} drawn={} textures={} poured={}",
        REQUESTS.load(Relaxed),
        DRAWS.load(Relaxed),
        PRESENTS.load(Relaxed),
        DRAWN.load(Relaxed),
        TEXTURES.load(Relaxed),
        POURED.load(Relaxed)
    );
    for (step, count) in TOOK.iter().enumerate().filter(|(_, count)| count.load(Relaxed) > 0) {
        let _ = write!(out, " took|{step}|n={}", count.load(Relaxed));
    }
    if let Ok(views) = VIEWS.lock() {
        for (name, count) in views.iter() {
            let short = name.rsplit("::").next().unwrap_or(name);
            let _ = write!(out, " {short}={count}");
        }
    }
    if let Ok(causes) = CAUSES.lock() {
        for (cause, count) in causes.iter() {
            let _ = write!(out, " cause|{cause}|n={count}");
        }
    }
    if let Ok(costs) = COSTS.lock() {
        for ((name, phase), (time, allocs)) in costs.iter() {
            let name = short(name);
            let _ = write!(out, " {name}|{phase}|ns={time} {name}|{phase}|al={allocs}");
        }
    }
    out
}
