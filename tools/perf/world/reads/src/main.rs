//! What a read of another process's memory costs that process: starts itself as the one read, then reads it in blocks.
use std::{env, io::{BufRead, BufReader}, process::{Command, Stdio}, time::{Duration, Instant}};
use windows_sys::Win32::{Foundation::*, System::{Diagnostics::Debug::ReadProcessMemory, Memory::*, Threading::*}, UI::WindowsAndMessaging::*};

/// Spins; each second: how long it did not run, in gaps over 5 us, and the longest; a call to the server a millisecond, how long the slowest took.
fn read() {
    let mut memory = vec![1_u8; 512 << 20];
    println!("at {}", memory.as_ptr() as usize);
    let (mut last, mut second) = (Instant::now(), Instant::now());
    let (mut lost, mut most, mut gaps, mut called, mut slowest, mut calls, mut all) = (Duration::ZERO, Duration::ZERO, 0, Instant::now(), Duration::ZERO, 0, Duration::ZERO);
    loop {
        let now = Instant::now();
        let gap = now - last;
        if gap > Duration::from_micros(5) { lost += gap; gaps += 1; most = most.max(gap); }
        last = now;
        if now - called > Duration::from_millis(1) {
            called = now;
            // SAFETY: a plain query that Wine asks its server for.
            unsafe { let mut code = 0; GetExitCodeProcess(OpenProcess(PROCESS_QUERY_INFORMATION, 0, GetCurrentProcessId()), &mut code); }
            let took = now.elapsed(); all += took; calls += 1; slowest = slowest.max(took);
            last = Instant::now();
        }
        if now - second > Duration::from_secs(1) {
            println!("stood {:.1} ms in {gaps} gaps, longest {:.2} ms; a server call {:.0} us, slowest {:.2} ms", lost.as_secs_f64() * 1e3, most.as_secs_f64() * 1e3, all.as_secs_f64() * 1e6 / calls.max(1) as f64, slowest.as_secs_f64() * 1e3);
            (lost, most, gaps, second, slowest, calls, all) = (Duration::ZERO, Duration::ZERO, 0, now, Duration::ZERO, 0, Duration::ZERO);
            memory[0] += 1; if memory[0] > 200 { return; }
        }
    }
}

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() > 1 && args[1] == "read" { return read(); }
    let mut game = Command::new(&args[0]).arg("read").stdout(Stdio::piped()).spawn().unwrap();
    let mut lines = BufReader::new(game.stdout.take().unwrap()).lines().map(|line| line.unwrap());
    let at: usize = lines.next().unwrap()[3..].trim().parse().unwrap();
    println!("alone:  {}", { lines.next(); lines.next().unwrap() });
    // SAFETY: a handle for the whole run; each read is into a buffer of its size.
    let process = unsafe { OpenProcess(PROCESS_VM_READ | PROCESS_QUERY_INFORMATION, 0, game.id()) };
    let mut query = |name: &str, one: &mut dyn FnMut(usize) -> usize| {
        let (begun, mut calls, mut bytes) = (Instant::now(), 0, 0);
        while begun.elapsed() < Duration::from_millis(3200) { bytes += one(calls); calls += 1; }
        let took = begun.elapsed().as_secs_f64();
        for line in lines.by_ref().take(2) { println!("{name}:  {line}"); }
        println!("     {:.0} calls a second, {:.1} us each, {:.0} MB/s", calls as f64 / took, took * 1e6 / calls as f64, bytes as f64 / took / 1048576.);
    };
    for size in [64_usize, 4096, 65536, 262144] {
        let mut buffer = vec![0_u8; size];
        query(&format!("read {size}"), &mut |n| { let mut got = 0; let from = at + (n * size) % (500 << 20); unsafe { ReadProcessMemory(process, from as *const _, buffer.as_mut_ptr().cast(), size, &mut got) }; got });
    }
    let mut region = MEMORY_BASIC_INFORMATION::default();
    query("VirtualQueryEx", &mut |_| { unsafe { VirtualQueryEx(process, at as *const _, &mut region, size_of_val(&region)) }; 0 });
    game.kill().ok();
}
