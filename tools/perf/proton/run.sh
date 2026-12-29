#!/bin/bash
# run.sh <build> <name> <seconds>: the stand-in game draws, Impulse finds it and its overlay goes in; what DO opens is measured.
# Env as scenario.sh's; DOCKS the panes shown, API the game's, DLL another overlay DLL.
. "$(dirname "$(readlink -f "$0")")/env.sh"
which=$1 name=$2 seconds=$3; out=$SP/runs/p-$which-$name.txt; at=$SP/pfx-app/$which
$Q/stop.sh; mkdir -p $at $SP/runs; cp -u $SP/Impulse-$which.exe $at/; cp ${DLL:-$SP/impulse_overlay.dll} $at/impulse_overlay.dll
python3 $Q/prep.py "${DOCKS-minimap}"
STANDIN=${STANDIN:-1600x900} $Q/pw.sh 'C:\steam\steamapps\common\Game0\game.exe' game ${API:-d3d11} 900 fixed > ${out%.txt}.game 2>&1 & sleep 3
export IMPULSE_AUDIT=1 IMPULSE_AUDIT_OUT="Z:${out//\//\\}" RUST_BACKTRACE=1
export {ALL,HTTPS,HTTP}_PROXY=http://127.0.0.1:9 {all,https,http}_proxy=http://127.0.0.1:9
$Q/pw.sh $at/Impulse-$which.exe --launch 'store:steam:100000@c:\steam\steamapps\common\game0' > ${out%.txt}.log 2>&1 &
sleep ${SETTLE:-14}
[ -n "$DO" ] && eval "$DO"
[ -z "$FRONT" ] && game; sleep 2
P=$($T/pid.sh "Impulse-$which.exe")
[ -n "$DURING" ] && { (eval "$DURING") & during=$!; }
last() { grep -v "^audit: " $out | tail -2 | head -1; }
a=$(last); python3 $T/threads.py $P $seconds 2>/dev/null | head -${TOP:-14}; b=$(last)
import -window root $SP/runs/p-$which-$name.png
python3 $T/diff.py "$a" "$b"
[ -n "$during" ] && kill $during 2>/dev/null
[ -n "$KEEP" ] || $Q/stop.sh
