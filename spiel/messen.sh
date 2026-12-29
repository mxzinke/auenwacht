#!/bin/bash
# What the processor pays, as if the machine made 60 pictures a second:  messen.sh SPUR.txt [--stand FILE]
# Orders: profil NAME [PICTURES], klein SCALE (fewer points, faster to measure). See bild/src/spiel/messbefehle.rs.
cd "$(dirname "$0")"
export MESA_VK_WSI_DEBUG=sw
[ -f ../.local/gpu/node.so ] && export LD_PRELOAD=$PWD/../.local/gpu/node.so
# Saves and settings of its own, so that no trace writes over a village somebody plays.
export XDG_DATA_HOME=${XDG_DATA_HOME:-$HOME/.cache/auenwacht-messen}
mkdir -p "$XDG_DATA_HOME"
G=${GODOT:-$HOME/.cache/auenwacht-godot/linux/Godot_v4.8-stable_linux.x86_64}
exec timeout "${FRIST:-240}" xvfb-run -a -s "-screen 0 2560x1664x24" "$G" --path godot --fixed-fps 60 --disable-vsync --resolution "${GROESSE:-1440x900}" -- --spur "$@"
