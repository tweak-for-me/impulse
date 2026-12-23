#!/bin/bash
# reads.sh <exe label> [phone]: how often a table's values are read in front, under the game, on a hotkey and with a phone connected.
. "$(dirname "$(readlink -f "$0")")/env.sh"
which=$1; out=$SP/runs/$which-reads.txt; export AUDIT_REMOTE=10.77.0.1 IMPULSE_AUDIT_READS=${READS:-1}
game() { xdotool search --name '^AuditGame$' windowactivate 2>/dev/null; }
app() { xdotool search --name '^Impulse' 2>/dev/null | tail -1; }
reads() { tail -1 $out | grep -oP ' reads=\K\d+'; }
step() { local a=$(reads) d=$(tail -1 $out | grep -oP ' draws=\K\d+'); sleep $2; echo "$1: $(( $(reads) - a )) reads, $(( $(tail -1 $out | grep -oP ' draws=\K\d+') - d )) draws in $2 s"; }
$T/stop.sh; python3 $T/prep.py plain; echo "== $which"
$T/start.sh $SP/Impulse-$which.exe $out --game 'C:\steam\steamapps\common\Game0\game.exe' &
sleep 13; xdotool windowmove $(app) 100 50; xdotool windowactivate $(app); sleep 2; import -window $(app) $SP/runs/$which-reads-front.png
step "in front" 4
game; sleep 2; step "under the game" 5
a=$(reads); xdotool key F7; xdotool key F7; sleep 1; xdotool key F6; sleep 1.2; echo "F7 F7 F6: $(( $(reads) - a )) reads; $(grep -a -o 'audit: set key1.*' ${out%.txt}.log | tr -d '\r' | tr '\n' ' ')"
if [ -n "$2" ]; then
  invite=$(grep -a -oP 'audit: invite \K\S+' ${out%.txt}.log | tail -1 | tr -d '\r')
  node $T/phone.js "$invite" 5 $SP/runs/$which-phone.png & sleep 4.5; step "a phone connected" 4; wait $!; sleep 1.5; step "the phone gone" 4
fi
xdotool windowactivate $(app); sleep 0.15; import -window $(app) $SP/runs/$which-reads-back.png; step "in front again" 3
$T/stop.sh
