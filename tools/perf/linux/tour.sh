#!/bin/bash
# tour.sh <exe label>: both tours step by step, the app's also from the end of the mods, a picture of each into $SP/walk/tour-<label>/.
. "$(dirname "$(readlink -f "$0")")/env.sh"
which=$1; W=$SP/walk/tour-$which; rm -rf $W; mkdir -p $W; . $T/step.sh
export IMPULSE_KNOBS=${IMPULSE_KNOBS-'{"extends":"hud"}'} IMPULSE_AUDIT_REGIONS=12 IMPULSE_AUDIT_CORNERS=60 IMPULSE_AUDIT_SPEED=0
$T/stop.sh; rm -rf $WINEPREFIX/drive_c/users/*/AppData/Local/Impulse/{map-data,bindings.json}
KEEP=1 FRONT=1 SETTLE=16 DO='xdotool windowactivate $(app)' $T/scenario.sh $which tour 1 > /dev/null
steps() { for i in $(seq $2); do shot $1-$i; key Return 1.6; done; shot $1-after; }
at 1389 165 1 1.2; at 1187 365 1 1.8; steps 1-app 8
over 1000 850; for i in $(seq 40); do xdotool click 5; sleep 0.05; done; sleep 1.5; shot 2-scrolled
at 1389 165 1 1.2; at 1187 365 1 1.8; steps 2-app 8
at 925 580 1 4; at 1529 870 1 1.2; shot 3-more; at 1209 868 1 1.8; steps 3-map 7
$T/stop.sh; ls $W | wc -l
