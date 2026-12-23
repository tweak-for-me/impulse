#!/bin/bash
# Runs the Windows test executables a `cargo xwin test --no-run` log lists, four at a time: run_tests.sh <log> <repo> <out>
log=$1 repo=$2 out=$3; mkdir -p "$out"
grep -oP 'Executable .*\(\K[^)]+' "$log" | xargs -P 4 -I{} bash -c '
  name=$(basename "{}" .exe); crate=${name%-*}; dir="'$repo'/crates/${crate//_/-}"; [ -d "$dir" ] || dir="'$repo'/crates/$crate"; [ "$crate" = Impulse ] && dir="'$repo'/crates/app"
  cd "$dir" 2>/dev/null || cd "'$repo'"
  timeout 240 wine "{}" --test-threads=2 > "'$out'/$crate.txt" 2>&1; echo "$crate exit $?" >> "'$out'/exits"'
