#!/bin/bash
# follow.sh <exe label>: how often the player's position is asked, and what is drawn, over the game, in the open overlay and once it left.
. "$(dirname "$(readlink -f "$0")")/env.sh"
which=$1; out=$SP/runs/$which-follow.txt; export IMPULSE_AUDIT_WINDOWS=1 IMPULSE_AUDIT_SPEED=${SPEED:-40}
game() { xdotool search --name '^AuditGame$' windowactivate 2>/dev/null; }
app() { xdotool search --name '^Impulse' 2>/dev/null | tail -1; }
n() { tail -1 $out | grep -oP " $1=\K\d+"; }
step() { local a=$(n positions) d=$(n draws); sleep ${2:-3}; echo "$1: $(( ($(n positions) - a) / ${2:-3} )) positions/s, $(( ($(n draws) - d) / ${2:-3} )) draws/s"; import -window root $SP/runs/$which-follow-$3.png; }
$T/stop.sh; python3 $T/prep.py pane; echo "== $which"
wine 'C:\steam\steamapps\common\Game0\game.exe' > /dev/null 2>&1 & sleep 2
$T/start.sh $SP/Impulse-$which.exe $out --launch 'store:steam:100000@c:\steam\steamapps\common\game0' &
sleep 13; game; sleep 4; step "over the game" 3 1
xdotool key --clearmodifiers ctrl+shift+o; sleep 4; step "in the open overlay" 3 2; sleep 2; import -window root $SP/runs/$which-follow-2b.png
xdotool key --clearmodifiers ctrl+shift+o; sleep 2; step "over the game again" 3 3
xdotool windowactivate $(app); sleep 2; step "Impulse in front" 3 4
$T/stop.sh
