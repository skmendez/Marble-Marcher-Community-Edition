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
cp sunfold/site/* sunfold/media/{cloudbreak.mp4,jump.png} ../game_folder/assets/{Orbitron-Bold.ttf,OFL.txt} "$dest/"
echo "Built Sunfold in $dest"
