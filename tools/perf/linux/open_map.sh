# Sourced by a scenario's DO: the main window in front, its map opened by the panel on the page.
xdotool windowactivate --sync $(app); sleep 1; xdotool mousemove 925 580; sleep 0.3; xdotool mouseup 1 click 1; sleep 4
import -window root $SP/runs/$which-map-open.png
