#!/bin/bash
# motion.sh <scenario>...: the animations, one after another for 8 s, on both builds; results as measure.sh's.
. "$(dirname "$(readlink -f "$0")")/env.sh"
export IMPULSE_AUDIT_REGIONS=${IMPULSE_AUDIT_REGIONS:-12} IMPULSE_AUDIT_CORNERS=${IMPULSE_AUDIT_CORNERS:-60} FRONT=1 SETTLE=${SETTLE:-12}
press() { xdotool mousemove $1 $2 click 1; sleep ${3:-0.55}; }
escape() { xdotool key --clearmodifiers Escape; sleep ${1:-0.45}; }
export -f press escape
run() { $T/scenario.sh $which $name ${SECONDS_OF:-8}; }
for name in "$@"; do
  for which in ${ONLY:-before after}; do
    echo "== $name $which"
    export DO='xdotool windowactivate $(app); sleep 0.5'
    case $name in
      # A game's trainers and its tables, one page after the other sideways.
      engines) IMPULSE_AUDIT_ENGINES=2 DURING='while true; do press 753 227; press 645 227; done' run;;
      # Two games of the list, a step up and down.
      games) DURING='while true; do press 470 364; press 470 312; done' run;;
      # The settings' pages; the same with each one left a second: what a page costs at rest.
      settings) DO="$DO; press 1437 165 1.2" DURING='while true; do for y in 358 400 442 484 526 568 610 652; do press 560 $y; done; done' run;;
      # The page's menu, out of its button and back.
      menu) DURING='while true; do press 1557 227; escape; done' run;;
      # The settings' dialog, out of its button and back.
      dialog) DURING='while true; do press 1437 165 0.6; escape; done' run;;
      # A two-way switch of the mods' head.
      switch) DURING='while true; do press 1438 730; press 1398 730; done' run;;
      # The filter of the mods: a mark over three items, the list with it.
      filter) DURING='while true; do press 1415 779; press 1355 779; done' run;;
    esac 2>/dev/null
  done | tee $SP/results/$name${TAG:+-$TAG}.txt
done
