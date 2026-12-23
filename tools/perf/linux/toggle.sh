#!/bin/bash
# toggle.sh <exe label>: the overlay's hotkey pressed six times over the game; each press must open or close it.
. "$(dirname "$(readlink -f "$0")")/env.sh"
which=$1; out=$SP/runs/$which-toggle.txt; export IMPULSE_AUDIT_WINDOWS=1 IMPULSE_AUDIT_SPEED=5
$T/stop.sh; python3 $T/prep.py pane; echo "== $which"
wine 'C:\steam\steamapps\common\Game0\game.exe' > /dev/null 2>&1 & sleep 2
$T/start.sh $SP/Impulse-$which.exe $out --launch 'store:steam:100000@c:\steam\steamapps\common\game0' &
sleep 13; xdotool search --name '^AuditGame$' windowactivate; sleep 3
for i in 1 2 3 4 5 6; do
  xdotool key --clearmodifiers ctrl+shift+o; sleep ${GAP:-3}
  # The overlay covers the whole screen; the stand-in game is white and does not.
  import -window root -crop 40x40+1840+40 +repage $SP/t.png; c=$(convert $SP/t.png -scale 1x1 -format '%[pixel:p{0,0}]' info:)
  import -window root -crop 40x40+900+600 +repage $SP/t.png; g=$(convert $SP/t.png -scale 1x1 -format '%[pixel:p{0,0}]' info:)
  echo "press $i: middle $g, corner $c, front: $(xdotool getactivewindow getwindowname 2>/dev/null)"
done
grep -a -i "overlay\|canvas" ${out%.txt}.log | tr -d '\r' | cut -c1-160 | tail -8; $T/stop.sh
