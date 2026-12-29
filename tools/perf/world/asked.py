"""asked.py <checkout>: the count of frames asked for and shown, into C:\\asked.txt: which swap chain is counted, how long the one wait for the game's GPU took,
and every 100 frames how many were still on their way as one was shown (0, 1, 2 and so on). For a copy that is never pushed."""
import sys

at = sys.argv[1] + '/crates/dll/src/'


def swap(text, old, new):
    assert text.count(old) == 1, old
    return text.replace(old, new)


p = at + 'world/asked.rs'
s = open(p, encoding='utf-8').read()
chain = '            self.whole &= self.chain.replace(chain).is_none();\n'
s = swap(s, chain, '            note(&format!("{:?} -> {chain:?}, whole {}\\n", self.chain, self.whole));\n' + chain)
taken = '        if let Some(next) = self.frames.pop_front() {\n'
s = swap(s, taken, '        lengths(self.frames.len());\n' + taken)
s = swap(s, '        settle();\n', '        let started = Instant::now();\n        settle();\n        note(&format!("settled in {:?}\\n", started.elapsed()));\n')
s += '''
fn lengths(now: usize) {
    static LENGTHS: Mutex<([u32; 20], u32)> = Mutex::new(([0; 20], 0));
    let Ok(mut held) = LENGTHS.lock() else { return };
    held.0[now] += 1;
    held.1 += 1;
    if held.1 % 100 == 0 {
        let line = format!("{:?}\\n", &held.0[..6]);
        held.0 = [0; 20];
        note(&line);
    }
}

fn note(line: &str) {
    use std::io::Write;
    let _ = std::fs::OpenOptions::new().create(true).append(true).open("C:\\\\asked.txt").and_then(|mut file| file.write_all(line.as_bytes()));
}
'''
open(p, 'w', encoding='utf-8').write(s)
p = at + 'draw/frame.rs'
s = open(p, encoding='utf-8').read()
open(p, 'w', encoding='utf-8').write(swap(s, '#[derive(Clone, Copy, PartialEq)]\npub enum Source', '#[derive(Clone, Copy, Debug, PartialEq)]\npub enum Source'))
