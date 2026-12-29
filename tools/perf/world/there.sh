# there.sh: for walkrun's DO. PIN THERE on the ground, then that pin under the crosshair: edited, moved, saved, deleted.
sleep 5; said; tell look 3 beside bare; sleep 1.5
key ctrl+shift+x; sleep 1.5; shot 1ring; click 3; sleep 1.5; shot 2put; said
key ctrl+shift+e; sleep 1; shot 3edit; for i in 1 2 3 4 5 6 7 8 9 10; do xdotool key Right; sleep 0.1; done; xdotool key Prior; sleep 0.1; xdotool key Prior; sleep 0.6; shot 4moved; xdotool key Return; sleep 1.2; shot 5saved; said
key ctrl+shift+e; sleep 0.8; xdotool key Delete; sleep 0.8; shot 6sure; xdotool key Delete; sleep 1.2; shot 7gone; said
echo "game heard:"; grep -E '^(key|button|raw)' ${out%.txt}.game | sort | uniq -c
