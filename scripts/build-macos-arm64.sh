#!/bin/sh
# Builds the helper for macOS on Apple Silicon and puts it in dist/. Only run on an arm64 Mac.
# The build machine's paths are rewritten so no username ends up in the binary.
set -eu
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
CARGO_HOME_DIR="${CARGO_HOME:-$HOME/.cargo}"
export RUSTFLAGS="--remap-path-prefix=$ROOT=/crowned --remap-path-prefix=$CARGO_HOME_DIR=/cargo --remap-path-prefix=$HOME=/home"
cd "$ROOT/helper"
cargo build --release
mkdir -p ../dist/darwin-arm64
# A new file, moved into place: macOS kills a binary that was overwritten while it was running.
cp target/release/crowned-helper ../dist/darwin-arm64/crowned-helper.new
mv -f ../dist/darwin-arm64/crowned-helper.new ../dist/darwin-arm64/crowned-helper
echo "built: dist/darwin-arm64/crowned-helper"
