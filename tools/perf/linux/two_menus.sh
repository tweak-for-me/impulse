#!/bin/bash
# two_menus.sh <exe label>: one menu closing while another opens elsewhere, every frame of it as a picture into $SP/two/<label>/.
. "$(dirname "$(readlink -f "$0")")/env.sh"
which=$1; out=$SP/two/$which; rm -rf $out; mkdir -p $out
press() { xdotool mousemove $1 $2 click 1; sleep $3; }
$T/stop.sh; python3 $T/prep.py plain
$T/start.sh $SP/Impulse-$which.exe $SP/runs/$which-two.txt --game 'C:\steam\steamapps\common\Game0\game.exe' &
sleep ${SETTLE:-14}
xdotool windowactivate $(xdotool search --name '^Impulse' | tail -1); sleep 0.5; press 543 214 1.2
ffmpeg -loglevel error -f x11grab -draw_mouse 0 -framerate 60 -video_size 1280x800 -i $DISPLAY+320,140 -t 1.6 -c:v libx264rgb -qp 0 -preset ultrafast -y $out/all.mkv &
rec=$!; sleep 0.5; press 1557 227 0.7; wait $rec; $T/stop.sh
ffmpeg -loglevel error -i $out/all.mkv -vf mpdecimate -vsync 0 $out/%03d.png
