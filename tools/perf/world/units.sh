#!/bin/bash
# units.sh <build> [filter]: every unit test executable `build.sh ... tests` made, side by side; a line each, and what failed.
. "$(dirname "$(readlink -f "$0")")/env.sh"; out=$R/run/units-$1; mkdir -p $out; rm -f $out/*.txt
while read -r t; do
  n=$(basename $t .exe); (cd $(dirname $t); timeout ${LIMIT:-80} $W/pw.sh ${LANE:-1} ./$(basename $t) $2 >$out/$n.txt 2>&1 </dev/null; echo "exit $?" >>$out/$n.txt) &
done < <(grep -o "$TARGET[^)]*\.exe" $R/tests-$1.txt); wait
for f in $out/*.txt; do echo "$(basename $f .txt | cut -d- -f1): $(grep -a 'test result' $f | cut -c1-110) $(tail -1 $f)"; grep -a 'FAILED$\|panicked' $f | cut -c1-220; done
