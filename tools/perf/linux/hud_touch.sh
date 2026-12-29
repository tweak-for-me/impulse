# Sourced by a scenario's DO: the overlay open; the wheel over the minimap, then over the map, a shot after each.
shot() { sleep 2; import -window root $SP/runs/$which-touch-$1.png; }
game; sleep 2; xdotool key --clearmodifiers ctrl+shift+o; sleep 6; xdotool mousemove 184 300; shot 0
for i in 1 2 3; do xdotool click 4; sleep 0.2; done; shot mini
xdotool mousemove 1240 600; for i in 1 2 3 4; do xdotool click 4; sleep 0.2; done; shot map
xdotool mousedown 1; xdotool mousemove 1140 520; sleep 0.2; xdotool mousemove 1100 480; sleep 0.2; xdotool mouseup 1; shot pan
xdotool mousemove 430 500; for i in 1 2 3; do xdotool click 5; sleep 0.2; done; shot mods
