#!/usr/bin/env bash
# Replays known solutions to levels and checks each one still completes.
# Uses the dev scripting in src/dev.rs; opens a game window for each run.
#
#   tools/playtest.sh            # all levels below
#   tools/playtest.sh "Stair Builder" "Trail 5"   # just these levels
#   NB_SPEED=1 tools/playtest.sh # at normal speed (default is 10x)
#   NB_TIMEOUT=300 ...           # seconds before a hung run is killed (default 180)
#
# Levels are named as in the game (a Trail level is "Trail n"). When a
# level's layout changes, update its script here. A unit test checks that
# every hand-made level has a line below. Race levels' gates are random;
# NB_SEED=1 makes them the same every run.
set -u
cd "$(dirname "$0")/.."
cargo build -q -p numberblocks || exit 1

# level name|ticks to run|script
SOLUTIONS=(
  "Hello One|400|10*,1*RJj,40*RJ,1*RJj,40*RJ,1*RJj,40*RJ,1*RJj,40*RJ,1*RJj,40*RJ,1*RJj,40*RJ,1*RJj,40*RJ,1*RJj,40*RJ,1*RJj,40*RJ,1*RJj,40*RJ,1*RJj,40*RJ,1*RJj,40*RJ"
  "Shape Shifter|710|10*,70*R,1*r,1*r,250*R,1*RJj,30*RJ,1*RJj,30*RJ,1*RJj,30*RJ,1*RJj,30*RJ,12*R,1*r,1*r,60*,30*,200*R"
  "Hot Stuff|700|10*,1*RJj,40*RJ,1*RJj,40*RJ,1*RJj,40*RJ,1*RJj,40*RJ,1*RJj,40*RJ,1*RJj,40*RJ,1*RJj,40*RJ,1*RJj,40*RJ,1*RJj,40*RJ,1*RJj,40*RJ,1*RJj,40*RJ,1*RJj,40*RJ,1*RJj,40*RJ,1*RJj,40*RJ"
  "Split Up|430|10*,1*s,10*,1*s,10*,80*R,30*,1*z,20*,300*R"
  "Twos Club|500|10*,380*R,1*s,1*<,1*<,1*s,20*,150*R"
  "Magic Doors|520|10*,80*R,1*s,1*<,1*s,20*,150*R,1*s,1*<,1*s,20*,250*R"
  # World 1: Number Meadow
  "Count To Five|1060|10*,50*R,1*RJj,40*RJ,60*R,1*RJj,40*RJ,30*R,1*RJj,40*RJ,60*R,1*RJj,40*RJ,40*R,1*s,1*<,1*s,20*,60*R,1*RJj,40*RJ,30*R,1*RJj,40*RJ,10*R,1*RJj,40*RJ,60*R,60*,140*R,1*RJj,40*RJ,1*RJj,40*RJ,100*R"
  "Stair Builder|5420|10*,120*L,20*,30*R,1*RJj,40*RJ,50*R,30*L,1*LJj,40*LJ,150*L,20*,20*R,1*RJj,40*RJ,90*R,20*,250*L,20*,30*R,1*RJj,40*RJ,1*RJj,40*RJ,1*RJj,40*RJ,1*RJj,40*RJ,1*RJj,40*RJ,10*R,20*,10*L,1*LJj,40*LJ,1*LJj,40*LJ,1*LJj,40*LJ,1*LJj,40*LJ,1*LJj,40*LJ,200*L,30*,96*R,1*RJj,40*RJ,10*R,1*RJj,40*RJ,60*R,30*,62*L,1*LJj,40*LJ,1*L,1*LJj,40*LJ,200*L,30*,72*R,1*RJj,40*RJ,1*R,1*RJj,40*RJ,1*R,1*RJj,40*RJ,40*R,20*,40*L,1*LJj,40*LJ,10*L,1*LJj,40*LJ,1*L,1*LJj,40*LJ,200*L,30*,62*R,1*RJj,40*RJ,10*R,1*RJj,40*RJ,10*R,1*RJj,40*RJ,30*R,20*,250*L,30*,70*@15.5:2,1*RJj,40*RJ,25*@20.5:3,1*RJj,40*RJ,25*@25.5:3,1*RJj,40*RJ,25*@30.5:3,1*LJj,40*LJ,25*@25.5:3,1*LJj,40*LJ,25*@20.5:3,1*LJj,40*LJ,200*L,30*,50*@13.5:2,1*Jj,40*J,20*@14.5:4,1*RJj,40*RJ,30*@22.5:7,150*R,20*,1*r,1*r,20*,300*L,30*,70*@16.5:2,1*Jj,15*J,20*RJ,15*,25*@18.5:4,1*Jj,15*J,18*RJ,15*,25*@22.5:6,1*RJj,40*RJ,25*@26.5:4,1*LJj,40*LJ,25*@22.5:6,1*LJj,40*LJ,25*@18.5:4,1*LJj,40*LJ,200*L,60*"
  "Take Away Tunnel|1350|10*,75*R,1*s,1*<,1*<,1*<,1*s,20*,180*R,1*s,1*<,1*<,1*s,30*,1*LJj,12*LJ,20*J,10*,1*RJj,40*RJ,40*R,64*R,1*RJj,40*RJ,10*R,1*RJj,40*RJ,10*R,1*RJj,40*RJ,200*R,1*RJj,40*RJ,30*R,1*RJj,40*RJ,30*R,1*RJj,40*RJ,30*R,1*RJj,40*RJ,140*R,60*L"
  "Step And Crawl|830|10*,200*R,1*s,1*<,1*s,30*,1*LJj,12*LJ,20*J,10*,1*RJj,40*RJ,30*R,1*t,10*,1*r,1*r,10*,120*R,1*t,10*,60*R,70*,1*m,20*,150*R"
  "Over And Under|1290|10*,60*R,1*s,1*s,20*,1*r,1*r,10*,155*R,20*,1*t,40*,95*L,20*,1*RJj,40*RJ,5*R,1*RJj,40*RJ,1*R,1*RJj,40*RJ,170*R,20*,1*t,20*,200*R,1*t,20*,70*R,60*,1*m,20*,150*R"
  "Ten Friends|1270|10*,200*R,1*s,1*>,1*s,20*,60*R,1*RJj,40*RJ,30*R,1*RJj,40*RJ,40*R,120*R,1*r,1*r,20*,350*R,1*j,300*"
  # Number Trail (made by code). The golden test in src/level/mod.rs pins
  # the generator; these check the levels can still be finished.
  "Trail 1|440|10*,40*R,1*RJj,40*RJ,60*R,1*RJj,40*RJ,50*R,1*RJj,40*RJ,200*R"
  # Rays: a 2-ray up a tower, the = 6 door, a 3-ray over a chasm.
  "Trail 3|1460|10*,55*R,1*RJj,40*RJ,10*R,1*RJj,40*RJ,400*R,56*R,1*RJj,40*RJ,570*R,1*RJj,40*RJ,20*R,1*RJj,40*RJ,200*R"
  # Rays: split for the = 3 door, a 3-ray over a chasm, leave 1 behind so 6 fits the 2-ray up the tower.
  "Trail 9|1620|10*,25*R,1*RJj,40*RJ,5*R,1*RJj,40*RJ,110*R,1*s,1*s,30*,60*R,1*RJj,40*RJ,570*R,1*s,1*<,1*<,1*s,30*,430*R,1*RJj,40*RJ,250*R"
  # Rocket: make 10, blast off, collect blocks for planets 11 and 14.
  "Trail 7|1420|10*,50*R,1*RJj,40*RJ,80*R,20*,1*j,250*,150*@12.5:13,250*@38:17,150*@31.5:27,120*@36.5:27,300*@6:31"
  # Stand tall (1x5) to reach a high block, split 1 off at the = 6 door, go flat under the roof.
  "Trail 8|940|10*,25*R,1*RJj,40*RJ,123*R,1*Jj,40*J,20*,100*R,1*s,1*<,1*<,1*s,30*,110*R,1*r,1*>,1*r,20*,280*R,1*RJj,40*RJ,150*R"
  # The 2s club, a bundle of 2s (12 + 6 = 14), flat (7x2) under the window, tall (1x14) for the high block, flat (15x1) through the tunnel, blast off.
  "Trail 21|2210|10*,25*R,1*RJj,12*RJ,30*R,1*RJj,40*RJ,280*R,1*RJj,40*RJ,160*R,1*r,1*r,20*,350*R,1*r,5*,1*<,5*,1*<,5*,1*<,5*,1*j,20*,40*R,1*Jj,40*J,40*,1*r,5*,1*>,5*,1*>,5*,1*j,20*,420*R,1*RJj,40*RJ,200*R,30*,1*j,400*"
  # A bundle of 3s (6 + 6 = 12), split 3 off at the = 9 door, tall (1x9) for the high block.
  "Trail 15|1050|10*,22*R,1*RJj,40*RJ,30*R,1*RJj,40*RJ,160*R,1*RJj,40*RJ,180*R,1*s,1*<,1*<,1*<,1*s,30*,170*R,1*r,1*<,1*<,1*j,20*,20*R,1*Jj,40*J,30*,300*R"
  # 3 on the x4 copy pad is 12; flat through the tunnel, 2 x 6 for the array door, flat under the window,
  # a bundle of 3s to 21, split 2 off as a step up the wall, blast off as 19.
  "Trail 37|2360|10*,25*R,1*RJj,12*RJ,30*R,100*R,60*,100*R,1*r,1*r,10*,450*R,20*,1*r,5*,1*<,5*,1*<,5*,1*<,5*,1*<,5*,1*j,20*,180*R,1*r,5*,1*>,5*,1*>,5*,1*j,20*,560*R,1*s,1*<,1*<,1*<,1*<,1*<,1*<,1*<,1*<,1*s,30*,1*LJj,12*LJ,20*J,10*,1*RJj,40*RJ,250*R,30*,1*j,500*"
  # 3 x 2 under the window and through the array door, 9 as 3 x 3 into the Square Club, x2 to 18, flat (18x1) through the tunnel.
  "Trail 61|1510|10*,25*R,1*RJj,12*RJ,30*R,1*RJj,40*RJ,60*R,1*r,1*r,20*,800*R,1*RJj,40*RJ,20*R,1*r,5*,1*>,5*,1*>,5*,1*j,20*,600*R"
)

