#!/bin/bash
# two-screens.sh <build>: KWin's Wayland session with two screens, the stand-in game on the right one: do the cards still go into the game, and where is their window?
. "$(dirname "$(readlink -f "$0")")/env.sh"
W=$1; $Q/stop.sh; export OUTPUTS=2 WMDISPLAY=$(OUTPUTS=2 $Q/wl.sh kwin | tail -1); DISPLAY=$WMDISPLAY
xrandr --query 2>/dev/null | grep -E " connected|current"
look() { for w in $(xwininfo -root -tree | grep -E "Impulse|320x|AuditGame" | awk '{print $1}'); do echo "$(xwininfo -id $w | grep -E "Absolute|Width|Height|Map State|Override" | sed 's/.*: *//' | tr '\n' ' ') $(xdotool getwindowname $w)"; done; }
export -f look
export KEEP=1 FRONT=1 SETTLE=6 TOP=1 DOCKS=minimap STANDIN=1600x900
export DO='G=$(xdotool search --name "^AuditGame$" | tail -1); xdotool windowmove $G 2000 100; game; sleep 3; echo "== the game on the right screen: x y width height state unmanaged"; look'
$Q/run.sh $W two-screens 5 2>&1 | grep -vE "^  |^   |notif" | cut -c1-260
grep -hE "overlay|glance|atlas|another" $SP/runs/p-$W-two-screens.log | cut -c12-170 | tail -8
