"""Wakeups and CPU by thread name over a window: threads.py <pid> <seconds>. Counts voluntary context switches."""
import collections, pathlib, sys, time

pid, seconds = sys.argv[1], float(sys.argv[2])

def sample():
    out = {}
    for task in pathlib.Path(f'/proc/{pid}/task').iterdir():
        try:
            status = dict(line.split(':', 1) for line in (task / 'status').read_text().splitlines() if ':' in line)
            stat = (task / 'stat').read_text().rsplit(')', 1)[1].split()
        except OSError:
            continue
        out[task.name] = (status['Name'].strip() + (f' {task.name}' if len(sys.argv) > 3 else ''), int(status['voluntary_ctxt_switches']), int(stat[11]) + int(stat[12]))
    return out

before = sample()
time.sleep(seconds)
after = sample()
wakes, ticks, threads = collections.Counter(), collections.Counter(), collections.Counter()
for tid, (name, woke, cpu) in after.items():
    old = before.get(tid, (name, 0, 0))
    wakes[name] += woke - old[1]
    ticks[name] += cpu - old[2]
    threads[name] += 1
print(f'threads={len(after)} wakeups/s={sum(wakes.values()) / seconds:.1f} cpu={sum(ticks.values()) / seconds:.2f}% of a core')
for name, count in wakes.most_common(12):
    if count or ticks[name]:
        print(f'  {name:22} x{threads[name]:<3} {count / seconds:8.1f} wakeups/s  {ticks[name] / seconds:6.2f}% cpu')
