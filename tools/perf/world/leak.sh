#!/bin/bash
# leak.sh <build> <mode> <seconds> <left out...>: how the working set of the stand-in game grows in one long world, with `stress.patch` in the build; two runs at
# a time. Left out: a comma list of aims, marks, picks, changes, updates.
. "$(dirname "$(readlink -f "$0")")/env.sh"; b=$1 mode=$2 secs=$3; shift 3; cd $R/$b || exit 1
lane=0; for w in "$@"; do lane=$((lane % 2 + 1)); ( export WITHOUT=$w TURN=$((secs * 1000)); f=$R/run/leak-$b-$mode-$w.txt
  timeout -k 3 $((secs + 40)) $W/pw.sh $lane ./demo.exe stress $mode $secs 2>&1 </dev/null | tr -d '\r' > $f
  grep 'working set' $f | awk -v w="$w" -v m=$mode '{t[NR]=$1; v[NR]=$8} END {a=4; if (NR>a) printf "%s without %s: %.1f MB at %d s, %.1f at %d s: %.1f KB/s\n", m, w, v[a], t[a], v[NR], t[NR], (v[NR]-v[a])*1000/(t[NR]-t[a])}'
  tail -1 $f | cut -c1-200 ) & [ $lane = 2 ] && wait; done; wait
