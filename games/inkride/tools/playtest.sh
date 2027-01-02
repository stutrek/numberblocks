#!/usr/bin/env bash
# Writes a letter, a word and a sentence in the real game, in each style, and
# checks they complete, then checks that doing nothing does not. Opens a game
# window for each run. The unit tests write everything else, without a window.
#
#   tools/playtest.sh
#   NB_SPEED=1 tools/playtest.sh   # at normal speed (default is 20x)
set -u
cd "$(dirname "$0")/.."
cargo build -q -p inkride || exit 1
LIMIT="${NB_TIMEOUT:-90}"

work=$(mktemp -d "${TMPDIR:-/tmp}/ir-playtest.XXXXXX")
trap 'rm -rf "$work"' EXIT

# run <style> <text> <ticks> <script> <the phase it should end in>
run() {
  local log ticks="$3"
  log=$(mktemp "$work/log.XXXXXX")
  NB_SPEED="${NB_SPEED:-20}" NB_STYLE="$1" NB_LEVEL="$2" NB_SCRIPT="$4" NB_SHOTS="$ticks" \
    NB_SHOT_DIR="$work" NB_SAVE="$log.save" NB_EXIT="$((ticks + 1))" \
    ../../target/debug/inkride >"$log" 2>&1 &
  local game=$! waited=0
  while kill -0 "$game" 2>/dev/null; do
    sleep 1
    waited=$((waited + 1))
    [ "$waited" -lt "$LIMIT" ] || kill -9 "$game"
  done
  wait "$game" 2>/dev/null
  local out
  out=$(grep "tick $ticks:" "$log" | sed 's/.*tick/tick/')
  if [[ "$out" == *": $5 "* ]]; then
    echo "PASS $1 \"$2\" ends in $5"
  else
    echo "FAIL $1 \"$2\": ${out:-no log}"
    [ -n "$out" ] || tail -5 "$log"
    return 1
  fi
}

pids=()
for style in print cursive nib; do
  run "$style" i 900 "write" Complete & pids+=($!)
  run "$style" fish 1800 "write" Complete & pids+=($!)
  run "$style" "My dog can dig." 7000 "write,write,write,write" Complete & pids+=($!)
done
run print cat 600 "600*" Draw & pids+=($!)
fail=0
for p in "${pids[@]}"; do
  wait "$p" || fail=1
done
exit "$fail"
