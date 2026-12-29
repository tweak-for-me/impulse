"""table.py <tag> [<scenario>...]: `measure.sh`'s results with that tag as one table, a build a line, the counter's own cost taken off."""
import os, pathlib, re, sys
results = pathlib.Path(os.environ.get('SP', pathlib.Path.home() / 'impulse-audit')) / 'results'
WAKEUPS, ALLOCS, MB = 5, 144, 0.03  # what the counter's thread takes each second
tag, names = sys.argv[1], sys.argv[2:]
files = [results / f'{n}-{tag}.txt' for n in names] or sorted(results.glob(f'*-{tag}.txt'), key=lambda f: f.stat().st_mtime)
print('| State | Build | CPU % | Wakeups/s | Draws/s | Requests/s | ms a draw | ms/s | Allocations a draw | Allocations/s | MB/s | Heap, peak MB | Positions/s |')
print('|---|---|---|---|---|---|---|---|---|---|---|---|---|')
for file in files:
    for run in re.split(r'^== ', file.read_text(), flags=re.M)[1:]:
        name, build = run.split('\n', 1)[0].split()
        num = lambda key: float(m[1]) if (m := re.search(key + r'=([\d.]+)', run)) else 0.
        per = re.search(r'([\d.]+) ms and (\d+) allocs per draw', run)
        if not per: print(f'| {name} | {build} | no result |'); continue
        draws, ms = num('draws/s'), float(per[1])
        allocs = max(num('allocs/s') - ALLOCS, 0)
        print(f"| {name} | {build} | {num('cpu'):.0f} | {num('wakeups/s') - WAKEUPS:,.1f} | {draws} | {num('requests/s')} | {ms if draws else '-'} | {draws * ms:.1f} "
              f"| {allocs / draws if draws else 0:,.0f} | {allocs:,.0f} | {max(num('MB/s') - MB, 0):.2f} | {num('live')}, {num('peak')} | {num('positions/s')} |")
