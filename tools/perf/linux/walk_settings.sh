#!/bin/bash
# walk_settings.sh <exe label> [late]: the settings by hand - menus, folds, looks, search, a dialog over them, a resize - a picture
# of each state at rest into $SP/walk/settings-<label>/, for walkdiff.py;
# `late` takes only the second half.
. "$(dirname "$(readlink -f "$0")")/env.sh"
which=$1; W=$SP/walk/settings-$which; [ -n "$2" ] || rm -rf $W; mkdir -p $W; . $T/step.sh
export IMPULSE_KNOBS=${IMPULSE_KNOBS-'{"extends":"hud"}'}
$T/stop.sh; rm -rf $WINEPREFIX/drive_c/users/*/AppData/Local/Impulse/{map-data,bindings.json}
KEEP=1 FRONT=1 SETTLE=14 DO='xdotool windowactivate $(app)' $T/scenario.sh $which walk 1 > /dev/null
rail() { at 560 $((358 + 42 * $1)) 1 0.8; }
if [ -z "$2" ]; then
at 1437 165 1 1; shot 01-open; over 1000 485; shot 02-hover
at 1359 835; shot 03-menu; key Escape; at 1411 544 1 1.1; shot 04-light; at 1364 544 1 1.1; shot 05-dark
at 1236 641; shot 06-cyan; at 1363 641; at 1069 690; shot 07-fold
over 1000 800; for i in 1 2 3 4 5 6; do xdotool click 5; sleep 0.05; done; sleep 1.2; shot 08-scrolled
rail 3; at 1378 320; shot 09-keys-off; at 1419 320; at 1390 533; shot 10-press-a-key; key Escape
rail 4; at 1419 493; shot 11-sound; at 1378 493; rail 5; at 1338 322; shot 12-language; key Escape
at 1378 413; shot 13-tray-off; at 1419 413; at 1319 586; xdotool type --delay 40 'a::b'; key Return; shot 14-proxy; key ctrl+a 0.2; key BackSpace; key Return
else at 1437 165 1 1; fi
rail 6; at 1132 670; shot 15-limit; at 1235 670; rail 3; at 1339 437; shot 16-ask; key Escape; shot 17-back
rail 9; at 847 668; shot 18-channel; at 778 668
at 556 312; xdotool type --delay 40 'minimap'; sleep 0.8; shot 19-search; key Return 2.2; shot 20-found
at 556 312; key ctrl+a 0.2; key BackSpace; key Tab; key Tab; shot 21-tab
rail 0; at 1359 835; at 1450 257; shot 22-closed; at 1437 165 1 1; shot 23-again
xdotool windowsize $(app) 1100 700; sleep 1.2; shot 24-small; xdotool windowsize $(app) 1280 800; sleep 1.2; shot 25-large; key Escape; shot 26-page
$T/stop.sh; ls $W | wc -l
