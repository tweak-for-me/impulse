# Sourced by every script here. SP keeps the executables, shots and results; override what differs on your machine.
export T=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)
export SP=${SP:-$HOME/impulse-audit}; mkdir -p "$SP/runs" "$SP/results"
export WINEPREFIX=${WINEPREFIX:-$HOME/.wine-impulse} WINEDEBUG=${WINEDEBUG:--all} WINEDLLOVERRIDES="mscoree,mshtml=" DISPLAY=${DISPLAY:-:99}
export WINTARGET=x86_64-pc-windows-msvc XWIN_ACCEPT_LICENSE=1 XWIN_ARCH=x86_64
# The compiled shaders of the private assets repository (perf-kit/docs/design/perf/shaders).
export GPUI_SHADERS_DIR=${GPUI_SHADERS_DIR:-$T/../../../docs/design/perf/shaders}
# `wine` and `llvm-rc` here wrap the real ones.
export PATH=$T:$PATH
