//! TEMPORARY, `perf/audit-tools` only: a source of generated games, trainers and maps behind `IMPULSE_AUDIT`, so the
//! whole app runs without an account or a network. `IMPULSE_AUDIT_*` sizes it; counters go to `IMPULSE_AUDIT_OUT`.

use std::{
    alloc::{GlobalAlloc, Layout, System},
    cell::Cell,
    env, fs,
    io::Write as _,
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, AtomicI64, AtomicU64, Ordering::Relaxed},
    },
    thread,
    time::{Duration, Instant},
};

use client::{
    Capabilities,
    engines::{Built, Slot},
};
use futures::{
    FutureExt, StreamExt,
    future::BoxFuture,
    stream::{self, BoxStream},
};
use model::{
    Args, Attach, Category, Cheat, Engine, EngineId, Event, Failure, FailureKind, Frame, Game, Games, Group, Kind, Label, Launch, Live,
    Locale, Map, MapOffer, Maps, Offer, Pin, Places, Plan, Point, Process, Ref, Region, Runner, Session, Shown, Snapshot, Source, SourceId,
    StoreId, Target, Text, TileSet, Tiles, Trainer, Trainers,
};

type Result<T> = std::result::Result<T, Failure>;

pub struct Counted;

static ALLOCS: AtomicU64 = AtomicU64::new(0);
static BYTES: AtomicU64 = AtomicU64::new(0);
static LIVE: AtomicI64 = AtomicI64::new(0);
static PEAK: AtomicI64 = AtomicI64::new(0);
// The heap one copy of the catalog takes; positions asked of the trainer.
static CATALOG: AtomicI64 = AtomicI64::new(0);
static POSITIONS: AtomicU64 = AtomicU64::new(0);
static READS: AtomicU64 = AtomicU64::new(0);
/// What the stand-in table holds, by key: 50 until set.
static HELD: Mutex<std::collections::BTreeMap<String, f64>> = Mutex::new(std::collections::BTreeMap::new());

fn grew(size: usize) {
    ALLOCS.fetch_add(1, Relaxed);
    gpui_kit::audit::ALLOCS.fetch_add(1, Relaxed);
    BYTES.fetch_add(size as u64, Relaxed);
    let live = LIVE.fetch_add(size as i64, Relaxed) + size as i64;
    PEAK.fetch_max(live, Relaxed);
}

/// Live blocks of `BIG` bytes and more with the stack that took each, while `IMPULSE_AUDIT_HEAP` is set.
const BIG: usize = 16 * 1024;
const DEPTH: usize = 40;
static TRACED: AtomicBool = AtomicBool::new(false);
static BLOCKS: Mutex<Vec<(usize, usize, [usize; DEPTH])>> = Mutex::new(Vec::new());
thread_local!(static INSIDE: Cell<bool> = const { Cell::new(false) });

unsafe extern "system" {
    fn RtlCaptureStackBackTrace(skip: u32, count: u32, frames: *mut usize, hash: *mut u32) -> u16;
    fn GetModuleHandleW(name: *const u16) -> usize;
}

fn note(p: *mut u8, size: usize) -> *mut u8 {
    if size >= BIG && !p.is_null() && TRACED.load(Relaxed) && !INSIDE.with(|inside| inside.replace(true)) {
        let mut frames = [0; DEPTH];
        // SAFETY: the buffer holds DEPTH addresses.
        unsafe { RtlCaptureStackBackTrace(2, DEPTH as u32, frames.as_mut_ptr(), std::ptr::null_mut()) };
        BLOCKS.lock().unwrap().push((p as usize, size, frames));
        INSIDE.with(|inside| inside.set(false));
    }
    p
}

fn forget(p: *mut u8, size: usize) {
    if size >= BIG && TRACED.load(Relaxed) && !INSIDE.with(|inside| inside.replace(true)) {
        let mut blocks = BLOCKS.lock().unwrap();
        if let Some(at) = blocks.iter().rposition(|block| block.0 == p as usize) {
            blocks.swap_remove(at);
        }
        INSIDE.with(|inside| inside.set(false));
    }
}

/// A line per block: its size and the stack, as offsets in the executable.
fn dump(path: &std::path::Path) {
    INSIDE.with(|inside| inside.set(true));
    // SAFETY: the executable's own module.
    let base = unsafe { GetModuleHandleW(std::ptr::null()) };
    let mut out = String::new();
    for (_, size, frames) in BLOCKS.lock().unwrap().iter() {
        let stack: Vec<_> = frames.iter().take_while(|at| **at != 0).map(|at| format!("{:#x}", at.wrapping_sub(base))).collect();
        out += &format!("{size} {}\n", stack.join(" "));
    }
    let _ = fs::write(path, out);
    INSIDE.with(|inside| inside.set(false));
}

