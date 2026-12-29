#!/bin/bash
# quick.sh <build> <wm>: quick and slow presses of the overlay's hotkey over the stand-in game, and what the hook saw.
. "$(dirname "$(readlink -f "$0")")/env.sh"
W=$1 wm=$2; $Q/stop.sh; $Q/wm.sh $wm; export L=$SP/runs/p-$W-quick-$wm.log
n() { grep -cE "overlay: (opens|closes)" $L; }
quick() { echo "== quick" >> $L; xdotool key ctrl+shift+o; sleep 1.2; }
export -f n quick; export KEEP=1 FRONT=1 SETTLE=9 TOP=1 DOCKS= STANDIN=${STANDIN:-1920x1080}
export DO='game; sleep 1; for p in 5 5 5 5 5 5 5 5 5; do sleep $p; a=$(n); quick; b=$(n); echo -n "$((b-a)) "; done; echo "after"'
$Q/run.sh $W quick-$wm 1 2>&1 | grep "after"
