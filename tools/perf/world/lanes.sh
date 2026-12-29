#!/bin/bash
# lanes.sh <build> <file with a check per line>: the checks on two displays, two at a time.
W=$(cd "$(dirname "$(readlink -f "$0")")" && pwd); b=$1; f=$2
one() { awk -v l=$1 'NF && NR % 2 == l % 2' $f | while read -r args; do LANE=$1 $W/check.sh $b $args </dev/null; done; }
one 1 & one 2 & wait
