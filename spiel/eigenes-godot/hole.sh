#!/bin/bash
# Holt die Vorlagen für den Commit in COMMIT aus dem Fork und prüft sie:  hole.sh [mac|linux]       (braucht gh, angemeldet)
# Den Editor zum Backen der Shader baut der Ablauf „Shaders“ im Zweig backen, siehe LIESMICH.md.
# Sie liegen danach in ~/.cache/auenwacht-godot/eigene, und packen.sh nimmt sie.
set -euo pipefail
cd "$(dirname "$0")"
fork=unclutter-pro/godot
soll=$(cat COMMIT)
ziel=${EIGENE:-$HOME/.cache/auenwacht-godot/eigene}
# Hochgeladen wird erst ganz am Ende: Was da ist, ist fertig gebaut, auch wenn der andere Bau noch läuft oder keine Maschine fand.
lauf=$(gh run list -R $fork --workflow Templates --commit "$soll" --limit 1 --json databaseId --jq '.[0].databaseId // empty')
[ -n "$lauf" ] || { echo "Für $soll gibt es im Fork keinen Lauf: https://github.com/$fork/actions" >&2; exit 1; }
for was in ${1:-mac linux}; do
  case $was in mac) t=godot_macos_release.arm64 ;; linux) t=linux_release.x86_64 ;; *) echo "mac oder linux, nicht $was" >&2; exit 1 ;; esac
  neu=$ziel/neu-$was
  rm -rf "$neu"; mkdir -p "$neu"
  gh run download "$lauf" -R $fork -n "vorlage-$was" -D "$neu" || { rmdir "$neu"; echo "Die Vorlage für $was ist (noch) nicht da: https://github.com/$fork/actions/runs/$lauf" >&2; exit 1; }
  ./pruefe.sh "$neu" "$was"
  mv "$neu/$t" "$neu/$was.txt" "$ziel/"
  rmdir "$neu"
  echo "Liegt bereit: $ziel/$t (Lauf $lauf)"
done
