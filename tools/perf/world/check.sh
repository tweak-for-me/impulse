#!/bin/bash
# check.sh <build> <check args...>: one of the demo's checks; LANE the display, LIMIT seconds, N lines of its answer.
. "$(dirname "$(readlink -f "$0")")/env.sh"; b=$1; shift; cd $R/$b || exit 1
f=$R/run/$b-$(echo "$*" | tr ' ' '-').txt; start=$(date +%s.%N)
timeout -k 3 ${LIMIT:-60} $W/pw.sh ${LANE:-1} ./demo.exe "$@" 2>&1 </dev/null | grep -v 'openvrpaths\|wineserver: using\|FreeType\|freetype\|TrueType\|or equal to' > $f
code=${PIPESTATUS[0]}; echo "== $b: $* -> exit $code in $(echo "$(date +%s.%N) - $start" | bc | cut -c1-5) s | $(tail -${N:-1} $f | cut -c1-${WIDE:-300})"
