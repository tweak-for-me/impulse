"""moves.py <tag>...: `motion.sh`'s results with those tags as one table, a line a run: draws, presents, how long a draw took, textures."""
import os, pathlib, re, sys
results = pathlib.Path(os.environ.get('SP', pathlib.Path.home() / 'impulse-audit')) / 'results'
ALLOCS = 144  # what the counter's thread allocates each second
print('| State | Build | Run | Draws/s | Presents/s | ms a draw | p50 / p95 / p99 / longest | Over 8.33 ms | Allocations a draw | Textures, MB | Poured, Mpx | Heap, peak MB |')
print('|---|---|---|---|---|---|---|---|---|---|---|---|')
for tag in sys.argv[1:]:
    for file in sorted(results.glob(f'*-{tag}.txt'), key=lambda f: f.stat().st_mtime):
        for run in re.split(r'^== ', file.read_text(), flags=re.M)[1:]:
            name, build = run.split('\n', 1)[0].split()
            num = lambda key: float(m[1]) if (m := re.search(key + r'=([\d.]+)', run)) else 0.
            per = re.search(r'([\d.]+) ms and (\d+) allocs per draw', run)
            if not per: print(f'| {name} | {build} | {tag} | no result |'); continue
            draws = num('draws/s')
            slow = re.search(r'p50=([\d.]+) p95=([\d.]+) p99=([\d.]+) longest=([\d.]+) ms, over 8.33 ms: (\d+) of (\d+)', run)
            times = ' / '.join(slow.groups()[:4]) if slow else '-'
            over = f'{slow[5]} of {slow[6]}' if slow else '-'
            allocs = max(num('allocs/s') - ALLOCS, 0) / draws if draws else 0
            print(f"| {name} | {build} | {tag} | {draws} | {num('presents/s')} | {per[1]} | {times} | {over} | {allocs:,.0f} | {num('textures')} | {num('poured')} | {num('live')}, {num('peak')} |")
