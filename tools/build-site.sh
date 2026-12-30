#!/usr/bin/env bash
# Builds the whole site into dist/: the front page, with each game in a folder
# of its own. The site's workflow publishes what this makes.
#
#   tools/build-site.sh
#   node tools/webcheck.mjs site <folder for screenshots>
#
# SITE_BASE is the folder the site has on its server.
set -euo pipefail
cd "$(dirname "$0")/.."

base="${SITE_BASE:-/numberblocks}"
games=()
for page in games/*/index.html; do
  game="$(basename "$(dirname "$page")")"
  if ! grep -q "href=\"$game/\"" web/index.html; then
    echo "web/index.html has no link to $game/, so nobody could open it" >&2
    exit 1
  fi
  games+=("$game")
done

for game in "${games[@]}"; do
  (cd "games/$game" && trunk build --release --public-url "$base/$game/")
done

rm -rf dist
mkdir dist
cp web/index.html dist/
for game in "${games[@]}"; do
  cp -R "games/$game/dist" "dist/$game"
done
echo "Built dist/ with: ${games[*]}"
