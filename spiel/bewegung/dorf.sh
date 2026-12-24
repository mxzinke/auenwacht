#!/bin/bash
# Takes a saved game, an output name and a JSON camera list.
set -eu
cd "$(dirname "$0")"
export GODOT_SPIEL="${GODOT:-$HOME/.cache/auenwacht-godot/linux/Godot_v4.8-stable_linux.x86_64}"
export GODOT="$PWD/schau/aufnahme.sh" FPS="${FPS:-20}" GROESSE="${GROESSE:-800x500}"
export AUFNAHME="$PWD/schau/ausgabe/dorf/$2" FOLGE="$3"
[[ "$2" =~ ^[a-zA-Z0-9_-]+$ ]] || exit 2
mkdir -p "$AUFNAHME"
python3 - "$AUFNAHME" "$3" <<'PYTHON'
import json, re, sys
from pathlib import Path
for name, *_ in json.loads(sys.argv[2]):
    if not re.fullmatch(r"[a-zA-Z0-9_-]+", name):
        raise SystemExit("Ungültiger Aufnahmename")
    ort = Path(sys.argv[1]) / name
    for datei in [*ort.glob("[0-9][0-9][0-9][0-9].jpg"), ort.with_suffix(".jpg"), ort.with_suffix(".mp4")]:
        datei.unlink(missing_ok=True)
PYTHON
spur="$AUFNAHME/kamera.spur"
if [[ $# -ge 4 ]]; then cp "$4" "$spur"; else
  python3 -c 'import json,sys; p=json.loads(sys.argv[1])[0]; print("hin",p[2],p[3])' "$3" >"$spur"
  echo "bild $AUFNAHME/spiel.png" >>"$spur"
fi
../spiel.sh "$spur" --stand "$(realpath "$1")" --bild "$AUFNAHME/ende.png" --bilder 60000 --nackt 1 --weit 5 >"$AUFNAHME/spiel.log" 2>&1 || { tail -18 "$AUFNAHME/spiel.log"; exit 1; }
for name in $(cut -f1 "$AUFNAHME/bilder.tsv" | uniq); do
  ordner="$AUFNAHME/$name/"
  test -s "$ordner/0000.jpg" || continue
  ffmpeg -y -loglevel error -framerate "$FPS" -i "$ordner/%04d.jpg" -threads 3 -crf 15 -pix_fmt yuv420p -an "${ordner%/}.mp4"
  bilder=("$ordner"/*.jpg)
  auswahl=()
  for i in {0..9}; do auswahl+=("${bilder[i*(${#bilder[@]}-1)/9]}"); done
  montage "${auswahl[@]}" -tile 2x5 -geometry 512x320+2+2 -background '#25363a' "${ordner%/}.jpg"
done
! grep -q 'SCRIPT ERROR' "$AUFNAHME/spiel.log" || { tail -18 "$AUFNAHME/spiel.log"; exit 1; }
grep -E 'Aufnahme|Fehlt' "$AUFNAHME/spiel.log"
