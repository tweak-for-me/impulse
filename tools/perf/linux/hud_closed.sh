# Sourced by a scenario's DO: the overlay opened over the game and closed again, by its hotkey.
game; sleep 3; echo "before the overlay: $(tail -1 $out | grep -oE 'live=[0-9.]+')"
xdotool key --clearmodifiers ctrl+shift+o; sleep 5; echo "open: $(tail -1 $out | grep -oE 'live=[0-9.]+')"
xdotool key --clearmodifiers ctrl+shift+o; sleep 5; echo "closed: $(tail -1 $out | grep -oE 'live=[0-9.]+')"
import -window root $SP/runs/$which-hud-closed.png
