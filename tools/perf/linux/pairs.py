"""pairs.py <old build> <new build>[,<another>...] <tag>[,<tag>...] <scenario>...: the mean of several pairs of `measure.sh`, the counter's own cost taken off."""
import os, pathlib, re, statistics as st, sys
results = pathlib.Path(os.environ.get('SP', pathlib.Path.home() / 'impulse-audit')) / 'results'
def runs(name, tags, builds):
    out = []
    for file in (results / f'{name}-{tag}.txt' for tag in tags):
        for run in re.split(r'^== ', file.read_text(), flags=re.M)[1:] if file.exists() else []:
            if run.split('\n', 1)[0].split()[1] not in builds: continue
            num = lambda key: float(m[1]) if (m := re.search(key + r'=([\d.]+)', run)) else 0.
            per = re.search(r'([\d.]+) ms and (\d+) allocs per draw', run); draws = num('draws/s')
            if per and draws: out.append((draws, float(per[1]), max(num('allocs/s') - 144, 0) / draws, num('live'), num('peak')))
    return out
old, new, tags = (arg.split(',') for arg in sys.argv[1:4])
for name in sys.argv[4:]:
    a, b = runs(name, tags, old), runs(name, tags, new)
    if not a or not b: print(f'{name:12} no pair'); continue
    mean = lambda rows, i: st.mean(row[i] for row in rows)
    each = ' | '.join(' '.join(f'{row[1]:.2f}' for row in rows) for rows in (a, b))
    print(f'{name:12} {len(a)}/{len(b)} runs  draws/s {mean(a, 0):.1f} -> {mean(b, 0):.1f}  ms {mean(a, 1):.2f} -> {mean(b, 1):.2f} ({each})  '
          f'allocs {mean(a, 2):,.0f} -> {mean(b, 2):,.0f}  heap {mean(a, 3):.1f}, {mean(a, 4):.1f} -> {mean(b, 3):.1f}, {mean(b, 4):.1f}')
