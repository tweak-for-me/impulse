# Sourced by every script here: the app and a game that draws, under Proton's Wine with DXVK on a software GPU, where impulse-overlay works.
# SP as in ../linux/env.sh; PROTON: a Proton's folder; WMDISPLAY: the X display, `wl.sh` prints one.
export Q=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd); export T=$(dirname "$Q")/linux
export SP=${SP:-$HOME/impulse-audit}; mkdir -p "$SP/runs" "$SP/results"
export PROTON=${PROTON:-$HOME/.local/share/Steam/steamapps/common/Proton - Experimental}
export WINEPREFIX=$SP/${PFX:-pfx-dxvk}/pfx DISPLAY=${WMDISPLAY:-:99}
export IMPULSE_AUDIT_REGIONS=${IMPULSE_AUDIT_REGIONS:-12} IMPULSE_AUDIT_CORNERS=${IMPULSE_AUDIT_CORNERS:-60}
game() { xdotool search --name '^AuditGame$' windowactivate 2>/dev/null; }
app() { xdotool search --name '^Impulse' 2>/dev/null | tail -1; }
