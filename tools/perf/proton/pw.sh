#!/bin/bash
# pw.sh <exe> [args]: a program under Proton's own Wine with DXVK on the software GPU, a prefix of its own, on :99.
. "$(dirname "$(readlink -f "$0")")/env.sh"
export WINEDEBUG=${WINEDEBUG:--all} DXVK_LOG_LEVEL=${DXVK_LOG_LEVEL:-none} VKD3D_DEBUG=none
export VK_DRIVER_FILES=${ICD:-/usr/share/vulkan/icd.d/lvp_icd.json} LP_NUM_THREADS=${LP_NUM_THREADS:-4}
export WINEDLLPATH="$PROTON/files/lib/wine/dxvk:$PROTON/files/lib/wine/vkd3d-proton:$PROTON/files/lib/wine" PATH="$PROTON/files/bin:$PATH"
export LD_LIBRARY_PATH="$PROTON/files/lib/x86_64-linux-gnu:$PROTON/files/lib:$LD_LIBRARY_PATH"
export WINEDLLOVERRIDES="d3d11,dxgi,d3d10core,d3d9,d3d8=n;d3d12,d3d12core=n;mscoree,mshtml=;winemenubuilder.exe=d"
unset TMPDIR; exec unshare -n "$PROTON/files/bin/wine" "$@"
