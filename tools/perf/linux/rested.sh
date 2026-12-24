#!/bin/bash
# rested.sh rested|cut-menu|cut-dialog|cut-turn...: every animation of motion.sh ROUNDS times (2), then 8 s at rest: the
# clock's draws alone, and a heap that does not grow with the rounds; CLICKS are others to repeat. Or minimized in the middle of one, 4 s: no draw.
# Results as measure.sh's.
. "$(dirname "$(readlink -f "$0")")/env.sh"
export IMPULSE_AUDIT_REGIONS=${IMPULSE_AUDIT_REGIONS:-12} IMPULSE_AUDIT_CORNERS=${IMPULSE_AUDIT_CORNERS:-60} FRONT=1 SETTLE=${SETTLE:-12}
press() { xdotool mousemove $1 $2 click 1; sleep ${3:-0.55}; }
escape() { xdotool key --clearmodifiers Escape; sleep ${1:-0.45}; }
export -f press escape
all=${CLICKS:-'press 753 227; press 645 227; press 470 364; press 470 312; press 1557 227; escape; press 1437 165 0.7; press 560 442; press 560 484; escape; press 1438 730; press 1398 730; press 1415 779; press 1355 779'}
rounds=$(for i in $(seq ${ROUNDS:-2}); do echo -n "$all; "; done)
for name in "$@"; do
  for which in ${ONLY:-before after}; do
    echo "== $name $which"
    export IMPULSE_AUDIT_ENGINES=2 DO='xdotool windowactivate $(app); sleep 0.5'
    case $name in
      rested) DO="$DO; $rounds xdotool mousemove 330 940; sleep 1.5" $T/scenario.sh $which $name 8;;
      cut-menu) DO="$DO; press 1557 227 0.12; xdotool windowminimize \$(app)" $T/scenario.sh $which $name 4;;
      cut-dialog) DO="$DO; press 1437 165 0.12; xdotool windowminimize \$(app)" $T/scenario.sh $which $name 4;;
      cut-turn) DO="$DO; press 470 364 0.08; xdotool windowminimize \$(app)" $T/scenario.sh $which $name 4;;
    esac 2>/dev/null
  done | tee $SP/results/$name${TAG:+-$TAG}.txt
done