// SAFETY: forwards to System; the counters never touch the blocks.
unsafe impl GlobalAlloc for Counted {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        grew(layout.size());
        // SAFETY: as System.
        note(unsafe { System.alloc(layout) }, layout.size())
    }
    unsafe fn alloc_zeroed(&self, layout: Layout) -> *mut u8 {
        grew(layout.size());
        // SAFETY: as System.
        note(unsafe { System.alloc_zeroed(layout) }, layout.size())
    }
    unsafe fn dealloc(&self, p: *mut u8, layout: Layout) {
        LIVE.fetch_sub(layout.size() as i64, Relaxed);
        forget(p, layout.size());
        // SAFETY: as System.
        unsafe { System.dealloc(p, layout) }
    }
    unsafe fn realloc(&self, p: *mut u8, layout: Layout, new: usize) -> *mut u8 {
        LIVE.fetch_sub(layout.size() as i64, Relaxed);
        grew(new);
        forget(p, layout.size());
        // SAFETY: as System.
        note(unsafe { System.realloc(p, layout, new) }, new)
    }
}

fn number(name: &str, default: usize) -> usize {
    env::var(name).ok().and_then(|v| v.parse().ok()).unwrap_or(default)
}

pub fn on() -> bool {
    env::var_os("IMPULSE_AUDIT").is_some()
}

/// A line of counters each second, from its own thread: a log record would redraw the app.
pub fn count() {
    let Some(out) = env::var_os("IMPULSE_AUDIT_OUT") else { return };
    TRACED.store(env::var_os("IMPULSE_AUDIT_HEAP").is_some(), Relaxed);
    let heap = std::path::PathBuf::from(&out).with_extension("heap");
    thread::spawn(move || {
        let (mut file, started) = (fs::File::create(out).unwrap(), Instant::now());
        loop {
            let mb = |bytes: i64| bytes as f64 / 1048576.;
            let _ = writeln!(
                file,
                "{:.1} allocs={} bytes={} live={:.2} peak={:.2} catalog={:.2} positions={} reads={} {} {}",
                started.elapsed().as_secs_f64(),
                ALLOCS.load(Relaxed),
                BYTES.load(Relaxed),
                mb(LIVE.load(Relaxed)),
                mb(PEAK.load(Relaxed)),
                mb(CATALOG.load(Relaxed)),
                POSITIONS.load(Relaxed),
                READS.load(Relaxed),
                overlay::audit::report(),
                gpui_kit::audit::report()
            );
            if TRACED.load(Relaxed) {
                dump(&heap);
            }
            thread::sleep(Duration::from_secs(1));
        }
    });
}

/// The generated engine; `IMPULSE_AUDIT_ENGINES=2`: one more, with the trainer of a record past the catalog.
pub fn slots() -> Vec<Slot> {
    let mut slots = vec![slot("audit", "Audit")];
    if number("IMPULSE_AUDIT_ENGINES", 1) > 1 {
        let capabilities = || Capabilities { trainers: Some(Arc::new(Generated("second"))), ..Capabilities::default() };
        let make = Box::new(move || Built { capabilities: capabilities(), retire: None });
        slots.push(Slot { make, ..slot("second", "Second") });
    }
    slots
}

fn slot(engine: &str, name: &str) -> Slot {
    let plain = |text: &str| Text::Plain(text.into());
    let engine = Engine {
        id: EngineId::new(engine).unwrap(),
        source: SourceId::new(engine).unwrap(),
        name: plain(name),
        provider: plain(name),
        tag: plain(name),
        hint: plain("Generated"),
        about: plain("Generated"),
        needs: Vec::new(),
    };
    let make = || {
        let source = Arc::new(Generated("audit"));
        let capabilities =
            Capabilities { games: Some(source.clone()), trainers: Some(source.clone()), maps: Some(source), ..Capabilities::default() };
        Built { capabilities, retire: None }
    };
    Slot { engine, available: true, make: Box::new(make) }
}

fn id() -> SourceId {
    SourceId::new("audit").unwrap()
}

