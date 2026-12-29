# For walkrun.sh's DO: the game ends and is started again, three times; the app's threads and memory in between. PLAY is clicked in the app's window.
count() { local p=$($T/pid.sh "Impulse-$which.exe"); echo "$1: threads $(ls /proc/$p/task | wc -l), $(cat /proc/$p/task/*/comm | sort | uniq -c | sort -rn | grep -E 'overlay|dxvk-cs' | awk '{print $1" "$2}' | tr '\n' ' ') files $(ls /proc/$p/fd | wc -l), rss $(awk '/VmRSS/{print int($2/1024)}' /proc/$p/status) MB, $(grep -av '^audit: ' $out | tail -2 | head -1 | grep -aoE 'live=[0-9.]+')"; }
play() { xdotool windowactivate $(app); sleep 0.6; xdotool mousemove 1315 228; sleep 0.2; xdotool click 1; }
sleep 4; count first; said > /dev/null
for round in ${ROUNDS:-1 2 3}; do
  g=$($T/pid.sh game.exe); kill $g 2> /dev/null; sleep 3; count "$round ended"; said 'overlay|camera|run|game'; shot ended$round
  (exec $Q/pw.sh 'C:\steam\steamapps\common\Game0\game.exe' walk 900) > ${out%.txt}.game$round 2>&1 &
  sleep 3; play; sleep 3; shot play$round; game; sleep 5; count "$round again"; said 'camera|canvas|run|refused'; shot again$round
done
