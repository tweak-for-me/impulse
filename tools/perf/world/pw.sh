#!/bin/bash
# pw.sh <lane 1|2> <exe> [args]: a program under Proton's Wine; a lane has a display and a prefix of its own, so two checks run side by side.
[ "$1" = 2 ] && export PFX=pfx-dxvk2 WMDISPLAY=:98; shift
exec "$(dirname "$(readlink -f "$0")")/../proton/pw.sh" "$@"
