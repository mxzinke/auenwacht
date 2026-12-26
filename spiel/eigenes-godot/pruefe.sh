#!/bin/bash
# Ob eine Vorlage zu COMMIT gehört und heil ist:  pruefe.sh ORDNER mac|linux
set -euo pipefail
hier=$(cd "$(dirname "$0")" && pwd)
case $2 in mac) t=godot_macos_release.arm64 ;; *) t=linux_release.x86_64 ;; esac
soll=$(cat "$hier/COMMIT")
steht() { sed -n "s/^$1 //p" "$ort/$was.txt" 2>/dev/null || true; }
ort=$1 was=$2
[ "$(steht commit)" = "$soll" ] || { echo "$ort/$t ist aus Commit »$(steht commit)«, gebraucht wird $soll. Neu holen mit eigenes-godot/hole.sh, oder STANGE=1." >&2; exit 1; }
[ "$(steht sha256)" = "$(sha256sum "$ort/$t" | cut -d' ' -f1)" ] || { echo "$ort/$t ist beschädigt: Die Prüfsumme passt nicht zu $was.txt." >&2; exit 1; }
