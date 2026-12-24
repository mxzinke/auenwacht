#!/bin/bash
set -eu
exec "${GODOT_SPIEL:-$HOME/.cache/auenwacht-godot/linux/Godot_v4.8-stable_linux.x86_64}" --fixed-fps "${FPS:-20}" --disable-vsync --audio-driver Dummy --script "$(dirname "$0")/dorf.gd" "$@"
