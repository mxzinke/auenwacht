#!/bin/bash
# Close views of the beasts, with the shader of the game:  tierblatt.sh OUT.jpg COLUMNS WIDTH HEIGHT clip:share:turn:distance[:tilt[:step[:variant[:height]]]] ...
set -eu
cd "$(dirname "$0")/schau"
mkdir -p ausgabe/daten
cp -u ../../godot/leute/{rind,hof,klein,rudel,wild,scheu}*.png ../../godot/leute/tiere.* ausgabe/daten/
export MESA_VK_WSI_DEBUG=sw
[ ! -f ../../../.local/gpu/node.so ] || export LD_PRELOAD=$PWD/../../../.local/gpu/node.so
timeout 100 xvfb-run -a -s "-screen 0 1920x1280x24" "${GODOT:-$HOME/.cache/auenwacht-godot/linux/Godot_v4.8-stable_linux.x86_64}" --path . --resolution "$3x$4" --script tierblatt.gd --audio-driver Dummy -- "$@" 2>&1 | grep -iE "error|line" | head || true
