# timing.py <checkout>: what the parts of a drawn frame cost on the presenting thread, printed each 200 frames. For a copy that is never pushed.
import pathlib, sys
root = pathlib.Path(sys.argv[1]) / 'crates/dll/src'
def edit(name, pairs):
    p = root / name; t = p.read_text()
    for old, new in pairs:
        assert t.count(old) == 1, (name, old, t.count(old))
        t = t.replace(old, new)
    p.write_text(t)
(root / 'timing.rs').write_text('''//! TEMPORARY, never merged.
use std::{sync::Mutex, time::{Duration, Instant}};
static SUMS: Mutex<Vec<(&'static str, Duration, Duration, u32)>> = Mutex::new(Vec::new());
pub fn of<T>(what: &'static str, act: impl FnOnce() -> T) -> T {
    let started = Instant::now();
    let made = act();
    let took = started.elapsed();
    let mut sums = SUMS.lock().unwrap();
    match sums.iter_mut().find(|sum| sum.0 == what) {
        Some(sum) => { sum.1 += took; sum.2 = sum.2.max(took); sum.3 += 1; }
        None => sums.push((what, took, took, 1)),
    }
    made
}
pub fn frame() {
    use std::io::Write;
    static FRAMES: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
    if FRAMES.fetch_add(1, std::sync::atomic::Ordering::Relaxed) % 200 != 199 { return; }
    let sums = std::mem::take(&mut *SUMS.lock().unwrap());
    if let Ok(mut file) = std::fs::OpenOptions::new().append(true).create(true).open("C:\\\\ov.log") {
        let text: Vec<String> = sums.iter().map(|(what, sum, most, count)| format!("{what} {:.1}us x{count} most {:.0}", sum.as_secs_f64() * 1e6 / f64::from(*count), most.as_secs_f64() * 1e6)).collect();
        let _ = writeln!(file, "{}", text.join("  "));
    }
}
''')
edit('lib.rs', [('mod overlay;\n', 'mod overlay;\nmod timing;\n')])
edit('overlay.rs', [
 ('        self.world.show(block, api, size, &mut self.scene);\n', '        crate::timing::of("world.show", || self.world.show(block, api, size, &mut self.scene));\n'),
 ('self.world.look(extended, frame, target, renderer)', 'crate::timing::of("look", || self.world.look(extended, frame, target, renderer))'),
 ('            self.ui.show(block, api, size, &mut self.scene);\n', '            crate::timing::of("ui.show", || self.ui.show(block, api, size, &mut self.scene));\n'),
 ('        renderer.draw(target, &mut self.scene, block)\n', '        crate::timing::frame();\n        crate::timing::of("draw", || renderer.draw(target, &mut self.scene, block))\n'),
])
edit('draw/vulkan/renderer.rs', [('if let Err(failed) = self.device.queue_submit(self.queue, &[submit], fence) {', 'if let Err(failed) = crate::timing::of("submit", || self.device.queue_submit(self.queue, &[submit], fence)) {')])
edit('world/pick.rs', [('self.lies(Some(Relief::new(projection, sample)));', 'self.lies(Some(crate::timing::of("relief", || Relief::new(projection, sample))));')])
