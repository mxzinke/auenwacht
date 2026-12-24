#!/bin/bash
# Turns an order file into a film with sound:  film.sh SPUR.txt OUT.mp4 [--stand FILE] [--saat n]
# Orders for films: film (gliding mouse), fahrt X Z TURN DISTANCE TILT SECONDS. 30 pictures a second, whatever the machine manages.
spur=$(realpath "$1") && aus=$(realpath -m "$2") || exit 1; shift 2
cd "$(dirname "$0")"
export MESA_VK_WSI_DEBUG=sw
[ -f ../.local/gpu/node.so ] && export LD_PRELOAD=$PWD/../.local/gpu/node.so
G=${GODOT:-$HOME/.cache/auenwacht-godot/linux/Godot_v4.8-stable_linux.x86_64}
T=$(mktemp -d -p "$HOME/.cache/auenwacht-ablage")
xvfb-run -a -s "-screen 0 2560x1664x24" "$G" --path godot --resolution "${GROESSE:-1280x720}" --write-movie "$T/roh.avi" --fixed-fps 30 -- --spur "$spur" "$@" 2>&1 | grep -E "SPUR|panick|SCRIPT" | cut -c1-160
unset LD_PRELOAD
ffmpeg -v error -y -i "$T/roh.avi" -c:v libx264 -crf 19 -preset slow -pix_fmt yuv420p -c:a aac -b:a 160k -movflags +faststart "$aus"
rm -r "$T"; ls -la "$aus"
