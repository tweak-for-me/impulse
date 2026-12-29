#!/bin/bash
# cover.sh <build> <size> <wm...>: with the overlay open, does the screen show the game with the overlay drawn in it, or Impulse's own window over it?
. "$(dirname "$(readlink -f "$0")")/env.sh"
W=$1; export STANDIN=$2; shift 2
export KEEP=1 FRONT=1 SETTLE=4 TOP=1 DOCKS=minimap
for wm in "$@"; do
  $Q/stop.sh; $Q/wm.sh $wm > /dev/null
  export OUT=$SP/runs/cover-$W-$wm-$STANDIN${COMP:+-$COMP}
  export DO='game; sleep 1; import -window root $OUT-cards.png; for i in ctrl shift; do xdotool keydown $i; sleep 0.05; done; xdotool key o; xdotool keyup shift ctrl; sleep 2; import -window root $OUT-open.png'
  $Q/run.sh $W cover-$wm 1 > /dev/null 2>&1
  python3 - $OUT $wm $STANDIN "$(grep -hE 'overlay: (opens|closes)' $SP/runs/p-$W-cover-$wm.log | sed 's/.*overlay: //' | tr '\n' ',')" <<'PY'
import sys
from PIL import Image
out, wm, size, log = sys.argv[1:5]
W, H = map(int, size.split('x'))
def shares(name):
    im = Image.open(f'{out}-{name}.png').convert('RGB').crop((0, 0, W, H)); px = im.load(); n = {}
    for y in range(6, H, 24):
        for x in range(6, W, 24):
            p = px[x, y]
            k = 'game' if p == (51, 102, 153) else 'layer' if max(abs(a - b) for a, b in zip(p, (154, 178, 204))) < 3 else 'black' if p == (0, 0, 0) else 'other'
            n[k] = n.get(k, 0) + 1
    t = sum(n.values()); return ' '.join(f'{k} {100 * v // t}%' for k, v in sorted(n.items(), key=lambda e: -e[1]))
print(f'{wm:10} cards: {shares("cards"):42} open: {shares("open"):42} log: {log}')
PY
done
