#!/bin/bash
# start.sh <exe> <counters file> [args]: Impulse with the generated source, offline. IMPULSE_AUDIT_* and WINE* pass through.
exe=$1 out=$2; shift 2
export IMPULSE_AUDIT=1 IMPULSE_AUDIT_OUT="Z:${out//\//\\}" HTTPS_PROXY=http://127.0.0.1:9 RUST_BACKTRACE=1
exec wine "$exe" "$@" > "${out%.txt}.log" 2>&1
