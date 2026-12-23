#!/bin/bash
# cycles.sh <before|after>: the live heap after rounds of opening and closing the map, then of walking the game list.
. "$(dirname "$(readlink -f "$0")")/env.sh"
which=$1; out=$SP/runs/$which-cycles.txt
live() { sleep 2.2; echo "$1: $(tail -1 $out | grep -oE '(live|peak)=[0-9.]+' | tr '\n' ' ')"; }
$T/stop.sh; python3 $T/prep.py plain
$T/start.sh $SP/Impulse-$which.exe $out &
sleep 13; xdotool windowactivate $(xdotool search --name '^Impulse' | tail -1); sleep 1; echo "== $which"; live start
for round in 1 2 3; do
  for i in 1 2 3 4; do xdotool mousemove 925 580 click 1; sleep 0.8; xdotool key Escape; sleep 0.5; done
  live "map x$((round * 4))"
done
import -window root $SP/runs/$which-cycles-map.png
for round in 1 2 3; do
  for i in 1 2 3 4 5 6 7 8 9 0; do xdotool mousemove 470 $((306 + i * 40)) click 1; sleep 0.35; done
  live "games x$((round * 10))"
done
import -window root $SP/runs/$which-cycles-games.png
[ -n "$LONG" ] && { sleep $LONG; live "after $LONG s"; }
$T/stop.sh
