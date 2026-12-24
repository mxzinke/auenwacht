#!/bin/bash
set -eu
cd "$(dirname "$0")"
g=${GODOT:-$HOME/.cache/auenwacht-godot/linux/Godot_v4.8-stable_linux.x86_64}
ziel=schau/ausgabe/import
mkdir -p "$ziel/leute"
cp -u ../godot/leute/* "$ziel/leute/"
cp schau/{project.godot,importtest.gd} "$ziel/"
"$g" --headless --path "$ziel" --import >"$ziel/import.log" 2>&1
if grep -E 'ERROR:|SCRIPT ERROR:' "$ziel/import.log"; then exit 1; fi
timeout 30 "$g" --headless --path "$ziel" --script importtest.gd
cp schau/blende.gd "$ziel/"
timeout 45 "$g" --headless --path "$ziel" --script blende.gd
