#!/bin/bash
# All villagers side by side, front and back:  anprobe.sh OUT.png mann|frau|kind [schmied baecker ...]
set -eu
cd "$(dirname "$0")/schau"
mkdir -p ausgabe/daten
cp -u ../../godot/leute/*.{png,glb,json} ausgabe/daten/
export MESA_VK_WSI_DEBUG=sw
[ ! -f ../../../.local/gpu/node.so ] || export LD_PRELOAD=$PWD/../../../.local/gpu/node.so
xvfb-run -a -s "-screen 0 1720x1040x24" "${GODOT:-$HOME/.cache/auenwacht-godot/linux/Godot_v4.8-stable_linux.x86_64}" --path . --resolution 1720x1000 --script anprobe.gd --audio-driver Dummy -- "$@"
