#!/bin/bash
# Ends the runs these scripts started: Impulse-before/after and the stand-in game, by pid.
for p in $(pgrep -f 'Impulse-(before|after)[a-z0-9-]*\.exe') $(pgrep -f 'Game0.game\.exe'); do
  case "$(ps -o comm= -p $p)" in *.sh|bash|'') ;; *) kill $p 2>/dev/null;; esac
done
sleep 1
