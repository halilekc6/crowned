#!/bin/sh
# Bouwt de helper voor macOS op Apple Silicon en zet hem in dist/. Alleen draaien op een arm64-Mac.
# De paden van de bouwmachine worden herschreven, zodat er geen gebruikersnaam in de binary komt.
set -eu
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
CARGO_HOME_DIR="${CARGO_HOME:-$HOME/.cargo}"
export RUSTFLAGS="--remap-path-prefix=$ROOT=/crowned --remap-path-prefix=$CARGO_HOME_DIR=/cargo --remap-path-prefix=$HOME=/home"
cd "$ROOT/helper"
cargo build --release
mkdir -p ../dist/darwin-arm64
cp target/release/crowned-helper ../dist/darwin-arm64/crowned-helper
echo "gebouwd: dist/darwin-arm64/crowned-helper"
