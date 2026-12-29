#!/bin/bash
# cover_cycle.sh <exe label>: a window under the game, partly out, under again, activated, the overlay opened and closed: what it draws in each.
. "$(dirname "$(readlink -f "$0")")/env.sh"
which=$1; out=$SP/runs/$which-cycle.txt
game() { xdotool search --name '^AuditGame$' windowactivate 2>/dev/null; }
app() { xdotool search --name '^Impulse' 2>/dev/null | tail -1; }
draws() { tail -1 $out | grep -oP ' draws=\K\d+'; }
step() { local a=$(draws); sleep ${2:-3}; echo "$1: $(( $(draws) - a )) draws in ${2:-3} s"; import -window root $SP/runs/$which-cycle-$3.png; }
$T/stop.sh; python3 $T/prep.py ${PREP:-plain}
if [ "$PREP" = pane ]; then
  export IMPULSE_AUDIT_WINDOWS=1
  wine 'C:\steam\steamapps\common\Game0\game.exe' > /dev/null 2>&1 & sleep 2
  $T/start.sh $SP/Impulse-$which.exe $out --launch 'store:steam:100000@c:\steam\steamapps\common\game0' &
else
  $T/start.sh $SP/Impulse-$which.exe $out --game 'C:\steam\steamapps\common\Game0\game.exe' &
fi
sleep 13; xdotool windowmove $(app) 100 50; game; sleep 2
step "under the game" 3 1
xdotool windowmove $(app) 600 300; step "partly out, the game still in front" 3 2
xdotool windowmove $(app) 100 50; sleep 1; step "under it again" 3 3
xdotool windowactivate $(app); step "activated" 3 4
game; sleep 1; step "the game in front again" 3 5
xdotool key --clearmodifiers ctrl+shift+o; step "the overlay opened from under the game" 4 6
xdotool key --clearmodifiers ctrl+shift+o; sleep 2; step "the overlay closed" 3 7
$T/stop.sh
