#!/bin/bash
# Pictures of any place without a screen, on the real chip if there is one:
#   bild.sh OUT.png [--ort x,z] [--weit m] [--dreh a] [--neig a] [--tag n] [--stunde h] [--saat n] [--dorf n] ...
cd "$(dirname "$0")"
export MESA_VK_WSI_DEBUG=sw
[ -f ../.local/gpu/node.so ] && export LD_PRELOAD=$PWD/../.local/gpu/node.so
G=${GODOT:-$HOME/.cache/auenwacht-godot/linux/Godot_v4.8-stable_linux.x86_64}
exec xvfb-run -a -s "-screen 0 2560x1664x24" "$G" --path godot --resolution "${GROESSE:-1440x900}" -- --bild "$@"
