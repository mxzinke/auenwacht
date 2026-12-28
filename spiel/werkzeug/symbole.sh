#!/usr/bin/env bash
# Setzt Symbole aus den gemalten Bildern zusammen, die für sich nichts sagten.
# Aufruf aus spiel/: werkzeug/symbole.sh [ZIEL]   (ohne ZIEL direkt nach godot/tafel)
set -euo pipefail
T=godot/tafel; Z=${1:-$T}; A=$(mktemp -d); trap 'rm -r -- "$A"' EXIT
mkdir -p "$Z/knopf" "$Z/grund"
schatten() { convert "$1" \( +clone -background '#1a0d05' -shadow 90x5+0+0 \) +swap -background none -layers merge +repage -gravity center -extent 256x256 "$2"; }
# Abreißen: das Ding selbst mit rotem Kreuz. Der Hammer allein sah nach Bauen aus.
convert $T/knopf/nein.png -trim +repage -resize 150x150 -background none -gravity center -extent 256x256 "$A/x.png"
schatten "$A/x.png" "$A/kreuz.png"
for paar in bau/wohnhaus:abriss knopf/mauer:mauer_weg bau/pflaster:strasse_weg; do
    convert "$T/${paar%:*}.png" -modulate 88,45 -resize 236x236 -background none -gravity north -extent 256x256 "$A/kreuz.png" -geometry +44+46 -composite "$Z/knopf/${paar#*:}.png"
