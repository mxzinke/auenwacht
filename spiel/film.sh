#!/bin/bash
# Turns an order file into a film with sound:  film.sh SPUR.txt OUT.mp4 [--stand FILE] [--saat n]
# Orders for films: head of bild/src/spur.rs. 30 pictures a second, whatever the machine manages; BILDER=10 for a quick trial.
spur=$(realpath "$1") && aus=$(realpath -m "$2") || exit 1; shift 2
cd "$(dirname "$0")"
export MESA_VK_WSI_DEBUG=sw
[ -f ../.local/gpu/node.so ] && export LD_PRELOAD=$PWD/../.local/gpu/node.so
G=${GODOT:-$HOME/.cache/auenwacht-godot/linux/Godot_v4.8-stable_linux.x86_64}
# The film takes its size from the project and not from the window.
g=${GROESSE:-1600x900}
printf '[display]\nwindow/size/viewport_width=%s\nwindow/size/viewport_height=%s\n[editor]\nmovie_writer/video_quality=0.95\n' ${g%x*} ${g#*x} > godot/override.cfg
trap 'rm -rf godot/override.cfg "$T"' EXIT
T=$(mktemp -d -p "$HOME/.cache/auenwacht-ablage")
xvfb-run -a -s "-screen 0 2560x1664x24" "$G" --path godot --resolution $g --write-movie "$T/roh.avi" --fixed-fps ${BILDER:-30} -- --spur "$spur" "$@" > "$T/log" 2>&1 || { echo "Spiel brach ab ($?)"; tail -5 "$T/log"; }
grep -E "SPUR|panick|SCRIPT" "$T/log" | cut -c1-160
los=$(sed -n 's/.*SPUR los //p' "$T/log" | head -1)
unset LD_PRELOAD
ffmpeg -v error -y ${los:+-ss $los} -i "$T/roh.avi" -c:v libx264 -crf ${CRF:-19} -preset ${EILE:-slow} -pix_fmt yuv420p -c:a aac -b:a 160k -movflags +faststart "$aus"
ls -la "$aus"
