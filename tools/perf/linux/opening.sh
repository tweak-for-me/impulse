#!/bin/bash
# opening.sh <exe label> [times]: how long the overlay takes to open over the game from a window at rest under it.
. "$(dirname "$(readlink -f "$0")")/env.sh"
which=$1; out=$SP/runs/$which-opening.txt; export IMPULSE_AUDIT_WINDOWS=1
app() { xdotool search --name '^Impulse' 2>/dev/null | tail -1; }
$T/stop.sh; python3 $T/prep.py pane
wine 'C:\steam\steamapps\common\Game0\game.exe' > /dev/null 2>&1 & sleep 2
$T/start.sh $SP/Impulse-$which.exe $out --launch 'store:steam:100000@c:\steam\steamapps\common\game0' &
sleep 13; xdotool windowmove $(app) 100 50; xdotool search --name '^AuditGame$' windowactivate; sleep 3
python3 $T/opening.py ${2:-6}; $T/stop.sh
