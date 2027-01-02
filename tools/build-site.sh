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
  if ! grep -q 'web/offline.js"' "$page"; then
    echo "$page doesn't have web/offline.js, so opening it wouldn't save the site for offline" >&2
    exit 1
  fi
  if ! grep -q 'web/loading.js"' "$page"; then
    echo "$page doesn't have web/loading.js, so a game that can't start would be a blank page" >&2
    exit 1
  fi
  games+=("$game")
done

for game in "${games[@]}"; do
  (cd "games/$game" && trunk build --release --public-url "$base/$game/")
done

rm -rf dist
mkdir dist
cp web/manifest.webmanifest dist/
# The front page says when it was built, to tell which version a tablet has.
sed "s/BUILD_TIME/$(date -u +%Y-%m-%dT%H:%M:%SZ)/" web/index.html > dist/index.html
for game in "${games[@]}"; do
  cp -R "games/$game/dist" "dist/$game"
done

# The script that makes the site work offline starts with a list of every file
# and its hash. A page is listed as its folder, the address it's opened by.
{
  echo "const FILES = {"
  (cd dist && find . -type f ! -name '.*' | LC_ALL=C sort | while read -r file; do
    path="${file#./}"
    echo "  \"${path%index.html}\": \"$(shasum -a 256 "$file" | cut -d' ' -f1)\","
  done)
  echo "};"
  cat web/sw.js
} > dist/.sw.js
mv dist/.sw.js dist/sw.js
echo "Built dist/ with: ${games[*]}"
