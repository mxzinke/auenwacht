#!/bin/bash
# Clothes from close by, with the shader of the game, seconds after werkzeug/figuren and without importing:
#   trachten.sh OUT.jpg COLUMNS WIDTH HEIGHT clip:share:turn:distance:height:piece+piece[:level] ...
#   trachten.sh a.jpg 2 500 700 mann_gehen:.25:0:4:.9:mann3+mann_k3 frau_sitzen:0:30:3:.9:frau_wirt+frau_h1+frau_hut_wirt
# NEU=other.glb takes the clothes from there and only the movements from the game. Pieces are the names from stuecke() in tracht.py. TILT, wet, wind: NEIG=.6 NASS=1 WIND=2,0 before it.
set -eu
cd "$(dirname "$0")"
export MESA_VK_WSI_DEBUG=sw GLB=${GLB:-$PWD/../godot/leute/leute.glb}
[ ! -f ../../.local/gpu/node.so ] || export LD_PRELOAD=$PWD/../../.local/gpu/node.so
timeout 170 xvfb-run -a -s "-screen 0 1920x1280x24" "${GODOT:-$HOME/.cache/auenwacht-godot/linux/Godot_v4.8-stable_linux.x86_64}" --path ../godot --resolution "$3x$4" --script "$PWD/schau/trachten.gd" --audio-driver Dummy -- "$@" 2>&1 | grep -iE "error|line|fehlt" | head || true
