#!/usr/bin/env bash
# Plays the level's solution in the real game and checks it completes, then
# checks that doing nothing does not. Opens a game window for each run.
#
#   tools/playtest.sh
#   NB_SPEED=1 tools/playtest.sh   # at normal speed (default is 10x)
#
# The script's steps are explained in src/dev.rs. A unit test plays SOLUTION
# too, without a window. If the level changes, update it here.
set -u
cd "$(dirname "$0")/.."
cargo build -q -p hungryblobs || exit 1

SOLUTION="30*,30*@170:520>350:420,20*@350:420>480:400,20*@480:400>590:290,30*@590:290>800:140"
TICKS=900
LIMIT="${NB_TIMEOUT:-120}"

work=$(mktemp -d "${TMPDIR:-/tmp}/hb-playtest.XXXXXX")
trap 'rm -rf "$work"' EXIT

# run <name> <script> <the phase it should end in>
run() {
  local log
  log=$(mktemp "$work/log.XXXXXX")
  NB_SPEED="${NB_SPEED:-10}" NB_SCRIPT="$2" NB_SHOTS="$TICKS" NB_SHOT_DIR="$work" \
    NB_EXIT="$((TICKS + 1))" ../../target/debug/hungryblobs >"$log" 2>&1 &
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
  out=$(grep "tick $TICKS:" "$log" | sed 's/.*tick/tick/')
  if [[ "$out" == *" $3 "* ]]; then
    echo "PASS $1 ($out)"
  else
    echo "FAIL $1: ${out:-no log}"
    [ -n "$out" ] || tail -5 "$log"
    return 1
  fi
}

# Both at once. Scripts count fixed ticks, so this doesn't change the outcome.
run "the solution finishes the level" "$SOLUTION" Complete &
one=$!
run "doing nothing doesn't" "$TICKS*" Playing &
two=$!
fail=0
wait "$one" || fail=1
wait "$two" || fail=1
exit "$fail"
