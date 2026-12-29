#!/bin/bash
# kde.sh <build> <wm> <name>: the overlay open in the stand-in game: is the compositor on, what does the screen show, and which windows stand where?
. "$(dirname "$(readlink -f "$0")")/env.sh"
W=$1 wm=$2; $Q/stop.sh; $Q/wm.sh $wm
export STANDIN=${STANDIN:-1920x1080} KEEP=1 FRONT=1 SETTLE=8 TOP=1 DOCKS=${DOCKS-minimap} OUT=$SP/runs/kde-$3
tell() { G=$(xdotool search --name '^AuditGame$' | tail -1); echo "compositor selection owner: $(xprop -root _NET_SUPPORTING_WM_CHECK >/dev/null; python3 - <<'PY'
import ctypes
x=ctypes.CDLL('libX11.so.6'); x.XOpenDisplay.restype=ctypes.c_void_p; d=x.XOpenDisplay(None)
x.XInternAtom.argtypes=[ctypes.c_void_p,ctypes.c_char_p,ctypes.c_int]; x.XGetSelectionOwner.argtypes=[ctypes.c_void_p,ctypes.c_ulong]
print(hex(x.XGetSelectionOwner(d,x.XInternAtom(d,b'_NET_WM_CM_S0',0))))
PY
)"; echo "game: $(xprop -id $G _NET_WM_BYPASS_COMPOSITOR _NET_WM_STATE | tr '\n' ' ')"
python3 $Q/windows.py; }
export -f tell
export DO='game; sleep 2; echo "== cards only, top first"; tell; import -window root $OUT-cards.png; xdotool key --clearmodifiers ctrl+shift+o; sleep 2; echo "== overlay open, top first"; tell; import -window root $OUT-open.png'
$Q/run.sh $W kde-$3 1 2>&1 | grep -v "^threads\|^over\|views\|draws\|notif\|^a draw\|^   *[0-9]"
grep -hE "overlay: (opens|closes)" $SP/runs/p-$W-kde-$3.log | cut -c12-90
