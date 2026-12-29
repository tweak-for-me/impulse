# Sourced: `shot <name>` saves the screen, `at x y [button]` clicks there, `over x y` moves there. Pictures go to $W.
app() { xdotool search --name '^Impulse' 2>/dev/null | tail -1; }
shot() { import -window root $W/$1.png; }
over() { xdotool mousemove $1 $2; sleep ${3:-0.4}; }
at() { xdotool mousemove $1 $2; sleep 0.25; xdotool click ${3:-1}; sleep ${4:-0.9}; }
key() { xdotool key --clearmodifiers $1; sleep ${2:-0.7}; }
