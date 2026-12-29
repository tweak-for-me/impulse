#!/bin/bash
# life.sh <build> <wm>: the overlay opened, clicked in, closed and opened again over a fullscreen game, slowly pressed: does the game keep the focus and its fullscreen all along?
. "$(dirname "$(readlink -f "$0")")/env.sh"
W=$1 wm=$2; $Q/stop.sh; case $wm in wl-*) export WMDISPLAY=$($Q/wl.sh ${wm#wl-} | tail -1); DISPLAY=$WMDISPLAY; A=$(ls -t /tmp/xdg-wl/.mutter-Xwaylandauth.* 2>/dev/null | head -1); [ "$wm" = wl-mutter ] && export XAUTHORITY=$A ;; *) $Q/wm.sh $wm ;; esac; export L=$SP/runs/p-$W-life-$wm.log
press() { xdotool keydown ctrl keydown shift; sleep 0.04; xdotool keydown o; sleep 0.06; xdotool keyup o; sleep 0.03; xdotool keyup shift keyup ctrl; sleep 1.5; }
tell() { G=$(xdotool search --name '^AuditGame$' | tail -1); echo "$1: active=$(xdotool getactivewindow getwindowname 2>/dev/null) focus=$(xdotool getwindowfocus getwindowname 2>/dev/null) game=$(xprop -id $G _NET_WM_STATE | sed 's/.*= *//; s/_NET_WM_STATE_//g') $(xwininfo -id $G | awk '/Width|Height/{printf "%s ", $NF}') Impulse: $(python3 $Q/windows.py | grep '"Impulse"' | sed 's/|  *0x[0-9a-f]* "Impulse" //') log: $(grep -hE "overlay: (opens|closes)" $L | tail -1 | grep -oE "opens|closes")"; }
export -f press tell; export KEEP=1 FRONT=1 SETTLE=8 TOP=1 DOCKS=minimap STANDIN=${STANDIN:-1920x1080}
export DO='game; sleep 1; tell before; press; tell opened; xdotool mousemove 548 446 click 1; sleep 0.7; tell clicked; press; tell closed; press; tell again; press; tell closed; W=$(xdotool search --name "^Impulse$" | tail -1); xdotool windowactivate $W; sleep 1; tell asked'
$Q/run.sh $W life-$wm 1 2>&1 | grep -E "^(before|opened|clicked|closed|again|asked):"