only=("$@")
# Every level runs at once, each at NB_SPEED times normal speed (default 10).
# Scripts count fixed ticks, so the speed doesn't change the outcome.
# NB_SPEED=1 tools/playtest.sh runs them at normal speed.
speed="${NB_SPEED:-10}"
limit="${NB_TIMEOUT:-180}"
lower() { tr '[:upper:]' '[:lower:]' <<<"$1"; }
slug() { tr ' ' '_' <<<"$1"; }
work=$(mktemp -d "${TMPDIR:-/tmp}/nb-playtest.XXXXXX")
levels=()
for entry in "${SOLUTIONS[@]}"; do
  IFS='|' read -r level ticks script <<<"$entry"
  if [ ${#only[@]} -gt 0 ]; then
    wanted=0
    for o in "${only[@]}"; do
      [ "$(lower "$o")" = "$(lower "$level")" ] && wanted=1
    done
    [ "$wanted" -eq 1 ] || continue
  fi
  levels+=("$level")
  id=$(slug "$level")
  (
    NB_SEED=1 NB_SPEED="$speed" NB_SAVE="$work/save-$id" NB_LEVEL="$level" NB_SCRIPT="$script" \
      NB_SHOTS="$ticks" NB_SHOT_DIR="$work" NB_EXIT="$((ticks + 1))" \
      ../../target/debug/numberblocks >"$work/log-$id" 2>&1 &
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
    grep "tick $ticks:" "$work/log-$id" | sed 's/.*tick/tick/' >"$work/out-$id"
  ) &
done
wait

pass=0
fail=0
for level in "${levels[@]}"; do
  out=$(cat "$work/out-$(slug "$level")")
  if [[ "$out" == *Complete* ]]; then
    echo "PASS $level (found ${out#*found } blocks)" | sed 's/ pieces:.*/)/'
    pass=$((pass + 1))
  else
    echo "FAIL $level: ${out:-no log}"
    fail=$((fail + 1))
  fi
done
rm -rf "$work"
echo "$pass passed, $fail failed"
[ "$fail" -eq 0 ]
