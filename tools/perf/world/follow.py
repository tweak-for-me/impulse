#!/usr/bin/env python3
"""follow.py <checkout> <before|after>: puts a counter into the scan crate of a copy of impulse-overlay that is never pushed, and a test that follows 40,000
matrices that stand still, 8 to a page: calls, time and memory of a sample. Then `cargo test -p overlay-scan measure_still -- --nocapture`. The crate is taken as
it was before `7d86cff`, or with it."""
import subprocess, sys
repo, which = sys.argv[1:]
for f in ('lib.rs', 'follow.rs'):
    text = subprocess.run(['git', '-C', repo, 'show', '7d86cff%s:crates/scan/src/%s' % ('^' if which == 'before' else '', f)], capture_output=True, text=True, check=True).stdout
    if f=='lib.rs':
        text=text.replace("    fn fill(&self, address: usize, bytes: &mut [u8]) -> bool {\n","    fn fill(&self, address: usize, bytes: &mut [u8]) -> bool {\n        CALLS.fetch_add(1, std::sync::atomic::Ordering::Relaxed);\n",1)
        text=text.replace("pub struct Memory {","pub static CALLS: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);\n\npub struct Memory {",1)
    else:
        all_='self.0' if which == 'before' else 'self.all'
        text=text.replace("    /// Most are no cameras any more.","    pub fn kept(&self) -> usize {\n        %s.iter().map(|one| one.facing.capacity() * size_of::<Option<Vec3>>()).sum()\n    }\n\n    /// Most are no cameras any more."%all_,1)
        text+='''
#[cfg(test)]
mod measure {
    use std::{sync::atomic::Ordering::Relaxed, time::Instant};

    use camera::Pose;

    use super::*;

    #[test]
    fn measure_still_copies() {
        let mut heap = vec![[0f32; 16]; 40_000 * 8 + 64];
        let first = heap.as_ptr() as usize;
        let skip = (first.next_multiple_of(64) - first) / 64;
        let pose = Pose { at: [120., 40., 3.], turn: [4., 98., 0.], fov: 90. };
        let matrix: [f32; 16] = pose.matrix(16. / 9.);
        let places: Vec<usize> = (0..40_000).map(|i| skip + i * 8).collect();
        for &place in &places { heap[place] = matrix; }
        let memory = Memory::of(std::process::id()).unwrap();
        let mut follow = Follow::new(places.iter().map(|&place| heap.as_ptr() as usize + place * 64).collect::<Vec<_>>());
        let (calls, begun) = (crate::CALLS.load(Relaxed), Instant::now());
        for _ in 0..100 { follow.sample(&memory, 16. / 9.); }
        println!("MEASURE calls a sample {}, ms a sample {:.2}, kept KB after 100 samples {}, steady {}", (crate::CALLS.load(Relaxed) - calls) / 100, begun.elapsed().as_secs_f64() * 10., follow.kept() >> 10, follow.steady());
    }
}
'''
    open(repo + '/crates/scan/src/' + f, 'w').write(text)
