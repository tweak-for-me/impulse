#!/bin/bash
# wm.sh <openbox|metacity|xfwm4|i3|mutter|kwin_x11>: that window manager on :99, the one that ran before ended. COMP=off: without its compositor.
. "$(dirname "$(readlink -f "$0")")/env.sh"
export XDG_RUNTIME_DIR=/tmp/xdg-wm; mkdir -p -m 700 $XDG_RUNTIME_DIR
for w in openbox metacity xfwm4 i3 i3bar mutter kwin_x11; do for p in $(pgrep -x $w); do kill $p; done; done; sleep 0.5
case $1 in
  metacity) [ "$COMP" = off ] && set -- metacity --no-composite --replace || set -- metacity --replace ;;
  i3) set -- i3 -c $Q/i3.conf ;;
  xfwm4) set -- dbus-run-session -- xfwm4 --replace --compositor=${COMP:-on} ;;
  mutter) set -- dbus-run-session -- mutter --x11 --replace ;;
  kwin_x11) [ "$COMP" = off ] && export KWIN_COMPOSE=N; set -- dbus-run-session -- kwin_x11 --replace ;;
  *) set -- "$1" --replace ;;
esac
setsid "$@" > $SP/runs/wm.log 2>&1 < /dev/null & sleep 2
xprop -root _NET_SUPPORTING_WM_CHECK | sed 's/.*# //' | xargs -I{} xprop -id {} _NET_WM_NAME
