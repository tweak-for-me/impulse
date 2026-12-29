#!/bin/bash
# batch.sh <build> <scenario...>: the overlay inside the game, one state after another (~45 s each); results $SP/results/ov-<scenario>-<build>.txt
# REST=8: the cards from 8 s after the game came in front, when the hint is gone.
. "$(dirname "$(readlink -f "$0")")/env.sh"
W=$1; shift; export IMPULSE_AUDIT_SPEED IMPULSE_AUDIT_CORNERS=60
HUD='game; sleep 2; xdotool key --clearmodifiers ctrl+shift+o; sleep 5'
# x, y back and forth until killed.
sweep() { local x0=$1 x1=$2 y=$3 dy=${4:-0}; while :; do for x in $(seq $x0 12 $x1) $(seq $x1 -12 $x0); do xdotool mousemove $x $((y + dy * (x - x0) / 12)); sleep 0.012; done; done; }
export -f sweep
for s; do
  out=$SP/results/ov-$s-$W.txt; IMPULSE_AUDIT_SPEED=5
  export DOCKS= DO="${REST:+game; sleep $REST}" DURING= FRONT= SETTLE=22 SECONDS_=8
  case $s in
    none) DOCKS= ;;
    hud-walk) DOCKS=map FRONT=1 DO=$HUD ;;
    stand) DOCKS=minimap IMPULSE_AUDIT_SPEED=0 ;;
    walk) DOCKS=minimap ;;
    three) DOCKS=minimap,nearby,tracking ;;
    hud) FRONT=1 DO=$HUD ;;
    hud-map) DOCKS=minimap FRONT=1 DO=$HUD ;;
    hud-hover) FRONT=1 DO=$HUD DURING='sweep 300 700 400 6' ;;
  esac
  # Docks not named are hidden, whatever their first state.
  { echo "== $s $W"; TOP=8 $Q/run.sh $W $s $SECONDS_; } > $out 2>&1
  cat $out | cut -c1-420 | head -${LINES_:-22}
done
