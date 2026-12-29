//! The peak heap of `store::hotkeys` over a generated store of Wand's. For `master`: put its `crates/wand/src/store.rs` in
//! place first. `utf16`: as Chromium keeps a string with any character past Latin-1; `table`: Wand was started since the
//! last write; a number: how many writes the log still holds.
use std::{
    alloc::{GlobalAlloc, Layout, System},
    env, fs,
    path::Path,
    sync::atomic::{AtomicI64, Ordering::Relaxed},
    time::Instant,
};

#[allow(dead_code)]
#[path = "../../../../crates/wand/src/store.rs"]
mod store;

struct Counted;
static LIVE: AtomicI64 = AtomicI64::new(0);
static PEAK: AtomicI64 = AtomicI64::new(0);

fn grew(size: usize) {
    let live = LIVE.fetch_add(size as i64, Relaxed) + size as i64;
    PEAK.fetch_max(live, Relaxed);
}

// SAFETY: forwards to System; the counters never touch the blocks.
unsafe impl GlobalAlloc for Counted {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        grew(layout.size());
        // SAFETY: as System.
        unsafe { System.alloc(layout) }
    }
    unsafe fn dealloc(&self, p: *mut u8, layout: Layout) {
        LIVE.fetch_sub(layout.size() as i64, Relaxed);
        // SAFETY: as System.
        unsafe { System.dealloc(p, layout) }
    }
}

#[global_allocator]
static COUNTED: Counted = Counted;

/// A store as large as the owner's (4 MB): a token, preferences of games and, a guess, records of titles.
fn json(revision: usize) -> String {
    let preferences: Vec<_> = (0..200)
        .map(|n| format!(r#""{n}":{{"lastPlayed":{n},"favorite":false,"customHotkeys":{{"a{n}":{{"0":[17,112],"1":null}}}},"view":"list"}}"#))
        .collect();
    let titles: Vec<_> = (0..14_000)
        .map(|n| {
            format!(
                r#""{n}":{{"id":"{n}","name":"Generated title number {n}","slug":"generated-title-number-{n}","thumbnail":"https://example.org/titles/{n}/thumb.webp?v={revision}","platforms":["steam","epic"],"games":[{{"id":"g{n}","platform":"steam","flags":{n},"trainer":{{"id":"t{n}","cheats":24,"updated":"2026-11-02T10:00:00Z"}}}}]}}"#
            )
        })
        .collect();
    format!(
        r#"{{"token":{{"accessToken":"tok-{revision}","expiresAt":2000000000.5}},"gamePreferences":{{{}}},"titles":{{{}}}}}"#,
        preferences.join(","),
        titles.join(",")
    )
}

fn main() {
    let root = env::temp_dir().join(format!("store-bench-{}", std::process::id()));
    let dir = root.join("wemod").join(r"Local Storage\leveldb");
    fs::create_dir_all(&dir).unwrap();
    let utf16 = env::args().any(|arg| arg == "utf16");
    {
        let mut db = rusty_leveldb::DB::open(Path::new(&dir), rusty_leveldb::Options::default()).unwrap();
        // How many writes of the store its log still holds.
        let revisions = env::args().find_map(|arg| arg.parse().ok()).unwrap_or(3);
        for revision in 0..revisions {
            let text = json(revision);
            if revision == 0 {
                println!("{:.2} MB of JSON, {}", text.len() as f64 / 1048576., if utf16 { "UTF-16" } else { "Latin-1" });
            }
            let raw: Vec<u8> = match utf16 {
                true => std::iter::once(0).chain(text.encode_utf16().flat_map(u16::to_le_bytes)).collect(),
                false => std::iter::once(1).chain(text.bytes()).collect(),
            };
            db.put(b"_file://\x00\x01infinity:globalStore", &raw).unwrap();
        }
        db.flush().unwrap();
        // Opened once more, the log goes into a table: how the store lies once Wand was started again.
        if env::args().any(|arg| arg == "table") {
            drop(db);
            rusty_leveldb::DB::open(Path::new(&dir), rusty_leveldb::Options::default()).unwrap();
        }
    }
    // SAFETY: no other thread runs.
    unsafe { env::set_var("APPDATA", &root) };
    let before = LIVE.load(Relaxed);
    PEAK.store(before, Relaxed);
    let started = Instant::now();
    let custom = store::hotkeys().unwrap();
    println!("{} games with hotkeys, peak heap {:.1} MB, {:?}", custom.len(), (PEAK.load(Relaxed) - before) as f64 / 1048576., started.elapsed());
    fs::remove_dir_all(&root).unwrap();
}
