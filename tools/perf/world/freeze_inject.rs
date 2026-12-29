//! stress <demo.exe> <times> [game args]: a stand-in game, and as many threads started in it one after another as asked, from its first moment on.
use std::{env, path::Path, process::Command, sync::atomic::{AtomicUsize, Ordering::Relaxed}, thread, time::{Duration, Instant}};
static DONE: AtomicUsize = AtomicUsize::new(0);
fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    let times: usize = args[1].parse().unwrap();
    let mut game = Command::new(&args[0]).args(&args[2..]).spawn().unwrap();
    let pid = game.id();
    thread::spawn(move || {
        let (mut last, mut since) = (0, Instant::now());
        loop {
            thread::sleep(Duration::from_millis(100));
            let now = DONE.load(Relaxed);
            if now != last { (last, since) = (now, Instant::now()) }
            if since.elapsed() > Duration::from_secs(4) { println!("STANDS after {now} loads"); std::process::exit(9) }
        }
    });
    let x86 = args[0].to_lowercase().contains("syswow64"); let dll = Path::new(if x86 { r"C:\windows\syswow64\avrt.dll" } else { r"C:\windows\system32\avrt.dll" });
    let mut took = Vec::new();
    let all = Instant::now();
    while took.len() < times && all.elapsed() < Duration::from_secs(12) {
        let started = Instant::now();
        match overlay_inject::load(pid, dll) { Ok(()) => { took.push(started.elapsed().as_micros()); DONE.fetch_add(1, Relaxed); }, Err(error) => { if all.elapsed().as_millis() % 50 == 0 { println!("{} ms: {error}", all.elapsed().as_millis()); } thread::sleep(Duration::from_millis(2)) } }
    }
    let alive = game.try_wait().unwrap().is_none();
    let mut sorted = took.clone(); sorted.sort();
    let at = |part: usize| sorted.get(sorted.len() * part / 100).copied().unwrap_or(0);
    println!("{} loads in {} ms, alive {alive}, us each p50 {} p95 {} p99 {} max {}, first {:?}", took.len(), all.elapsed().as_millis(), at(50), at(95), at(99), sorted.last().copied().unwrap_or(0), &took[..took.len().min(6)]);
    game.kill().ok();
}
