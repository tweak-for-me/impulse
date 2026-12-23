#!/bin/bash
# rows.sh <exe label>: every control in the mods' rows used once on a build, in the list, in the table and in the overlay, a picture of
# each step into $SP/walk/rows-<label>/.
. "$(dirname "$(readlink -f "$0")")/env.sh"
which=$1; W=$SP/walk/rows-$which; rm -rf $W; mkdir -p $W; . $T/step.sh
export IMPULSE_KNOBS=${IMPULSE_KNOBS-'{"extends":"hud"}'} IMPULSE_AUDIT_KINDS=1 IMPULSE_AUDIT_REGIONS=12 IMPULSE_AUDIT_CORNERS=60
$T/stop.sh; rm -f $WINEPREFIX/drive_c/users/*/AppData/Local/Impulse/bindings.json
KEEP=1 FRONT=1 SETTLE=16 DO='xdotool windowactivate $(app)' $T/scenario.sh $which rows 1 > /dev/null 2>&1
wheel() { for _ in $(seq $2); do xdotool click $1; sleep 0.1; done; sleep 1.2; }
typed() { xdotool type --delay 80 "$1"; sleep 0.6; }
over 1000 850; wheel 5 10; shot 01-mods
over 900 300; shot 02-hover; over 795 300 1.4; shot 03-tip; over 900 520 0.6
at 1544 300; at 1544 300; at 1544 300; shot 04-plus; at 1426 300; shot 05-minus
at 1485 300; key ctrl+a 0.2; typed 55; shot 06-typing; key Return; shot 07-entered
at 1485 608; key ctrl+a 0.2; typed 7; over 900 740; over 900 388; typed 8; shot 08-typing-while-moving; key Escape; shot 09-escaped
xdotool mousemove 1420 344 mousedown 1; sleep 0.3; for x in 1430 1440 1450 1460; do xdotool mousemove $x 344; sleep 0.1; done; sleep 0.5; shot 10-dragging
xdotool mousemove 1470 500; sleep 0.5; shot 11-dragging-outside; xdotool mouseup 1; sleep 0.8; shot 12-dropped
at 1528 344; key ctrl+a 0.2; typed 90; key Return; shot 13-slider-typed
xdotool mousemove 1514 388 mousedown 1; sleep 0.5; shot 14-execute-down; xdotool mouseup 1; sleep 0.8; shot 15-executed
at 1358 388; shot 16-press-keys; key ctrl+F7; over 900 300; shot 17-keys-set
at 1358 388 3; shot 18-keys-menu; key Escape
at 1361 432; shot 19-pair; key Escape; key Escape
at 1503 432; shot 20-menu; over 1503 500; shot 21-menu-hover; at 1503 500; over 900 300; shot 22-picked
at 1433 476; key ctrl+a 0.2; typed abc; shot 23-text; at 1528 476; over 900 300; shot 24-sent
at 809 564; over 900 300; shot 25-unfolded; at 1537 608; over 900 300; shot 26-child-on; at 1537 564; over 900 300; shot 27-parent-on
at 809 564; over 900 300; shot 28-folded
over 900 872; at 1320 872; over 900 300; shot 29-pinned; over 900 600; wheel 4 14; shot 30-top; wheel 5 10; shot 31-back
for i in 32 33 34; do wheel 5 3; shot $i-down; done; for i in 35 36; do wheel 4 3; shot $i-up; done
wheel 4 20; at 875 779; typed 'cheat 3'; shot 40-filter; over 1000 850; shot 41-filter-hover; at 875 779; key ctrl+a 0.2; key BackSpace; key Escape; shot 42-unfiltered
wheel 5 10; at 900 564; for i in 1 2 3 4 5 6; do key Tab 0.3; done; shot 43-tabs; key space; shot 44-space; for i in 1 2 3; do key shift+Tab 0.3; done; shot 45-back-tabs; key Escape
over 900 600; wheel 4 20; at 1552 779; shot 50-list-menu; at 1368 663; shot 51-table
over 1000 850; wheel 5 10; shot 52-table-mods; over 900 489; shot 53-table-hover; at 1554 489; at 1554 489; shot 54-table-plus
at 1510 489; key ctrl+a 0.2; typed 12; shot 55-table-typing; key Return
xdotool mousemove 1440 520 mousedown 1; sleep 0.3; for x in 1450 1460 1470; do xdotool mousemove $x 520; sleep 0.1; done; sleep 0.5; shot 56-table-dragging; xdotool mouseup 1; sleep 0.8
at 1520 365; shot 57-table-menu; over 1520 460; shot 58-table-menu-hover; key Escape; at 1551 675; over 900 427; shot 59-table-on
at 633 458; over 900 303; shot 60-table-unfolded; at 633 458; over 900 303; shot 61-table-folded; at 612 860; over 900 303; shot 62-table-section
over 900 600; wheel 5 4; shot 63-table-down; wheel 4 2; shot 64-table-up
$T/stop.sh
PREP=pane IMPULSE_AUDIT_WINDOWS=1 KEEP=1 FRONT=1 SETTLE=16 DO='. $T/hud.sh' $T/scenario.sh $which rowshud 1 > /dev/null 2>&1
over 300 568 1; shot 70-hud; over 300 700; shot 71-hud-hover; at 562 656; at 562 656; shot 72-hud-plus
at 502 656; key ctrl+a 0.2; typed 12; over 300 744; over 300 568; shot 73-hud-typing; key Return; shot 74-hud-entered
at 520 480; shot 75-hud-menu; over 520 550; shot 76-hud-menu-hover; at 520 550; over 300 568; shot 77-hud-picked
at 231 612; over 300 568; shot 78-hud-unfolded; at 231 612; over 300 568; shot 79-hud-folded
at 555 920; over 300 568; shot 80-hud-on; over 300 920; at 357 920; over 300 568; shot 81-hud-pinned
xdotool mousemove 440 700 mousedown 1; sleep 0.3; for x in 450 460 470 480; do xdotool mousemove $x 700; sleep 0.1; done; sleep 0.5; shot 82-hud-dragging; xdotool mouseup 1; sleep 0.8; shot 83-hud-dropped
at 383 744; shot 84-hud-press-keys; key ctrl+F8; over 300 568; shot 85-hud-keys
over 300 700; wheel 5 3; shot 86-hud-down; wheel 4 2; shot 87-hud-up
$T/stop.sh; ls $W | wc -l
