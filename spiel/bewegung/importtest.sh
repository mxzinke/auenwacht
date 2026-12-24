#!/bin/bash
set -eu
cd "$(dirname "$0")"
g=${GODOT:-$HOME/.cache/auenwacht-godot/linux/Godot_v4.8-stable_linux.x86_64}
ziel=schau/ausgabe/import
mkdir -p "$ziel/leute"
cp -u ../godot/leute/* "$ziel/leute/"
cp schau/{project.godot,importtest.gd} "$ziel/"
# Reimport scenes after changes to texture UIDs or post-import scripts.
rm -f "$ziel"/.godot/imported/*.glb-*.{md5,scn} "$ziel"/.godot/editor/filesystem_cache*
"$g" --headless --path "$ziel" --import >"$ziel/import.log" 2>&1
if grep -E 'ERROR:|SCRIPT ERROR:' "$ziel/import.log"; then exit 1; fi
timeout 30 "$g" --headless --path "$ziel" --script importtest.gd
cp schau/blende.gd "$ziel/"
timeout 120 "$g" --headless --path "$ziel" --script blende.gd
cp schau/tierwechsel.gd "$ziel/"
timeout 30 "$g" --headless --path "$ziel" --script tierwechsel.gd
if [ "$#" -gt 0 ]; then
  cp schau/{wechsel,schau}.gd "$ziel/"
  for name in "$@"; do [[ "$name" =~ ^[a-z_2]+_zu_[a-z_2]+$ ]] || exit 2; done
  (
    export MESA_VK_WSI_DEBUG=sw
    [ ! -f ../../.local/gpu/node.so ] || export LD_PRELOAD=$PWD/../../.local/gpu/node.so
    xvfb-run -a -s "-screen 0 1280x720x24" "$g" --path "$ziel" --script wechsel.gd --audio-driver Dummy --disable-vsync -- "$@"
  )
  for name in "$@"; do
    montage "schau/ausgabe/$name/"{0000..0018..2}.jpg -tile 2x5 -geometry 720x405+2+2 -background '#25363a' "schau/ausgabe/$name.jpg"
  done
fi
