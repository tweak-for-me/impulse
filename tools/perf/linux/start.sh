#!/bin/bash
# start.sh <exe> <counters file> [args]: Impulse with the generated source, offline. IMPULSE_AUDIT_* and WINE* pass through.
exe=$1 out=$2; shift 2
export IMPULSE_AUDIT=1 IMPULSE_AUDIT_OUT="Z:${out//\//\\}" RUST_BACKTRACE=1
# Every spelling: a name is one whatever its case there, and the shell's own proxy would win.
export {ALL,HTTPS,HTTP}_PROXY=http://127.0.0.1:9 {all,https,http}_proxy=http://127.0.0.1:9
# Art asks no proxy (`fetch::guarded`), so a dead one does not stop it: the app gets a network of its own, an empty one.
[ -n "$AUDIT_REMOTE" ] || alone='unshare -n'
exec $alone wine "$exe" "$@" > "${out%.txt}.log" 2>&1
