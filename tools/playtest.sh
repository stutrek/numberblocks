#!/usr/bin/env bash
# Replays known solutions to levels and checks each one still completes.
# Uses the dev scripting in src/dev.rs; opens a game window for each run.
#
#   tools/playtest.sh            # all levels below
#   tools/playtest.sh 7 10       # just these level numbers
#   NB_SPEED=1 tools/playtest.sh # at normal speed (default is 10x)
#   NB_TIMEOUT=300 ...           # seconds before a hung run is killed (default 180)
#
# Level numbers follow the order in tools/make_levels.py. When a level's
# layout changes, update its script here. Race levels' gates are random;
# NB_SEED=1 makes them the same every run.
set -u
cd "$(dirname "$0")/.."
cargo build -q || exit 1

# level|ticks to run|script
SOLUTIONS=(
  "1|400|10*,1*RJj,40*RJ,1*RJj,40*RJ,1*RJj,40*RJ,1*RJj,40*RJ,1*RJj,40*RJ,1*RJj,40*RJ,1*RJj,40*RJ,1*RJj,40*RJ,1*RJj,40*RJ,1*RJj,40*RJ,1*RJj,40*RJ,1*RJj,40*RJ"
  "2|710|10*,70*R,1*r,1*r,250*R,1*RJj,30*RJ,1*RJj,30*RJ,1*RJj,30*RJ,1*RJj,30*RJ,12*R,1*r,1*r,60*,30*,200*R"
  "3|1000|10*,30*R,200*,100*R,1*RJj,15*RJ,90*RJF,60*,90*R,200*,250*R"
  "4|700|10*,1*RJj,40*RJ,1*RJj,40*RJ,1*RJj,40*RJ,1*RJj,40*RJ,1*RJj,40*RJ,1*RJj,40*RJ,1*RJj,40*RJ,1*RJj,40*RJ,1*RJj,40*RJ,1*RJj,40*RJ,1*RJj,40*RJ,1*RJj,40*RJ,1*RJj,40*RJ,1*RJj,40*RJ,1*RJj,40*RJ,1*RJj,40*RJ"
  "5|1400|10*,128*R,10*,1*Jj,200*,150*@19:14,200*@8:21,200*@26:25,200*@31:33,250*@18:39,250*@12:48"
  "6|565|10*,1*r,1*r,5*,1*r,1*r,5*,280*R,1*r,1*r,10*,240*R"
  "7|610|10*,60*R,1*r,1*r,10*,420*R,1*r,1*r,10*,200*R"
  "8|430|10*,1*s,10*,1*s,10*,80*R,30*,1*z,20*,300*R"
  "9|1160|10*,60*R,690*,1*s,1*<,1*<,1*s,20*,1*t,10*,1*z,20*,60*R,100*,150*L,200*"
  "10|610|10*,70*R,1*s,1*s,100*R,1*z,10*,1*RJj,25*RJ,10*,1*RJj,30*RJ,20*R,20*,1*t,300*R"
  "11|760|10*,60*R,140*,600*R"
  "12|1000|10*,60*R,540*,30*L,280*,60*L,20*"
  "13|1100|10*,40*R,150*,60*R,30*R,400*R,40*R,250*,150*L,100*"
  "14|3200|10*,1*Jj,200*,200*@12.5:12.5,200*@22.5:16.5,150*@28:24,250*@42.5:21,300*@46.5:30.5,200*@40:26,200*@24:26,200*@18:30,250*@14.5:38.5,250*@8.5:50.5,250*@20.5:54.5,1*s,200*@24:63,200*@40:64,300*@48.5:60.5"
  "15|500|10*,380*R,1*s,1*<,1*<,1*s,20*,150*R"
  "16|520|10*,80*R,1*s,1*<,1*s,20*,150*R,1*s,1*<,1*s,20*,250*R"
  "17|1260|10*,230*R,143*,1*RJj,40*RJ,60*,40*@29:2,59*,1*RJj,40*RJ,60*,40*@29:2,52*,1*RJj,40*RJ,60*,40*@29:2,52*,1*RJj,40*RJ,400*R"
  # Races: the gates are random, so NB_SEED below fixes them.
  "18|1300|10*"
  "19|1300|10*"
  # World 1: Number Meadow
  "20|1060|10*,50*R,1*RJj,40*RJ,60*R,1*RJj,40*RJ,30*R,1*RJj,40*RJ,60*R,1*RJj,40*RJ,40*R,1*s,1*<,1*s,20*,60*R,1*RJj,40*RJ,30*R,1*RJj,40*RJ,10*R,1*RJj,40*RJ,60*R,60*,140*R,1*RJj,40*RJ,1*RJj,40*RJ,100*R"
  "21|5420|10*,120*L,20*,30*R,1*RJj,40*RJ,50*R,30*L,1*LJj,40*LJ,150*L,20*,20*R,1*RJj,40*RJ,90*R,20*,250*L,20*,30*R,1*RJj,40*RJ,1*RJj,40*RJ,1*RJj,40*RJ,1*RJj,40*RJ,1*RJj,40*RJ,10*R,20*,10*L,1*LJj,40*LJ,1*LJj,40*LJ,1*LJj,40*LJ,1*LJj,40*LJ,1*LJj,40*LJ,200*L,30*,96*R,1*RJj,40*RJ,10*R,1*RJj,40*RJ,60*R,30*,62*L,1*LJj,40*LJ,1*L,1*LJj,40*LJ,200*L,30*,72*R,1*RJj,40*RJ,1*R,1*RJj,40*RJ,1*R,1*RJj,40*RJ,40*R,20*,40*L,1*LJj,40*LJ,10*L,1*LJj,40*LJ,1*L,1*LJj,40*LJ,200*L,30*,62*R,1*RJj,40*RJ,10*R,1*RJj,40*RJ,10*R,1*RJj,40*RJ,30*R,20*,250*L,30*,70*@15.5:2,1*RJj,40*RJ,25*@20.5:3,1*RJj,40*RJ,25*@25.5:3,1*RJj,40*RJ,25*@30.5:3,1*LJj,40*LJ,25*@25.5:3,1*LJj,40*LJ,25*@20.5:3,1*LJj,40*LJ,200*L,30*,50*@13.5:2,1*Jj,40*J,20*@14.5:4,1*RJj,40*RJ,30*@22.5:7,150*R,20*,1*r,1*r,20*,300*L,30*,70*@16.5:2,1*Jj,15*J,20*RJ,15*,25*@18.5:4,1*Jj,15*J,18*RJ,15*,25*@22.5:6,1*RJj,40*RJ,25*@26.5:4,1*LJj,40*LJ,25*@22.5:6,1*LJj,40*LJ,25*@18.5:4,1*LJj,40*LJ,200*L,60*"
  "22|1350|10*,75*R,1*s,1*<,1*<,1*<,1*s,20*,180*R,1*s,1*<,1*<,1*s,30*,1*LJj,12*LJ,20*J,10*,1*RJj,40*RJ,40*R,64*R,1*RJj,40*RJ,10*R,1*RJj,40*RJ,10*R,1*RJj,40*RJ,200*R,1*RJj,40*RJ,30*R,1*RJj,40*RJ,30*R,1*RJj,40*RJ,30*R,1*RJj,40*RJ,140*R,60*L"
  "23|830|10*,200*R,1*s,1*<,1*s,30*,1*LJj,12*LJ,20*J,10*,1*RJj,40*RJ,30*R,1*t,10*,1*r,1*r,10*,120*R,1*t,10*,60*R,70*,1*m,20*,150*R"
  "24|1290|10*,60*R,1*s,1*s,20*,1*r,1*r,10*,155*R,20*,1*t,40*,95*L,20*,1*RJj,40*RJ,5*R,1*RJj,40*RJ,1*R,1*RJj,40*RJ,170*R,20*,1*t,20*,200*R,1*t,20*,70*R,60*,1*m,20*,150*R"
  "25|1270|10*,200*R,1*s,1*>,1*s,20*,60*R,1*RJj,40*RJ,30*R,1*RJj,40*RJ,40*R,120*R,1*r,1*r,20*,350*R,1*j,300*"
)

