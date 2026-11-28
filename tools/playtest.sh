#!/usr/bin/env bash
# Replays known solutions to levels and checks each one still completes.
# Uses the dev scripting in src/dev.rs; opens a game window for each run.
#
#   tools/playtest.sh            # all levels below
#   tools/playtest.sh 7 10       # just these level numbers
#
# Level numbers follow the order in tools/make_levels.py. When a level's
# layout changes, update its script here.
set -u
cd "$(dirname "$0")/.."
cargo build -q || exit 1

# level|ticks to run|script
SOLUTIONS=(
  "2|710|10*,70*R,1*r,250*R,1*RJj,30*RJ,1*RJj,30*RJ,1*RJj,30*RJ,1*RJj,30*RJ,12*R,1*r,60*,30*,200*R"
  "6|565|10*,1*r,5*,1*r,5*,280*R,1*r,10*,240*R"
  "7|430|10*,1*s,10*,1*s,10*,80*R,30*,1*w,20*,300*R"
  "8|1160|10*,60*R,690*,1*s,1*<,1*<,1*s,20*,1*t,10*,1*w,20*,60*R,100*,150*L,200*"
  "9|610|10*,70*R,1*s,1*s,100*R,1*w,10*,1*RJj,25*RJ,10*,1*RJj,30*RJ,20*R,20*,1*t,300*R"
  "10|1100|10*,40*R,150*,60*R,30*R,400*R,40*R,250*,150*L,100*"
)

only=("$@")
pass=0
fail=0
for entry in "${SOLUTIONS[@]}"; do
  IFS='|' read -r level ticks script <<<"$entry"
  if [ ${#only[@]} -gt 0 ] && [[ ! " ${only[*]} " =~ " ${level} " ]]; then
    continue
  fi
  out=$(NB_LEVEL="$level" NB_SCRIPT="$script" NB_SHOTS="$ticks" NB_SHOT_DIR="${TMPDIR:-/tmp}" \
    NB_EXIT="$((ticks + 1))" ./target/debug/numberblocks 2>&1 | grep "tick $ticks:" | sed 's/.*tick/tick/')
  if [[ "$out" == *Complete* ]]; then
    echo "PASS level $level"
    pass=$((pass + 1))
  else
    echo "FAIL level $level: ${out:-no log}"
    fail=$((fail + 1))
  fi
done
echo "$pass passed, $fail failed"
[ "$fail" -eq 0 ]
