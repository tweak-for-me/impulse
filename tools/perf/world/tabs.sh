# tabs.sh: for walkrun's DO. The map's tab changed during a run, slowly and quickly: whose pins the game shows.
. $W/main.sh; tell look 3 beside bare; ours; xdotool mousemove 1240 460; sleep 0.2; xdotool click 1; sleep 2; shot 1valley
tab 667 1; game; sleep 0.7; shot 2cave
tab 530 0.4; game; sleep 0.5; shot 3back; sleep 1; shot 4back2
for i in 1 2 3; do tab 667 0.05; xdotool mousemove 530 202; xdotool click 1; sleep 0.05; done; game; sleep 0.5; shot 5quick; sleep 1; shot 6quick2
