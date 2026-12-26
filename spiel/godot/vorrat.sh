#!/bin/bash
# Works out once what of every usual house can be seen, so that no player's machine has to:  vorrat.sh
# Writes haeuser.sicht. An old file does no harm: what does not fit any more is worked out by the game.
cd "$(dirname "$0")"
G=${GODOT:-$HOME/.cache/auenwacht-godot/linux/Godot_v4.8-stable_linux.x86_64}
[ -e bin/libauenwacht.so ] || { echo "vorrat.sh: needs bin/libauenwacht.so"; exit 1; }
[ haeuser.sicht -nt bin/libauenwacht.so ] && exit 0
o=$(mktemp -d); trap 'rm -rf "$o"' EXIT
XDG_DATA_HOME=$o/heim "$G" --headless --path . -- --vorrat "$o" > "$o/aus" 2>&1
[ -s "$o/haeuser.sicht" ] || { tail -20 "$o/aus"; exit 1; }
mv "$o/haeuser.sicht" . && ls -l haeuser.sicht
