#!/bin/bash
# freeze.sh build <inject|agent> <checkout> <name>: a program that starts a thread in the stand-in game again and again, by impulse-overlay's `overlay-inject`
# or by Impulse's `agent`, as `$R/freeze-<name>.exe`.
# freeze.sh run <name> <build> <lane> <runs> <loads> <mode>: how many starts it takes until that game stands for good (12 s a run at most).
. "$(dirname "$(readlink -f "$0")")/env.sh"; what=$1; shift
if [ $what = build ]; then
  at=$([ $1 = inject ] && echo crates/inject || echo crates/agent); package=$([ $1 = inject ] && echo overlay-inject || echo "agent --features test-support")
  cd $2/$at || exit 1; mkdir -p examples; cp $W/freeze_$1.rs examples/freeze.rs
  cargo xwin build --target $WINTARGET --target-dir $TARGET -p $package --example freeze --message-format json 2> $R/run/freeze-build.log | grep -o '"executable":"[^"]*freeze[^"]*"' | cut -d'"' -f4 | tail -1 | xargs -I{} cp {} $R/freeze-$3.exe
  rm examples/freeze.rs; rmdir --ignore-fail-on-non-empty examples; ls -la $R/freeze-$3.exe; exit
fi
name=$1 lane=$3; cd $R/$2 || exit 1; log=$R/run/freeze-$lane.txt
for i in $(seq 1 $4); do
  setsid $W/pw.sh $lane $R/freeze-$name.exe ./demo.exe $5 game pick 30 $6 >$log 2>&1 </dev/null & lead=$!
  for t in $(seq 1 180); do sleep 0.1; kill -0 $lead 2>/dev/null || break; done
  code=0; kill -0 $lead 2>/dev/null && code=stuck
  pkill -9 -s $lead 2>/dev/null; wait $lead 2>/dev/null
  echo "$name $6 run $i ($code): $(grep -a 'STANDS\|loads' $log | tail -1 | tr -d '\r')"
done