/// With the id of its source.
struct Generated(&'static str);

impl Source for Generated {
    fn id(&self) -> SourceId {
        SourceId::new(self.0).unwrap()
    }
}

fn game(n: usize) -> Game {
    let offer = Offer {
        id: Ref::new(&id(), &format!("t{n}")),
        engine: EngineId::new("audit").unwrap(),
        cheats: number("IMPULSE_AUDIT_MODS", 70) as u32,
        retired: false,
        builds: None,
        revision: None,
    };
    let map = MapOffer { id: Ref::new(&id(), &format!("m{n}")), name: "The Generated Valley".into(), thumbnail: None, revision: None };
    Game {
        id: Ref::new(&id(), &n.to_string()),
        title_id: n.to_string(),
        name: format!("Generated Game Number {n:05}"),
        terms: vec![format!("gg{n}")],
        store_ids: vec![StoreId::parse(&format!("steam:{}", 100_000 + n)).unwrap()],
        purchase: vec![format!("https://store.example/{n}")],
        exe: Some("game.exe".into()),
        standalone: Vec::new(),
        package_apps: Vec::new(),
        cover: Some(format!("https://127.0.0.1:9/cover/{n}.jpg")),
        thumbnail: Some(format!("https://127.0.0.1:9/thumb/{n}.jpg")),
        maps: if n % 3 == 0 && env::var_os("IMPULSE_AUDIT_NO_MAPS").is_none() { vec![map] } else { Vec::new() },
        trainer: Some(offer),
        edition: None,
    }
}

impl Games for Generated {
    fn games(&self) -> BoxStream<'static, Snapshot<Vec<Game>>> {
        let before = LIVE.load(Relaxed);
        let count = number("IMPULSE_AUDIT_CATALOG", 6_649);
        // Chained, not pushed: a push would double the list's room, 2.7 MB the app does not hold.
        let second = (number("IMPULSE_AUDIT_ENGINES", 1) > 1).then(|| {
            let mut second = game(count);
            second.trainer.as_mut().unwrap().engine = EngineId::new("second").unwrap();
            second
        });
        let games = (0..count).map(game).chain(second).collect();
        CATALOG.store(LIVE.load(Relaxed) - before, Relaxed);
        stream::iter([Snapshot::Cached(Some(games))]).boxed()
    }
}

/// `IMPULSE_AUDIT_KINDS`: every kind of row, each eighth under the toggle its run began with.
fn every_kind() -> bool {
    number("IMPULSE_AUDIT_KINDS", 0) > 0
}

fn cheat(n: usize) -> Cheat {
    let (kind, run) = if every_kind() {
        use Kind::*;
        ([Toggle, Number, Slider, Button, Selection, Text, Readout, Toggle][n % 8], n / 8)
    } else {
        ([Kind::Toggle, Kind::Number, Kind::Slider, Kind::Button, Kind::Toggle][n % 5], n / 5)
    };
    let options = if kind == Kind::Selection { ["First", "Second", "Third"].map(String::from).to_vec() } else { Vec::new() };
    let size = (kind == Kind::Text).then_some(12);
    Cheat {
        id: format!("c{n}"),
        key: Some(format!("key{n}")),
        name: format!("Generated Cheat {n}"),
        category: ["player", "stats", "world", "enemies"][run % 4].into(),
        category_name: None,
        kind,
        args: Args { min: Some(0.), max: Some(100.), step: Some(1.), initial: Some(0.), options, size, ..Args::default() },
        hotkeys: Vec::new(),
        instructions: (every_kind() && n % 8 == 1).then(|| "Open the game's own menu first.".into()),
        description: (n % 4 == 0).then(|| "What this one does, in a line of its own under the name.".into()),
        parent: (every_kind() && n % 8 == 7).then(|| format!("c{}", n - 7)),
        shown: Shown::default(),
    }
}

impl Trainers for Generated {
    fn trainer(&self, _: &Offer, _: Option<u32>, _: &Locale, _: Option<&str>) -> BoxStream<'static, Snapshot<Trainer>> {
        let target = Target { image: None, minimum_age: Duration::ZERO, pick: Default::default(), arguments: None };
        let plan =
            Plan { target, launch: Launch::User, launch_arguments: None, launch_within: None, rival: None, runner: Arc::new(Attached) };
        let trainer = Trainer {
            cheats: (0..number("IMPULSE_AUDIT_MODS", 70)).map(cheat).collect(),
            pinned: Vec::new(),
            location: true,
            teleport: true,
            notes: None,
            version: None,
            plan,
        };
        stream::iter([Snapshot::Fresh(Ok(trainer))]).boxed()
    }
}

