# Sourced by every script here: impulse-overlay's demo and a game with a world to walk in, under Proton's Wine on a software GPU.
# SP and PROTON as in ../proton/env.sh. OV: a checkout of impulse-overlay that is never pushed. OVERLAY_SHADERS: its shaders, compiled (see ../pour/hlslc.c).
W=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd); . "$W/../proton/env.sh"
export OV=${OV:-$W/../../../../impulse-overlay} OVERLAY_SHADERS=${OVERLAY_SHADERS:-$SP/overlay-shaders} TARGET=${TARGET:-$SP/target-ov}
export WINTARGET=x86_64-pc-windows-msvc XWIN_ACCEPT_LICENSE=1 XWIN_ARCH=x86_64 RUSTFLAGS="-C target-feature=+crt-static -C link-arg=/ignore:4099"
export CARGO_PROFILE_RELEASE_LTO=off CARGO_PROFILE_RELEASE_CODEGEN_UNITS=16 CARGO_PROFILE_RELEASE_STRIP=false CARGO_PROFILE_RELEASE_DEBUG=line-tables-only
R=$SP/world; mkdir -p "$R/run"
