#!/bin/bash
# build.sh: the walking game, out of the demo of $OV, into $R/walk.exe; the checkout is as before afterwards. A walker on hills, seen from behind, a post at
# every pin the generated map has near it (`IMPULSE_AUDIT_WALK` of ../../audit_source.rs). For the game: WALK=0 stands, TURN=0 keeps the camera still, WIDTH and
# HEIGHT, CURSOR=1 shows the cursor, BALLAST so many GB of other numbers in its memory.
. "$(dirname "$(readlink -f "$0")")/../env.sh"; cd $OV || exit 1; d=demo/src
[ -z "$(git status --short $d)" ] || { echo "$OV/$d is changed"; exit 1; }
cp $W/walk/walk.rs $W/walk/walk.hlsl $d/game/d3d11/
sed -i 's/^pub(super) mod pick;$/pub(super) mod pick;\npub(super) mod walk;/' $d/game/d3d11.rs
sed -i 's/^        \["game", "pick", _, how\]/        ["walk", ..] => game::walk(seconds(1, Duration::from_secs(3600))?),\n&/' $d/lib.rs
printf '\npub fn walk(time: Duration) -> Result<()> {\n    d3d11::walk::run(time)\n}\n' >> $d/game.rs
touch $d/lib.rs; CARGO_TARGET_DIR=$TARGET cargo xwin build --release --target $WINTARGET -p demo 2>&1 | grep -v 'LNK4099\|failed to load reference\|^ *$' | tail -${TAIL:-30}
cp $TARGET/$WINTARGET/release/demo.exe $R/walk.exe && ls -la $R/walk.exe
rm $d/game/d3d11/walk.*; git checkout -q $d
