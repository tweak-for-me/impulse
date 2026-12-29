#!/bin/bash
# sheet.sh <run> <crop WxH> <columns> <shots...>: the shots' middles in one picture, runs/<run>.png
. "$(dirname "$(readlink -f "$0")")/env.sh"; run=$1 crop=$2 columns=$3; shift 3; cd $SP/runs; list=()
for f in "$@"; do convert w-$run-$f.png -gravity center -crop $crop+0+0 +repage -gravity NorthWest -fill yellow -pointsize 22 -annotate +6+4 "$f" /tmp/sheet-$f.png; list+=(/tmp/sheet-$f.png); done
montage "${list[@]}" -tile ${columns}x -geometry +3+3 $SP/runs/$run.png; rm -f "${list[@]}"; identify $SP/runs/$run.png