struct Attached;

impl Runner for Attached {
    fn prepare(&self) -> BoxFuture<'_, Result<Box<dyn Attach>>> {
        async { Ok(Box::new(Attached) as Box<dyn Attach>) }.boxed()
    }
}

impl Attach for Attached {
    fn attach(self: Box<Self>, _: Process, _: Option<u32>) -> BoxFuture<'static, Result<Live>> {
        // Log lines a second, as a chatty trainer writes them.
        let rate = number("IMPULSE_AUDIT_LOG", 0) as u64;
        let events = match rate {
            // What the game sets by itself: a readout, a slider, a toggle.
            0 if every_kind() => {
                let value = |(n, value)| Event::Value { key: format!("key{n}"), value };
                stream::iter([(6, 42.), (2, 37.), (8, 1.)].map(value)).chain(stream::pending()).boxed()
            }
            0 => stream::pending().boxed(),
            rate => stream::unfold(0u64, move |n| async move {
                blocking::unblock(move || thread::sleep(Duration::from_millis(1000 / rate))).await;
                Some((Event::Log(format!("generated line {n}")), n + 1))
            })
            .boxed(),
        };
        async move { Ok(Live { session: Box::new(Walk(Instant::now())), events }) }.boxed()
    }
}

/// A player who walks a wide circle at `IMPULSE_AUDIT_SPEED` metres a second; 0 stands still.
struct Walk(Instant);

impl Session for Walk {
    fn set<'a>(&'a self, key: &'a str, value: f64) -> BoxFuture<'a, Result<()>> {
        eprintln!("audit: set {key} = {value}");
        HELD.lock().unwrap().insert(key.into(), value);
        async { Ok(()) }.boxed()
    }
    /// `IMPULSE_AUDIT_READS`: 1 answers as a table does, 2 with a first value that counts up.
    fn read<'a>(&'a self, keys: &'a [String]) -> BoxFuture<'a, Result<Vec<Option<f64>>>> {
        let mode = number("IMPULSE_AUDIT_READS", 0);
        if mode == 0 {
            return async { Err(Failure::new(FailureKind::Unsupported)) }.boxed();
        }
        READS.fetch_add(1, Relaxed);
        let (held, drift) = (HELD.lock().unwrap(), if mode == 2 { self.0.elapsed().as_secs() as f64 % 40. } else { 0. });
        let value = |key: &String| Some(held.get(key).copied().unwrap_or(50.) + if key == "key1" { drift } else { 0. });
        let values = keys.iter().map(value).collect();
        async move { Ok(values) }.boxed()
    }
    fn stop(&self) -> BoxFuture<'_, Result<()>> {
        async { Ok(()) }.boxed()
    }
    fn position(&self) -> BoxFuture<'_, Result<[f64; 3]>> {
        const RADIUS: f64 = 1500.;
        POSITIONS.fetch_add(1, Relaxed);
        if walks() {
            return async { Ok(told(walker())) }.boxed();
        }
        let along = self.0.elapsed().as_secs_f64() * number("IMPULSE_AUDIT_SPEED", 5) as f64 / RADIUS;
        async move { Ok([RADIUS * along.cos(), RADIUS * along.sin(), 20.]) }.boxed()
    }
    fn teleport<'a>(&'a self, _: [f64; 3], _: &'a (dyn Fn() -> bool + Sync)) -> BoxFuture<'a, Result<()>> {
        async { Err(Failure::new(FailureKind::Unsupported)) }.boxed()
    }
}

/// `IMPULSE_AUDIT_WALK`: the player is the walker of the stand-in game `walk.rs`, in centimetres, and pins stand at its posts. 2: the trainer
/// tells the height second, as Unity does.
fn walks() -> bool {
    number("IMPULSE_AUDIT_WALK", 0) > 0
}

fn high(x: f64, y: f64) -> f64 {
    1200. + 150. * (x / 1500.).sin() * (y / 1300.).cos()
}

fn walker() -> [f64; 3] {
    let clock = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_secs_f64() % 86400.;
    let along = clock * env::var("WALK").ok().and_then(|walk| walk.parse().ok()).unwrap_or(6.) * 100. / 6000.;
    let (x, y) = (50000. + 6000. * along.cos(), 30000. + 6000. * along.sin());
    [x, y, high(x, y)]
}

