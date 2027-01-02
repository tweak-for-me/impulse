#!/bin/zsh
# Builds engine.wasm beside itself: build.zsh [rquickjs-sys-0.15.0.crate]
set -euo pipefail

here=${0:A:h}
crate=rquickjs-sys-0.15.0
digest=a0204d8d85764c3e52c58764a91cfcd962d4f3eeb7cba6f37f570e86d4c3a940
compiler=0.16.0

fail() {
  print -u2 -r -- "$1"
  exit 1
}

found=$(zig version) || fail "zig $compiler is not installed"
[[ $found == $compiler ]] || fail "zig $compiler is needed, this is $found"

cached=(${CARGO_HOME:-$HOME/.cargo}/registry/cache/*/$crate.crate(N))
archive=${1:-${cached[1]:-}}
[[ -f $archive ]] || fail "Cargo has not cached $crate.crate: pass its path"
print -r -- "$digest  $archive" | shasum -a 256 -c --status || fail "$archive is not the published $crate"

work=$(mktemp -d)
trap 'rm -rf -- $work' EXIT
tar -xzf $archive -C $work
quickjs=$work/$crate/quickjs

# EMSCRIPTEN only picks the plain switch over computed gotos, which wasm has none of.
# A reactor has no _start, so nothing imports proc_exit.
zig cc -target wasm32-wasi -mexec-model=reactor -Os -s \
  -DNDEBUG -D_GNU_SOURCE -DEMSCRIPTEN \
  -funsigned-char -fno-stack-protector -fno-sanitize=undefined \
  -I$quickjs \
  $here/{engine,sealed,wasi}.c $quickjs/{libregexp,libunicode,dtoa}.c \
  -Wl,-z,stack-size=1048576 \
  -o $work/engine.wasm

chmod 644 $work/engine.wasm
mv $work/engine.wasm $here/engine.wasm
shasum -a 256 $here/engine.wasm
