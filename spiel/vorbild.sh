#!/bin/bash
# Holds the game against the reference pictures, side by side:
#   vorbild.sh OUT.jpg [STAND.json]   JAHR=1 STUNDE=10 (season 0-3, hour)
#   BLICKE="x z dreh weit neig; …"   three views, default for the showcase village
cd "$(dirname "$0")"; Q=$PWD; aus=$(realpath -m "$1"); T=$(mktemp -d)
V=${VORBILD:-$HOME/.cache/auenwacht-ablage/vorbild}
stand=${2:-$HOME/.cache/auenwacht-ablage/briefe/staende/stand2.json}
: "${BLICKE:=0 0 200 75 0.62; -4 -4 160 34 0.5; 6 6 200 12 0.2}"
i=0; { echo "warte 5"; echo "uhr ${JAHR:-1} ${STUNDE:-10} ${TAG:-1}"; echo ohne; echo "warte 20"
IFS=';'; for b in $BLICKE; do i=$((i+1)); echo "blick $b"; echo "warte 70"; echo "bild $T/$i.png"; done; unset IFS; echo ende; } > $T/spur.txt
timeout 280 ./spiel.sh $T/spur.txt --stand "$stand" 2>&1 | grep -E "ERROR|panick" | grep -v "status <\|resources\|ERROR: Couldn" | head
n=0; for v in weit mittel nah; do n=$((n+1)); [ -f $T/$n.png ] || continue
convert $V/$v.jpg -resize 960x600^ -gravity center -extent 960x600 $T/a$n.png; convert $T/$n.png -resize 960x600^ -gravity center -extent 960x600 $T/b$n.png; l="$l $T/a$n.png $T/b$n.png"; done
montage $l -tile 2x -geometry +3+3 -quality 90 "$aus"; cp $T/[1-9].png "$(dirname "$aus")"/ 2>/dev/null; rm -r $T
