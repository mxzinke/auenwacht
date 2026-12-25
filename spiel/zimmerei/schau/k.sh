#!/bin/bash
# Bilder der Kirche:  k.sh ZIEL Kirche6:v:1:44 …   Modell:Blick:Fortschritt:Abstand[:x:y:z[:nacht]]
cd "$(dirname "$0")"; z=$1; shift; rm -f aus/k-*.png
GROESSE=${GROESSE:-900x700} ./bild.sh --kirche "$@" 2>&1 | grep -iE "error" | head
l=(); for a in "$@"; do IFS=: read -r m b f _ <<< "$a"; l+=("aus/k-$m-$b-${f/./}.png"); done
[ -n "$z" ] && montage "${l[@]}" -tile ${SPALTEN:-3}x -geometry ${KLEIN:-660x513}+2+2 "$z"
