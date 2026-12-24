#!/bin/bash
set -eu
cd "$(dirname "$0")/schau"
[ "$#" -gt 0 ] || set -- mann_gehen
mkdir -p ausgabe
mkdir -p ausgabe/daten
cp -u ../../godot/leute/*.{png,glb,json} ausgabe/daten/
cp -u ../../godot/leute/seil.gd ausgabe/daten/
if [ -n "${FIGUR:-}" ]; then
  [[ "$FIGUR" =~ ^([0-3]?|_wache|_haendler|_raeuber)_[0-2]$ ]] || exit 2
  mkdir -p "ausgabe/$FIGUR"
fi
for clip in "$@"; do
  [[ "$clip" = tafel ]] && continue
  [[ "$clip" =~ ^[a-z]+_[a-z_2]+$ ]] || exit 2
  rm -f "ausgabe/${FIGUR:+$FIGUR/}$clip/"[0-9][0-9][0-9][0-9].jpg
done
G=${GODOT:-$HOME/.cache/auenwacht-godot/linux/Godot_v4.8-stable_linux.x86_64}
(
  export MESA_VK_WSI_DEBUG=sw
  [ ! -f ../../../.local/gpu/node.so ] || export LD_PRELOAD=$PWD/../../../.local/gpu/node.so
  skript=schau.gd
  [[ "$1" != tafel ]] || skript=tafel.gd
  xvfb-run -a -s "-screen 0 1280x720x24" "$G" --path . --script "$skript" --audio-driver Dummy --disable-vsync -- "$@"
)
[[ "$1" != tafel ]] || exit 0
for clip in "$@"; do
  ordner="ausgabe/${FIGUR:+$FIGUR/}$clip"
  if [ "${BOGEN:-0}" != 1 ] && command -v ffmpeg >/dev/null; then
    ffmpeg -loglevel error -y -framerate 30 -i "$ordner/%04d.jpg" -c:v libx264 -threads 4 -pix_fmt yuv420p -crf 17 "$ordner.mp4"
  fi
  bilder=("$ordner"/*.jpg)
  if [ "${#bilder[@]}" -lt 10 ]; then echo "Unvollständige Bildfolge für $clip" >&2; exit 1; fi
  mapfile -t auswahl < <(python3 - "$clip" "${#bilder[@]}" "$ordner" <<'PY'
import json,sys
name,n = sys.argv[1],int(sys.argv[2])
name=name.split("_mit_")[0]
quelle="clips" if name.split("_")[0] in ("mann","frau","kind") else "tiere"
clip = json.load(open("../../godot/leute/"+quelle+".json"))['clips'][name]
indizes = [int(i*n/10) for i in range(10)]
if not clip['schleife']:
    indizes[-1] = n-1
for t in clip['treffer']:
    u = t/clip['dauer']
    indizes[min(9,int(u*10+.5))] = int(u*n+.5)
for i in indizes:
    print(f"{sys.argv[3]}/{i:04d}.jpg")
PY
)
  montage "${auswahl[@]}" -tile 2x5 -geometry 720x405+2+2 -background '#25363a' "$ordner.jpg"
done
