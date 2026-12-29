#!/bin/bash
# line.sh <build> <size of the game> <wm...>: life.sh in one line per window manager: after each step whose focus it is, and whether the overlay is open.
. "$(dirname "$(readlink -f "$0")")/env.sh"
b=$1 size=$2; shift 2
for w; do echo "$b $size $w: $(STANDIN=$size timeout 50 $Q/life.sh $b $w | grep -E "^(opened|clicked|closed|again|asked):" | sed -E 's/^([a-z]+): active=(\S*) focus=(\S*) game=.*log: ?(\S*)$/\1 \2\/\3 \4;/; s/AuditGame/game/g' | tr '\n' ' ')"; done
