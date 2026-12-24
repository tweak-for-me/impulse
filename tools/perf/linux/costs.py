"""costs.py <results file> <build a> <build b>: what each view costs a draw in both, the largest changes first."""
import re, sys
def read(path, build):
    text = open(path).read(); part = re.split(r'^== ', text, flags=re.M)
    part = next(p for p in part if re.match(r'\S+ ' + re.escape(build) + r'\b', p)); out = {}
    for line in part.split('a draw, own cost')[1].splitlines()[1:]:
        m = re.match(r'  (.+?)\s+(\d+)\s+(\d+)\s+(\d+)/(\d+)/(\d+)\s+(\d+)/(\d+)/(\d+)', line)
        if m: out[m[1]] = tuple(map(int, m.groups()[1:3]))
    return out
a, b = (read(sys.argv[1], build) for build in sys.argv[2:4])
rows = sorted(((b.get(k, (0, 0))[0] - a.get(k, (0, 0))[0], b.get(k, (0, 0))[1] - a.get(k, (0, 0))[1], k) for k in a.keys() | b.keys()), key=lambda r: -abs(r[1]))
print(f'{"":32} {"us":>6} {"allocs":>6}  {sys.argv[2]} -> {sys.argv[3]}')
for us, al, k in rows[:14]: print(f'  {k[:30]:30} {us:+6} {al:+6}  {a.get(k)} -> {b.get(k)}')
print('  sum'.ljust(32), f'{sum(r[0] for r in rows):+6} {sum(r[1] for r in rows):+6}')
