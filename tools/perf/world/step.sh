#!/bin/bash
# step.sh <build> <run> <commands>: more of what walkrun.sh's DO can do, while KEEP=1 left both running.
. "$(dirname "$(readlink -f "$0")")/env.sh"
which=$1 name=$2; out=$SP/runs/w-$name.txt; shift 2
shot() { import -window root $SP/runs/w-$name-$1.png; }
key() { game; sleep 0.3; xdotool key "$@"; }
tell() { printf '%s\n' "$*" > $WINEPREFIX/drive_c/walk.txt; }
click() { game; xdotool mousemove 960 540; sleep 0.2; xdotool click $1; }
at() { xdotool windowactivate $(app); sleep 0.4; xdotool mousemove $1 $2; sleep 0.2; xdotool click ${3:-1}; sleep ${4:-0.8}; }
eval "$*"
