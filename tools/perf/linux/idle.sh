#!/bin/bash
# idle.sh <before|after> <seconds>: Impulse alone, the wakeups of its threads with the window visible, then minimized.
. "$(dirname "$(readlink -f "$0")")/env.sh"
which=$1 seconds=$2; out=$SP/runs/$which-idle.txt
$T/stop.sh
$T/start.sh $SP/Impulse-$which.exe $out &
sleep ${SETTLE:-14}
P=$($T/pid.sh Impulse-$which.exe)
for state in visible minimized; do
  [ $state = minimized ] && xdotool windowminimize $(xdotool search --name '^Impulse' | tail -1) && sleep 3
  echo "== $which $state"; a=$(tail -1 $out); python3 $T/threads.py $P $seconds $EACH 2>/dev/null; b=$(tail -1 $out)
  python3 $T/diff.py "$a" "$b" | head -1
done
[ -n "$KEEP" ] || $T/stop.sh
