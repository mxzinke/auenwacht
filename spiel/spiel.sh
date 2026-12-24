#!/bin/bash
# The game itself without a screen, played by a file of mouse work:  spiel.sh SPUR.txt [--stand FILE] [--saat n]
cd "$(dirname "$0")"
export MESA_VK_WSI_DEBUG=sw
[ -f ../.local/gpu/node.so ] && export LD_PRELOAD=$PWD/../.local/gpu/node.so
G=${GODOT:-$HOME/.cache/auenwacht-godot/linux/Godot_v4.8-stable_linux.x86_64}
exec xvfb-run -a -s "-screen 0 2560x1664x24" "$G" --path godot --resolution "${GROESSE:-1440x900}" -- --spur "$@"
