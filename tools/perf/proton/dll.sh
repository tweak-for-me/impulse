#!/bin/bash
# dll.sh <build> <scenario> [name]: microseconds the overlay's DLL holds a drawn Present of the stand-in game, from its own counters.
. "$(dirname "$(readlink -f "$0")")/env.sh"
$Q/batch.sh $1 $2 > /dev/null 2>&1; python3 - $SP/runs/p-$1-$2.txt "$2 ${3:-}" <<'PY'
import re, sys
rows = [dict((k, int(v)) for k, v in re.findall(r'ov\.(dll\w+)=(\d+)', l)) for l in open(sys.argv[1]) if 'ov.dllns' in l]
rows = [r for r in rows if r['dlldrew']]
a, b = rows[len(rows) // 2], rows[-1]
n = b['dlldrew'] - a['dlldrew']
print(f"{sys.argv[2]:24} drawn {n}, {(b['dllns'] - a['dllns']) / n / 1000:.1f} us a drawn Present, longest {b['dllworst'] / 1000:.0f} us")
PY
