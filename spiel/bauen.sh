#!/bin/bash
# Builds the game for this machine: bauen.sh [--schnell]
set -e
cd "$(dirname "$0")"
export PATH=$HOME/.cargo/bin:$PATH
export CARGO_TARGET_DIR=${CARGO_TARGET_DIR:-$HOME/.cache/auenwacht-spiel}
art=release; [ "$1" = --schnell ] && art=schnell
cargo build --profile $art -q -p bild
mkdir -p godot/bin
cp "$CARGO_TARGET_DIR/$art/libbild.so" godot/bin/libauenwacht.so
