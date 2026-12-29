#!/bin/bash
# walk.sh <exe label>: the same clicks through the app's states on a build, a picture of each into $SP/walk/<label>/.
. "$(dirname "$(readlink -f "$0")")/env.sh"
which=$1; W=$SP/walk/$which; rm -rf $W; mkdir -p $W; . $T/step.sh
export IMPULSE_KNOBS=${IMPULSE_KNOBS-'{"extends":"hud"}'} IMPULSE_AUDIT_REGIONS=12 IMPULSE_AUDIT_CORNERS=60
# What an earlier walk marked on the map, or a hotkey it saved, would show in this one.
$T/stop.sh; rm -rf $WINEPREFIX/drive_c/users/*/AppData/Local/Impulse/{map-data,bindings.json}
KEEP=1 FRONT=1 SETTLE=16 DO='xdotool windowactivate $(app)' $T/scenario.sh $which walk 1 > /dev/null
over 1000 420; shot 01-page
at 440 346 3; shot 02-row-menu; at 547 440; over 1000 420; shot 03-favorite
at 543 214; over 385 255 0.8; shot 04-games-menu; key Escape; key Escape
at 1557 227; over 1340 303 0.8; shot 05-page-menu; key Escape; key Escape
at 1552 779; over 1380 562 0.8; shot 06-list-menu; key Escape; key Escape
at 1377 886 3; shot 07-cap-menu; key Escape
at 1377 886; shot 08-press-keys; key Escape; key Escape
at 1537 886; over 1000 420; shot 09-mod-on
at 875 779; xdotool type --delay 60 'cheat 1'; sleep 1; shot 10-mod-search; key ctrl+a 0.2; key BackSpace; key Escape
over 1000 850; for i in 1 2 3 4 5 6 7 8 9 10; do xdotool click 5; sleep 0.1; done; sleep 1.5; shot 11-mods
for i in $(seq 25); do xdotool click 4; sleep 0.05; done; sleep 1.5
key ctrl+k 1; xdotool type --delay 60 'map'; sleep 1.2; shot 12-search; key Escape; key Escape
at 1341 165; shot 13-phone; key Escape; at 1389 165; shot 14-help; key Escape
at 1437 165
i=20; for y in 358 400 442 484 526 568 610 652 694 736; do at 560 $y 1 1.2; over 1100 900 0.3; shot $i-settings; i=$((i + 1)); done; key Escape
at 1300 925; shot 31-log; key Escape
at 362 888; shot 32-add; key Escape; key Escape
at 925 580 1 4; shot 40-map; at 470 472 3; shot 41-category; key Escape; at 430 509 3; shot 42-group; key Escape
at 1529 870; shot 43-more; key Escape; at 1529 836; shot 44-layers; key Escape; at 750 300 3; shot 45-spot; key Escape
at 524 364; shot 46-places; at 470 492 3; at 520 510; shot 47-found; at 470 522 3; at 520 611; shot 48-hidden
at 470 552 1 1.5; shot 49-card; key Escape; key Escape; key Escape; over 1000 420; shot 50-back
tail -c 300 $SP/runs/$which-walk.txt > /dev/null; $T/stop.sh; ls $W | wc -l
