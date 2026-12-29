#!/bin/bash
# heap_cycle.sh <before|after>: large live blocks at the start, with the map open, and 200 s after it closed. Read them with heap.py.
. "$(dirname "$(readlink -f "$0")")/env.sh"
which=$1; out=$SP/runs/$which-heap.txt; export IMPULSE_AUDIT_HEAP=1
$T/stop.sh; python3 $T/prep.py plain
$T/start.sh $SP/Impulse-$which.exe $out &
keep() { sleep 2.5; cp ${out%.txt}.heap $SP/runs/$which-heap-$1.heap; echo "$1: $(tail -1 $out | grep -oE '(live|peak)=[0-9.]+' | tr '\n' ' ')"; }
sleep 16; xdotool windowactivate $(xdotool search --name '^Impulse' | tail -1); sleep 1; keep start
xdotool mousemove 925 580 click 1; sleep 3; keep open
xdotool key Escape; keep closed
sleep ${WAIT:-200}; keep later
$T/stop.sh
