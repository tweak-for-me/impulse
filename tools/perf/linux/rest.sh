#!/bin/bash
# rest.sh <exe label>: live heap of a window under the game: at rest, with the overlay open, at rest again; twice.
. "$(dirname "$(readlink -f "$0")")/env.sh"
which=$1; out=$SP/runs/$which-rest.txt
game() { xdotool search --name '^AuditGame$' windowactivate 2>/dev/null; }
app() { xdotool search --name '^Impulse' 2>/dev/null | tail -1; }
now() { echo "$1: $(tail -1 $out | grep -oE ' (draws|live)=[0-9.]+' | tr '\n' ' ')"; }
$T/stop.sh; python3 $T/prep.py pane; export IMPULSE_AUDIT_WINDOWS=1
wine 'C:\steam\steamapps\common\Game0\game.exe' > /dev/null 2>&1 & sleep 2
$T/start.sh $SP/Impulse-$which.exe $out --launch 'store:steam:100000@c:\steam\steamapps\common\game0' &
sleep 13; now "in front"; xdotool windowmove $(app) 100 50; game; sleep 4; now "under the game"
for i in 1 2; do
  xdotool key --clearmodifiers ctrl+shift+o; sleep 4; now "overlay open"; import -window root $SP/runs/$which-rest-open$i.png
  xdotool key --clearmodifiers ctrl+shift+o; sleep 4; now "overlay closed"; [ -n "$IMPULSE_AUDIT_HEAP" ] && cp ${out%.txt}.heap $SP/runs/$which-rest-closed$i.heap
done
xdotool windowactivate $(app); sleep 2; now "in front again"; import -window root $SP/runs/$which-rest-front.png
$T/stop.sh