done
# Zuerst: eine goldene Eins auf dem blauen Anstrich.
convert -size 256x256 xc:black -fill white -draw 'circle 128,128 128,26' "$A/rund.png"
convert \( $T/rahmen/schild.png -gravity center -crop 200x200+0+0 +repage -resize '256x256!' -alpha off \) "$A/rund.png" -alpha off -compose CopyOpacity -composite "$A/scheibe.png"
convert "$A/scheibe.png" -fill none -stroke '#3a1d09' -strokewidth 20 -draw 'circle 128,128 128,24' -stroke '#c98a3a' -strokewidth 11 -draw 'circle 128,128 128,24' -stroke '#f6d48a' -strokewidth 3 -draw 'arc 27,27 229,229 190,300' "$A/ring.png"
convert -background none -fill '#ffd36b' -stroke '#4a2609' -strokewidth 5 -font $T/schrift/Alegreya.ttf -weight 900 -pointsize 190 label:1 -trim +repage "$A/eins.png"
convert "$A/ring.png" \( "$A/eins.png" -resize x128 \) -gravity center -composite "$Z/knopf/zuerst.png"
# Tempo: ein, zwei, drei Pfeile statt zweimal fast dasselbe.
convert $T/knopf/tempo1.png -trim +repage "$A/pfeil.png"
convert -size 256x256 xc:none \( "$A/pfeil.png" -resize x156 \) -gravity center -geometry -52+0 -composite \( "$A/pfeil.png" -resize x156 \) -gravity center -geometry +52+0 -composite "$Z/knopf/tempo15.png"
convert -size 256x256 xc:none \( "$A/pfeil.png" -resize x128 \) -gravity center -geometry -80+0 -composite \( "$A/pfeil.png" -resize x128 \) -gravity center -geometry +0+0 -composite \( "$A/pfeil.png" -resize x128 \) -gravity center -geometry +80+0 -composite "$Z/knopf/tempo2.png"
# Schön: Haus mit Blütenzweig. Das Schild stand für zwei verschiedene Dinge.
convert $T/zeit/fruehling.png -trim +repage -resize 150x150 "$A/zweig.png"
convert $T/bau/wohnhaus.png \( "$A/zweig.png" \) -gravity southeast -geometry +0+4 -composite "$Z/grund/schoen.png"
# Anbau: ein goldenes Pluszeichen. Setzling: der Baum aus dem Bild des Försters.
convert $T/knopf/schliessen.png -background none -rotate 45 -trim +repage -resize 210x210 -gravity center -extent 256x256 "$Z/knopf/anbau.png"
convert $T/bau/foerster.png -crop 112x190+10+14 +repage -trim +repage -resize 230x230 -background none -gravity center -extent 256x256 "$Z/knopf/setzling.png"
# Zu steil: ein Stück Boden, das kippt, und ein Stiefel, der rutscht.
mkdir -p "$Z/platz"
convert $T/knopf/boden.png -trim +repage -resize 190x190 -background none -rotate 27 +repage -gravity center -extent 256x256 "$A/boden.png"
convert $T/knopf/schuh.png -trim +repage -crop 100%x86%+0+0 +repage -resize 92x92 -background none -rotate 27 "$A/schuh.png"
convert "$A/boden.png" "$A/schuh.png" -gravity north -geometry +22+0 -composite "$Z/platz/hang.png"
# Die ruhigen Sprechblasen: „?“ fragt dich etwas, „…“ ist nur eine Geschichte. Das rote „!“ bleibt für das, was eilt.
convert $T/knopf/anliegen.png -crop 50x100+46+62 +repage "$A/l.png"
convert \( "$A/l.png" -flop \) "$A/l.png" +append -resize '104x212!' "$A/mitte.png"
convert -size 104x212 xc:black -fill white -draw 'roundrectangle 10,10 93,201 24,24' -blur 0x5 "$A/weich.png"
convert "$A/mitte.png" "$A/weich.png" -alpha off -compose CopyOpacity -composite "$A/flick.png"
convert $T/knopf/anliegen.png "$A/flick.png" -geometry +76+18 -composite "$A/leer.png"
# Nur innerhalb der Blase, der braune Rand bleibt der gemalte.
convert "$A/leer.png" \( $T/knopf/anliegen.png -alpha extract -morphology Erode Disk:9 -blur 0x1 \) -alpha off -compose CopyOpacity -composite "$A/innen.png"
convert $T/knopf/anliegen.png "$A/innen.png" -composite "$A/blase.png"
blase() { # Zeichen, Grad, Farbe, Rand, Strich, Höhe, Ziel
    convert -background none -font $T/schrift/Alegreya.ttf -weight 900 -pointsize "$2" -fill "$4" -stroke "$4" -strokewidth "$(($5 + 9))" label:"$1" "$A/aussen.png"
    convert -background none -font $T/schrift/Alegreya.ttf -weight 900 -pointsize "$2" -fill "$3" -stroke "$3" -strokewidth "$5" label:"$1" "$A/farbe.png"
    convert "$A/aussen.png" "$A/farbe.png" -gravity center -composite -trim +repage "$A/z.png"
    convert "$A/blase.png" "$A/z.png" -gravity center -geometry "+4$6" -composite "$Z/knopf/$7.png"
}
blase '?' 190 '#2f7fa6' '#0f2a3a' 14 -14 frage
blase '…' 210 '#8a5a2a' '#3a1d09' 6 -14 plausch
# Vorrat steigt, Vorrat fällt: dicke Pfeile, die auch mit 16 Punkten noch zwei verschiedene Dinge sind.
pfeil() { # Farbe, Glanz, Drehung, Ziel
    convert -size 256x256 xc:none -fill '#2a1206' -stroke '#2a1206' -strokewidth 44 -draw 'stroke-linejoin round polygon 128,34 218,132 164,132 164,222 92,222 92,132 38,132' \
        -fill "$1" -stroke "$1" -strokewidth 6 -draw 'stroke-linejoin round polygon 128,34 218,132 164,132 164,222 92,222 92,132 38,132' \
        -fill none -stroke "$2" -strokewidth 12 -draw 'stroke-linecap round line 128,52 60,124' -rotate "$3" "$Z/grund/$4.png"
}
pfeil '#7fc23a' '#d8f59a' 0 steigt
pfeil '#f0922c' '#ffd9a0' 180 faellt
