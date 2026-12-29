#!/bin/bash
# measure.sh <scenario>...: each scenario on both builds, one run at a time. Results go to $SP/results/<scenario>.txt.
. "$(dirname "$(readlink -f "$0")")/env.sh"
export IMPULSE_AUDIT_REGIONS=${IMPULSE_AUDIT_REGIONS:-12} IMPULSE_AUDIT_CORNERS=${IMPULSE_AUDIT_CORNERS:-60}
for name in "$@"; do
  for which in ${ONLY:-before after}; do
    echo "== $name $which"
    case $name in
      live) SETTLE=13 $T/scenario.sh $which $name 8;;
      # The window under all of the game, as in fullscreen; then with the map left open under it.
      covered) SETTLE=13 DO='xdotool windowmove $(app) 100 50' $T/scenario.sh $which $name 8;;
      covered-map) SETTLE=13 DO='. $T/open_map.sh; xdotool windowmove $(app) 100 50' $T/scenario.sh $which $name 8;;
      live-minimized) FRONT=1 SETTLE=13 DO='xdotool windowminimize $(app)' $T/scenario.sh $which $name 8;;
      log) IMPULSE_AUDIT_LOG=5 SETTLE=13 $T/scenario.sh $which $name 8;;
      log-2000) IMPULSE_AUDIT_LOG=5 IMPULSE_AUDIT_MODS=2000 SETTLE=15 $T/scenario.sh $which $name 8;;
      map) SETTLE=13 DO='. $T/open_map.sh' $T/scenario.sh $which $name 8;;
      map-front) FRONT=1 SETTLE=13 DO='. $T/open_map.sh' $T/scenario.sh $which $name 8;;
      # The pointer crosses the map's own buttons, then the map: what it changes must not reach the page under it.
      map-hover) FRONT=1 SETTLE=13 DO='. $T/open_map.sh' DURING='while true; do for y in 718 760 794 836 870; do xdotool mousemove 1529 $y; sleep 0.1; done; done' $T/scenario.sh $which $name 8;;
      map-pan) FRONT=1 SETTLE=13 DO='. $T/open_map.sh; xdotool mousemove 1300 600; for i in 1 2 3; do xdotool click 4; sleep 0.3; done; xdotool mousedown 1' DURING='while true; do for x in 1290 1280 1270 1260 1270 1280 1290 1300; do xdotool mousemove $x 600; sleep 0.03; done; done' $T/scenario.sh $which $name 8;;
      # What changes the map's own view: its toolbar, a pin picked, a group switched off and on.
      map-use) FRONT=1 SETTLE=13 DO='. $T/open_map.sh' DURING='while true; do for at in "383 202" "383 202" "383 433" "383 433" "1125 562" "1000 470"; do xdotool mousemove $at; sleep 0.15; xdotool click 1; sleep 0.35; done; done' $T/scenario.sh $which $name 8;;
      map-minimized) FRONT=1 SETTLE=13 DO='. $T/open_map.sh; xdotool windowminimize $(app)' $T/scenario.sh $which $name 8;;
      pane) PREP=pane IMPULSE_AUDIT_WINDOWS=1 SETTLE=15 DO='. $T/pane.sh' $T/scenario.sh $which $name 8;;
      pane-drive) IMPULSE_AUDIT_SPEED=40 PREP=pane IMPULSE_AUDIT_WINDOWS=1 SETTLE=15 DO='. $T/pane.sh' $T/scenario.sh $which $name 8;;
      hud-pan) FRONT=1 PREP=pane IMPULSE_AUDIT_WINDOWS=1 SETTLE=15 DO='. $T/hud.sh; xdotool mousemove 1240 600; for i in 1 2 3; do xdotool click 4; sleep 0.3; done; xdotool mousedown 1' DURING='while true; do for x in 1230 1220 1210 1200 1210 1220 1230 1240; do xdotool mousemove $x 600; sleep 0.03; done; done' $T/scenario.sh $which $name 8;;
      # The pointer goes down and up the mods' rows, the map and the minimap beside them.
      hud-hover) FRONT=1 PREP=pane IMPULSE_AUDIT_WINDOWS=1 SETTLE=15 DO='. $T/hud.sh' DURING='while true; do for y in 436 480 524 568 612 656 700 744 788 832 876 920; do xdotool mousemove 300 $y; sleep 0.06; done; done' $T/scenario.sh $which $name 8;;
      # The main window in front, the pointer going down and up the library's rows: every draw replays the page beside them.
      side-hover) FRONT=1 SETTLE=13 DO='xdotool windowactivate $(app)' DURING='while true; do for y in 306 346 386 426 466 506 546 586 626 666; do xdotool mousemove 440 $y; sleep 0.06; done; done' $T/scenario.sh $which $name 8;;
      # The main window in front, scrolled to the mods, the pointer going down and up their rows.
      row-hover) FRONT=1 SETTLE=13 DO='xdotool windowactivate $(app); sleep 0.5; xdotool mousemove 1000 850; for i in 1 2 3 4 5 6 7 8; do xdotool click 5; sleep 0.1; done; sleep 1' DURING='while true; do for y in 300 345 390 435 480 525 570 615 660 705 750; do xdotool mousemove 900 $y; sleep 0.06; done; done' $T/scenario.sh $which $name 8;;
      # The wheel over the mods, up and down.
      mods-scroll) FRONT=1 SETTLE=13 DO='xdotool windowactivate $(app); sleep 0.5; xdotool mousemove 1000 850; for i in 1 2 3 4 5 6 7 8; do xdotool click 5; sleep 0.1; done; sleep 1' DURING='while true; do for b in 5 5 5 5 4 4 4 4; do xdotool click $b; sleep 0.08; done; done' $T/scenario.sh $which $name 8;;
      # The pointer goes along the page's icon buttons, each with a tip that never gets to show.
      tip-hover) FRONT=1 SETTLE=13 DO='xdotool windowactivate $(app)' DURING='while true; do for x in 1419 1465 1511 1557 1511 1465; do xdotool mousemove $x 227; sleep 0.08; done; done' $T/scenario.sh $which $name 8;;
      hud-closed) FRONT=1 PREP=pane IMPULSE_AUDIT_WINDOWS=1 SETTLE=15 DO='. $T/hud_closed.sh' $T/scenario.sh $which $name 4;;
      hud) FRONT=1 PREP=pane IMPULSE_AUDIT_WINDOWS=1 SETTLE=15 DO='. $T/hud.sh' $T/scenario.sh $which $name 8;;
    esac 2>/dev/null
  done | tee $SP/results/$name${TAG:+-$TAG}.txt
done
