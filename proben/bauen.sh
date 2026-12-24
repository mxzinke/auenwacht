#!/bin/bash
# Builds both probes for this machine.
set -e
cd "$(dirname "$0")"
export PATH=$HOME/.cargo/bin:$PATH
[ "$1" = godot ] || (cd bevy && CARGO_TARGET_DIR=$HOME/.cache/auenwacht-probe cargo build --release -q)
[ "$1" = bevy ] || (cd godot/rust && CARGO_TARGET_DIR=$HOME/.cache/auenwacht-probe-godot cargo build --release -q && mkdir -p ../bin && cp $HOME/.cache/auenwacht-probe-godot/release/libprobe_godot.so ../bin/)
