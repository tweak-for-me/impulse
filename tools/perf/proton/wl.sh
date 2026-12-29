#!/bin/bash
# wl.sh <kwin|mutter>: a Wayland session without a screen (1920x1080) with its Xwayland; prints the X display to run against.
. "$(dirname "$(readlink -f "$0")")/env.sh"
export XDG_RUNTIME_DIR=/tmp/xdg-wl; mkdir -p -m 700 $XDG_RUNTIME_DIR; unset DISPLAY WAYLAND_DISPLAY; export XWAYLAND_NO_GLAMOR=1 KWIN_COMPOSE=Q LIBGL_ALWAYS_SOFTWARE=1
for p in $(pgrep -x kwin_wayland) $(pgrep -f 'mutter --headless'); do kill $p; done; sleep 0.7
case $1 in
  kwin) set -- ${KWIN:-$SP/kwin_wayland} --virtual --width 1920 --height 1080 --output-count ${OUTPUTS:-1} --xwayland --no-lockscreen --no-global-shortcuts ;;
  mutter) set -- mutter --headless --virtual-monitor 1920x1080 --wayland ;;
esac
before=$(ls /tmp/.X11-unix | sort)
setsid dbus-run-session -- "$@" > $SP/runs/wl.log 2>&1 < /dev/null &
for i in $(seq 1 40); do now=$(ls /tmp/.X11-unix | sort); new=$(comm -13 <(echo "$before") <(echo "$now") | head -1); [ -n "$new" ] && break; sleep 0.25; done
sleep 1; echo ":${new#X}"
