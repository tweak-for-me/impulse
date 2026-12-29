#!/bin/bash
# Ends the runs these scripts started: every Impulse-<name>.exe and the stand-in game, by pid.
for p in $(pgrep -f 'Impulse-[a-z][a-z0-9-]*\.exe') $(pgrep -f 'Game0.game\.exe'); do
  case "$(ps -o comm= -p $p)" in *.sh|bash|'') ;; *) kill $p 2>/dev/null;; esac
done
sleep 1
