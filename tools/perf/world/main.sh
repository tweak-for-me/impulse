# main: Impulse's own window, the one of 1280x800. ours: brings it to the front (Wine under openbox takes the focus by _NET_ACTIVE_WINDOW only once).
main() { for w in $(xdotool search --name '^Impulse' 2>/dev/null); do xdotool getwindowgeometry $w | grep -q '1280x800' && echo $w && return; done; }
ours() { xdotool windowfocus $(main); sleep 0.3; xdotool windowraise $(main); sleep 0.4; }
tab() { ours; xdotool mousemove $1 202; sleep 0.2; xdotool click 1; sleep ${2:-0.6}; }
