#!/usr/bin/env bash
# Renders the Store icon and cover into store/ and the screenshots into
# docs/screenshots/ with the game's own capture scenes.
set -euo pipefail
root=$(cd "$(dirname "$0")/.." && pwd)
cd "$root"
cargo build --locked
bin=target/debug/math-puzzle
mkdir -p store docs/screenshots
MATHPUZZLE_CAPTURE="$root/store/icon.png" MATHPUZZLE_SCENE=icon "$bin"
MATHPUZZLE_CAPTURE="$root/store/cover.png" MATHPUZZLE_SCENE=cover "$bin"
for scene in ruler master poly tiles three-color title source queens-cover magic-expert graceful; do
    MATHPUZZLE_CAPTURE="$root/docs/screenshots/$scene.png" MATHPUZZLE_SCENE=$scene "$bin"
done
