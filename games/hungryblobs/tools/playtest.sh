#!/usr/bin/env bash
# Plays each level's solution in the real game and checks it completes, then
# checks that doing nothing does not. Opens a game window for each run.
#
#   tools/playtest.sh              # everything
#   tools/playtest.sh Boing        # just these levels, by name
#   NB_SPEED=1 tools/playtest.sh   # at normal speed (default is 10x)
#
# The scripts' steps are explained in src/dev.rs. A unit test plays the
# solutions too, without a window, and checks that every level has one.
# If a level changes, update its solution here.
set -u
cd "$(dirname "$0")/.."
cargo build -q -p hungryblobs || exit 1

# level name|ticks to run|script
SOLUTIONS=(
  "First Roll|600|30*,30*@170:520>350:420,20*@350:420>480:400,20*@480:400>590:290,30*@590:290>800:140"
  "Pebbles|700|30*,20*@110:530>260:500,20*@260:500>360:380,20*@360:380>440:290,20*@440:290>580:250,20*@580:250>680:158,20*@680:158>810:125"
  "Zigzag|1000|30*,10*@110:545>170:490,40*@170:490>640:430,20*@640:430>720:340,40*@720:340>320:285,20*@320:285>230:205,40*@230:205>620:160,30*@620:160>800:85"
  # Dig down to the trampoline, fly to the ledge, then dig down to the last.
  "Boing|700|30*,30*@120:390>135:160,300*,40*@700:320>840:150"
  "Ping Pong|700|30*,30*@150:420>210:280"
  # Down to the trampoline, then dig up as it bounces.
  "Bounce Up|700|30*,20*@480:240>480:150,60*,60*@480:250>480:490"
  "Keyhole|1000|30*,40*@120:550>400:460,30*@400:460>630:420,20*@630:420>630:330,40*@630:308>300:238,20*@300:238>300:100"
  # Both critters above first, to be big enough for the cracked rock.
  "Smash|900|30*,30*@480:540>250:460,60*,40*@250:460>660:370,150*,30*@660:370>480:290,240*,30*@480:240>480:100"
  "Crash|1000|30*,30*@480:560>260:495,100*,50*@260:495>700:405,240*,30*@705:385>480:335"
  # Drop the boulder on the cracked floor, then follow it through.
  "Sleepy|900|30*,30*@605:515>490:455,150*,30*@190:540>480:440,200*,30*@345:255>600:175,30*@600:175>820:90"
  "Up And Over|800|30*,30*@190:400>195:170,300*,30*@780:350>860:150"
  "Hop Hop|900|30*,30*@120:300>130:150,400*,30*@865:345>820:130"
  "Snack First|900|30*,30*@110:270>240:215,30*@240:215>360:165,30*@360:165>470:140"
  "Double Trouble|1300|30*,30*@465:535>300:470,150*,30*@110:550>290:465,200*,30*@755:315>690:235,150*,40*@125:290>420:245,40*@420:245>670:220"
  # The boulder down to the trampoline and through the wall, then the blob.
  "Cannonball|1200|30*,40*@110:440>160:160,400*,40*@270:490>270:250,300*,30*@825:128>650:80"
  "Grand Finale|1400|30*,30*@330:530>270:465,200*,30*@110:555>270:465,240*,30*@145:280>270:230,30*@270:230>350:165,30*@350:165>420:140"
)
LIMIT="${NB_TIMEOUT:-120}"

work=$(mktemp -d "${TMPDIR:-/tmp}/hb-playtest.XXXXXX")
trap 'rm -rf "$work"' EXIT

# run <what> <level> <ticks> <script> <the phase it should end in>
run() {
  local log ticks="$3"
  log=$(mktemp "$work/log.XXXXXX")
  NB_SPEED="${NB_SPEED:-10}" NB_LEVEL="$2" NB_SCRIPT="$4" NB_SHOTS="$ticks" NB_SHOT_DIR="$work" \
    NB_SAVE="$log.save" NB_EXIT="$((ticks + 1))" ../../target/debug/hungryblobs >"$log" 2>&1 &
  local game=$!
  # A run that hangs is killed, and fails for want of a log line.
  local waited=0
  while kill -0 "$game" 2>/dev/null; do
    sleep 1
    waited=$((waited + 1))
    [ "$waited" -lt "$LIMIT" ] || kill -9 "$game"
  done
  wait "$game" 2>/dev/null
  local out
  out=$(grep "tick $ticks:" "$log" | sed 's/.*tick/tick/')
  if [[ "$out" == *" $5 "* ]]; then
    echo "PASS $1 ($out)"
  else
    echo "FAIL $1: ${out:-no log}"
    [ -n "$out" ] || tail -5 "$log"
    return 1
  fi
}

# All at once. Scripts count fixed ticks, so this doesn't change the outcome.
pids=()
for entry in "${SOLUTIONS[@]}"; do
  IFS='|' read -r level ticks script <<<"$entry"
  [ $# -eq 0 ] || [[ " $* " == *" $level "* ]] || continue
  run "$level can be finished" "$level" "$ticks" "$script" Complete &
  pids+=($!)
done
if [ $# -eq 0 ]; then
  run "doing nothing finishes nothing" Boing 600 "600*" Playing &
  pids+=($!)
fi
[ ${#pids[@]} -gt 0 ] || { echo "no level called $*"; exit 1; }
fail=0
for p in "${pids[@]}"; do
  wait "$p" || fail=1
done
exit "$fail"
