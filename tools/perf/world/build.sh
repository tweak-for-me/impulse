#!/bin/bash
# build.sh <checkout> <name> [tests]: the DLL with the depth and the demo, optimized, with overflow checks and debug assertions, into $R/<name>; with `tests`
# every crate's tests too. The checkout has `standin.py` in it: a cross build has no fxc.
. "$(dirname "$(readlink -f "$0")")/env.sh"; cd "$1" || exit 1; out=$R/$2; mkdir -p $out
export CARGO_TARGET_DIR=$TARGET CARGO_PROFILE_RELEASE_OVERFLOW_CHECKS=true CARGO_PROFILE_RELEASE_DEBUG_ASSERTIONS=true
# Trees share the build folder, and a DLL has no hash in its name: a fresh one of another tree would be taken for this one.
touch crates/dll/src/lib.rs demo/src/lib.rs
cargo xwin build --release --target $WINTARGET --features overlay-dll/depth -p overlay-dll -p demo 2>&1 | grep -v 'LNK4099\|failed to load reference\|^ *$' | tail -${TAIL:-15}
[ "${PIPESTATUS[0]}" = 0 ] || exit 1
cp $TARGET/$WINTARGET/release/{demo.exe,impulse_overlay.dll} $out/ && ls -la $out/{demo.exe,impulse_overlay.dll}
[ "$3" = tests ] || exit 0
cargo xwin test --no-run --release --target $WINTARGET --features overlay-dll/depth --workspace --exclude demo 2>&1 | grep -E '^(warning|error)|Executable|-->' | tee $R/tests-$2.txt | tail -40