fn told([x, y, z]: [f64; 3]) -> [f64; 3] {
    if number("IMPULSE_AUDIT_WALK", 0) == 2 { [x, z, y] } else { [x, y, z] }
}

fn frame() -> Frame {
    match number("IMPULSE_AUDIT_WALK", 0) {
        0 => Frame::straight([0, 1, 2], Point { x: 0.5, y: 0.5 }, (1e-4, -1e-4)),
        2 => Frame::straight([0, 2, 1], Point { x: 0.45, y: 0.53 }, (1e-6, -1e-6)),
        _ => Frame::straight([0, 1, 2], Point { x: 0.45, y: 0.53 }, (1e-6, -1e-6)),
    }
}

/// Of the walking game's post.
fn post(n: usize) -> Option<[f64; 3]> {
    let at = |n: usize| (n as f64 - 10.) * 1500.;
    (walks() && n < 441).then(|| {
        let (x, y) = (50000. + at(n / 21), 30000. + at(n % 21));
        told([x, y, high(x, y)])
    })
}

/// Points spread evenly but not in rows, the same each time.
fn spot(n: usize) -> Point {
    let (x, y) = (n as f64 * 0.754_877_666_246_693, n as f64 * 0.569_840_290_998_053);
    Point { x: 0.05 + 0.9 * x.fract(), y: 0.05 + 0.9 * y.fract() }
}

fn glyph(n: usize) -> Option<model::Icon> {
    let path = ["M0.5 0 L1 1 L0 1 Z", "M0 0 H1 V1 H0 Z", "M0.5 0 L1 0.5 L0.5 1 L0 0.5 Z"][n % 3];
    (n % 4 != 3).then(|| model::Icon::Glyph(model::Glyph { path: path.into() }))
}

impl Maps for Generated {
    fn map(&self, _: &MapOffer, _: &Locale) -> BoxStream<'static, Snapshot<Map>> {
        let (groups, zoom) = (24, (0., 24.));
        let tiles = Tiles {
            template: Some("https://127.0.0.1:9/{z}/{x}/{y}.png".into()),
            flipped: false,
            size: 256,
            min_zoom: 0,
            max_zoom: 6,
            bounds: None,
        };
        let pin = |n: usize| Pin {
            id: format!("p{n}"),
            at: post(n).map_or(spot(n), |post| frame().to_map(post)),
            name: ["Chest", "Old watchtower", "Generated pin", "Fast travel point of the northern valley", "Herb"][n % 5].to_owned() + &format!(" {n}"),
            description: String::new(),
            group: (n % 4, n % groups),
            image: None,
            video: None,
            position: post(n),
            level: None,
        };
        let region = |n: usize| {
            let (at, corners) = (spot(n * 7 + 3), number("IMPULSE_AUDIT_CORNERS", 400));
            let corner = |c: usize| {
                let (turn, wave) = (c as f64 / corners as f64 * std::f64::consts::TAU, 1. + 0.2 * (c as f64 * 0.9).sin());
                Point { x: at.x + 0.06 * wave * turn.cos(), y: at.y + 0.06 * wave * turn.sin() }
            };
            Region {
                id: format!("r{n}"),
                name: format!("Region {n}"),
                color: 0x40A0FF,
                thickness: 2.,
                outlines: vec![(0..corners).map(corner).collect()],
                zoom,
            }
        };
        let label = |n: usize| Label { text: format!("Place {n}"), color: 0xFFFFFF, size: 14., at: spot(n * 11 + 5), zoom };
        let map = Map {
            tile_sets: vec![TileSet { id: "s".into(), name: Text::Plain("Drawn".into()), tiles }],
            background: 0x20_30_28,
            categories: (0..4)
                .map(|c| Category {
                    id: format!("c{c}"),
                    name: format!("Category {c}"),
                    color: 0xE0_70_30 + c * 0x30,
                    shown: true,
                    groups: (0..groups).map(|g| Group { id: format!("g{c}-{g}"), name: format!("Group {g}"), icon: glyph(g) }).collect(),
                })
                .collect(),
            pins: (0..number("IMPULSE_AUDIT_PINS", 5_000)).map(pin).collect(),
            regions: (0..number("IMPULSE_AUDIT_REGIONS", 40)).map(region).collect(),
            labels: (0..200).map(label).collect(),
            places: Places::Trainer,
            frame: Some(frame()),
            teleport: true,
            unfinished: false,
        };
        stream::iter([Snapshot::Fresh(Ok(map))]).boxed()
    }
}
