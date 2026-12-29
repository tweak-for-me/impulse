# takes.py <checkout>: how many images the DLL makes only to ask Vulkan for their size, a line for every 5 opened frames into C:\takes.txt. For the DLL before
# `perf(depth): the size of a Vulkan depth image is asked once` too. For a copy that is never pushed.
import sys
at = sys.argv[1] + '/crates/dll/src/draw/vulkan/depth'
p=at+'/hooks.rs'; s=open(p).read()
s=s.replace("pub(super) fn takes(device: &Device, [width, height]: [u32; 2], format: vk::Format) -> u64 {","""pub static COUNT: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
pub static NS: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
pub static OPENED: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
pub(super) fn opened() {
    use std::{io::Write, sync::atomic::Ordering::Relaxed};
    let n = OPENED.fetch_add(1, Relaxed) + 1;
    if n % 5 == 0 {
        let line = format!("{n} frames, {} images made to ask, {} us", COUNT.load(Relaxed), NS.load(Relaxed) / 1000);
        let _ = std::fs::OpenOptions::new().create(true).append(true).open("C:\\\\takes.txt").map(|mut f| writeln!(f, "{line}"));
    }
}
pub(super) fn takes(device: &Device, size: [u32; 2], format: vk::Format) -> u64 {
    let at = std::time::Instant::now();
    let r = takes_(device, size, format);
    COUNT.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    NS.fetch_add(at.elapsed().as_nanos() as u64, std::sync::atomic::Ordering::Relaxed);
    r
}
fn takes_(device: &Device, [width, height]: [u32; 2], format: vk::Format) -> u64 {""")
open(p,'w').write(s)
p=at+'.rs'; s=open(p).read()
s=s.replace("    fn open(&mut self, click: Click) {\n","    fn open(&mut self, click: Click) {\n        hooks::opened();\n")
open(p,'w').write(s)
