#!/bin/bash
# The Linux pid of the running Impulse (the process with its threads), by executable name.
pgrep -f "$1" | while read p; do [ "$(ls /proc/$p/task 2>/dev/null | wc -l)" -gt 8 ] && echo $p; done | head -1
