#!/bin/bash
# offs.sh <times> <d3d9|d3d9ex|d3d11|d3d12> <build>...: how far a mark on a still point is off while the camera turns, 40 pictures a run; 0.7 px is the pictures' own precision.
# Needs switches.patch in the demo. LANE, and for the game: LOAD copies a frame for its GPU, SYNC its interval, AHEAD frames on their way (3 at most) and BUFFERS of the
# swap chain in Direct3D 12, STUCK=1 a queue that waits for the CPU after Present, SIDE=1 a second window with frames of its own, RESIZES=1 another size each second.
# After a new size the Direct3D 12 stand-in has a queue for each buffer, and vkd3d shows a buffer the other queue has not drawn yet, so its own picture is an old one now
# and then: QUEUES=1 keeps the one queue, DONE=1 waits before Present. OFFS=2 prints when each bad picture was taken.
W=$(cd "$(dirname "$(readlink -f "$0")")" && pwd); . $W/env.sh; n=$1 kind=$2; shift 2; export OFFS=${OFFS:-1}
for i in $(seq $n); do for b in "$@"; do
  LIMIT=${LIMIT:-40} $W/check.sh $b check world $kind >/dev/null; f=$R/run/$b-check-world-$kind.txt
  echo "$b $kind: $(grep -a '^offs' $f | python3 -c "
import re, sys
off = sorted(float(x) for x in re.findall(r'[\d.]+', sys.stdin.readline()))
print('%d pictures, worst %.1f, median %.1f px' % (len(off), off[-1], off[len(off) // 2]) if off else 'none')")$(grep -a 'a Present took' $f | head -n 1 | sed 's/^/, /') | $(tail -n 1 $f | cut -c1-120)"
done; done
