#!/bin/bash
# walkrun.sh <build> <name> <seconds>: Impulse beside the walking game under Proton, pins of the generated map in the game's own world. AXES=2: the trainer
# tells the height second. DLL the overlay's DLL, WALKER the game, DO what to do before the measuring (`game`, `shot <name>`, `key <xdotool keys>`, `click <button>`,
# `said` the app's own lines since the last call, `tell` what the game does now, see `told` in walk.rs), KEEP=1 leaves both running, SETTLE seconds before DO.
# WORLD: the pins' own settings, '{"radius": 400, "most": 100}' shows the most of them.
# DO='. $W/there.sh' puts a pin with PIN THERE, edits, moves, saves and deletes it; again.sh ends the game and starts it again; lostsoon.sh takes the camera away;
# tabs.sh turns the map's tabs, with OWN=1 for a map of the user's own.
. "$(dirname "$(readlink -f "$0")")/env.sh"
export R W; which=$1 name=$2 seconds=$3; export out=$SP/runs/w-$name.txt; at=$SP/pfx-app/$which; mkdir -p $at $SP/runs
$Q/stop.sh; cp -u $SP/Impulse-$which.exe $at/; cp ${DLL:-$SP/impulse_overlay.dll} $at/impulse_overlay.dll
cp ${WALKER:-$R/walk.exe} $WINEPREFIX/drive_c/steam/steamapps/common/Game0/game.exe
rm -f $out ${out%.txt}.log ${out%.txt}.game
python3 $Q/prep.py "${DOCKS-minimap}"
shot() { import -window root $SP/runs/w-$name-$1.png; }
key() { game; sleep 0.3; xdotool key "$@"; }
# What the game does now (walk.rs `told`), and a mouse button in it.
tell() { printf '%s\n' "$*" > $WINEPREFIX/drive_c/walk.txt; }
click() { game; xdotool mousemove 960 540; sleep 0.2; xdotool click $1; }
# The app's own lines since the last call.
said() { local all=${out%.txt}.log; tail -n +$((SAID + 1)) $all | grep -E "${1:-overlay|camera|world|pins}" | grep -vE "${NOT:-audit pins|bundled}" | cut -c12-260; SAID=$(wc -l < $all); }
tell
(exec $Q/pw.sh 'C:\steam\steamapps\common\Game0\game.exe' walk 900) > ${out%.txt}.game 2>&1 & sleep 3
export IMPULSE_AUDIT=1 IMPULSE_AUDIT_WALK=${AXES:-1} IMPULSE_AUDIT_OUT="Z:${out//\//\\}" RUST_BACKTRACE=1
export {ALL,HTTPS,HTTP}_PROXY=http://127.0.0.1:9 {all,https,http}_proxy=http://127.0.0.1:9
$Q/pw.sh $at/Impulse-$which.exe --launch 'store:steam:100000@c:\steam\steamapps\common\game0' > ${out%.txt}.log 2>&1 &
sleep ${SETTLE:-14}; game
[ -n "$DO" ] && eval "$DO"
sleep 1; P=$($T/pid.sh "Impulse-$which.exe")
last() { grep -v "^audit: " $out | tail -2 | head -1; }
a=$(last); python3 $T/threads.py $P $seconds 2>/dev/null | head -${TOP:-14}; b=$(last)
shot end
python3 $T/diff.py "$a" "$b"
[ -n "$KEEP" ] || $Q/stop.sh
