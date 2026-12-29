#!/bin/bash
# scenario.sh <before|after> <name> <seconds>: Impulse starts the stand-in game (or finds it, IMPULSE_AUDIT_WINDOWS=1) and
# attaches. Env: PREP plain|pane, SETTLE seconds before DO, DO shell to run then, FRONT=1 leaves the game behind, DURING shell that runs while it counts,
# TOP lines of threads, KEEP=1 leaves it running, IMPULSE_AUDIT_* the source's sizes.
. "$(dirname "$(readlink -f "$0")")/env.sh"
which=$1 name=$2 seconds=$3; out=$SP/runs/$which-$name.txt
game() { xdotool search --name '^AuditGame$' windowactivate 2>/dev/null; }
app() { xdotool search --name '^Impulse' 2>/dev/null | tail -1; }
$T/stop.sh; python3 $T/prep.py ${PREP:-plain}
if [ -n "$IMPULSE_AUDIT_WINDOWS" ]; then
  wine 'C:\steam\steamapps\common\Game0\game.exe' > /dev/null 2>&1 & sleep 2
  $T/start.sh $SP/Impulse-$which.exe $out --launch 'store:steam:100000@c:\steam\steamapps\common\game0' &
else
  $T/start.sh $SP/Impulse-$which.exe $out --game 'C:\steam\steamapps\common\Game0\game.exe' &
fi
sleep ${SETTLE:-12}
[ -n "$DO" ] && eval "$DO"
[ -z "$FRONT" ] && game; sleep 3
P=$($T/pid.sh Impulse-$which.exe)
[ -n "$DURING" ] && { (eval "$DURING") & during=$!; }
# The last line may still be on its way.
last() { grep -v "^audit: " $out | tail -2 | head -1; }
a=$(last); python3 $T/threads.py $P $seconds 2>/dev/null | head -${TOP:-4}; b=$(last)
import -window root $SP/runs/$which-$name.png
python3 $T/diff.py "$a" "$b"
[ -n "$during" ] && kill $during 2>/dev/null
[ -n "$KEEP" ] || $T/stop.sh
