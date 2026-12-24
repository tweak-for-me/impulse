import re, sys
def read(line):
    d = {}
    for k, v in re.findall(r'(\S+?)>?=([\d.]+)', line): d[k] = d.get(k, 0) + float(v)
    return float(line.split()[0]), d
(t0, a), (t1, b) = map(read, sys.argv[1:3])
s = t1 - t0
keep = ('requests', 'draws', 'presents', 'allocs', 'positions', 'reads')
print(f'over {s:.0f} s: ' + '  '.join(f'{k}/s={(b[k] - a[k]) / s:.1f}' for k in keep if k in b) + f"  MB/s={(b['bytes'] - a['bytes']) / s / 1048576:.2f}  {(b.get('drawn', 0) - a.get('drawn', 0)) / 1000 / max(b['draws'] - a['draws'], 1):.2f} ms and {(b['allocs'] - a['allocs']) / max(b['draws'] - a['draws'], 1):.0f} allocs per draw  live={b['live']:.1f} MB peak={b['peak']:.1f} MB")
took = sorted((int(k.split('|')[1]), b[k] - a.get(k, 0)) for k in b if k.startswith('took|'))
def within(share):
    seen, all = 0, sum(n for _, n in took)
    for step, n in took:
        seen += n
        if seen >= share * all: return (step + 1) / 4
if sum(n for _, n in took):
    over = sum(n for step, n in took if step >= 33)
    print(f"a draw within: p50={within(.5)} p95={within(.95)} p99={within(.99)} longest={within(1)} ms, over 8.33 ms: {over:.0f} of {sum(n for _, n in took):.0f}; textures={(b.get('textures', 0) - a.get('textures', 0)) / 1048576:.1f} MB poured={(b.get('poured', 0) - a.get('poured', 0)) / 1e6:.1f} Mpx")
views = {k: (b[k] - a.get(k, 0)) / s for k in b if '|' not in k and k not in keep + ('live', 'peak', 'bytes', 'catalog', 'drawn', 'textures', 'poured')}
print('views/s: ' + '  '.join(f'{k}={v:.1f}' for k, v in sorted(views.items(), key=lambda x: -x[1]) if v > 0.04))

# What each view and component costs a draw itself: per phase, then in all.
import collections
cost, n = collections.defaultdict(lambda: collections.defaultdict(float)), max(b['draws'] - a['draws'], 1)
causes = {k.split('|')[1]: (b[k] - a.get(k, 0)) / s for k in b if k.startswith('cause|')}
notes = {k[1:]: v for k, v in causes.items() if k[:1] == '@'}; causes = {k: v for k, v in causes.items() if k[:1] != '@'}
if notes: print('notifies/s: ' + '  '.join(f'{k}={v:.1f}' for k, v in sorted(notes.items(), key=lambda x: -x[1])[:14] if v > 0.05))
if causes: print('draws/s by what asked: ' + '  '.join(f'{k or "nothing"}={v:.1f}' for k, v in sorted(causes.items(), key=lambda x: -x[1])[:12] if v > 0.05))
for k in b:
    if '|' in k and not k.startswith(('cause|', 'took|')):
        name, phase, what = k.rsplit('|', 2); d = (b[k] - a.get(k, 0)) / n
        cost[name][phase + what] += d; cost[name][what] += d
if cost:
    print('a draw, own cost:      us  allocs   layout/prepaint/paint us')
    for name, c in sorted(cost.items(), key=lambda x: -x[1]['ns'])[:45]:
        if c['ns'] < 5e3: break
        print(f"  {name[:58]:58} {c['ns'] / 1e3:7.0f} {c['al']:7.0f}   {c['request_layoutns'] / 1e3:.0f}/{c['prepaintns'] / 1e3:.0f}/{c['paintns'] / 1e3:.0f}   {c['request_layoutal']:.0f}/{c['prepaintal']:.0f}/{c['paintal']:.0f}")
