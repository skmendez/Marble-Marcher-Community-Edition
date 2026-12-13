#!/usr/bin/env bash
# Build the small game by itself. The Bevy scene browser is a separate target.
set -euo pipefail
cd "$(dirname "$0")/.."
dest="${1:-${CARGO_TARGET_DIR:-target}/sunfold-site}"
export CARGO_BUILD_JOBS="${CARGO_BUILD_JOBS:-3}"
target="${CARGO_TARGET_DIR:-target}"
cargo build --locked --release --target wasm32-unknown-unknown -p sunfold --target-dir "$target"
mkdir -p "$dest"
wasm-bindgen --no-typescript --target web --out-dir "$dest" --out-name sunfold \
  "$target/wasm32-unknown-unknown/release/sunfold.wasm"
cp sunfold/site/* sunfold/media/*.jpg sunfold/media/perf-*.webp sunfold/media/studies.mp4 sunfold/media/solar-transit.mp4 sunfold/media/sirocco.mp4 "$dest/"
# Keep both modes on the existing static asset URLs.
sed '/<!-- flight instruments -->/r sunfold/cockpit.html' sunfold/site/index.html > "$dest/index.html"
cat sunfold/site/game.js sunfold/pilot.js sunfold/chart.js > "$dest/game.js"
cat sunfold/site/perf.js sunfold/shader_profile.js sunfold/motion_check.js > "$dest/perf.js"
# The digest follows the actual assets, including builds between commits.
build=$(cat "$dest"/{game.js,performance.js,renderer.js,routes.js,perf.js,sunfold.js,sunfold_bg.wasm,style.css,index.html} | sha256sum)
sed -i "s/__SUNFOLD_BUILD__/${build:0:12}/g" "$dest/game.js" "$dest/perf.js"
echo "Built Sunfold in $dest"