only=("$@")
# Every level runs at once, each at NB_SPEED times normal speed (default 10).
# Scripts count fixed ticks, so the speed doesn't change the outcome.
# NB_SPEED=1 tools/playtest.sh runs them at normal speed.
speed="${NB_SPEED:-10}"
limit="${NB_TIMEOUT:-180}"
work=$(mktemp -d "${TMPDIR:-/tmp}/nb-playtest.XXXXXX")
levels=()
for entry in "${SOLUTIONS[@]}"; do
  IFS='|' read -r level ticks script <<<"$entry"
  if [ ${#only[@]} -gt 0 ] && [[ ! " ${only[*]} " =~ " ${level} " ]]; then
    continue
  fi
  levels+=("$level")
  (
    NB_SEED=1 NB_SPEED="$speed" NB_SAVE="$work/save-$level" NB_LEVEL="$level" NB_SCRIPT="$script" \
      NB_SHOTS="$ticks" NB_SHOT_DIR="$work" NB_EXIT="$((ticks + 1))" \
      ./target/debug/numberblocks >"$work/log-$level" 2>&1 &
    game=$!
    # A run that hangs (or never quits) is killed after $limit seconds and fails.
    (
      sleep "$limit" &
      trap 'kill $! 2>/dev/null; exit' TERM
      wait $!
      kill -9 "$game" 2>/dev/null
    ) &
    watchdog=$!
    wait "$game"
    kill "$watchdog" 2>/dev/null
    grep "tick $ticks:" "$work/log-$level" | sed 's/.*tick/tick/' >"$work/out-$level"
  ) &
done
wait

pass=0
fail=0
for level in "${levels[@]}"; do
  out=$(cat "$work/out-$level")
  if [[ "$out" == *Complete* ]]; then
    echo "PASS level $level (found ${out#*found } blocks)" | sed 's/ pieces:.*/)/'
    pass=$((pass + 1))
  else
    echo "FAIL level $level: ${out:-no log}"
    fail=$((fail + 1))
  fi
done
rm -rf "$work"
echo "$pass passed, $fail failed"
[ "$fail" -eq 0 ]
