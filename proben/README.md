# Probeszenen

Dasselbe Dorf zweimal, um die Technik für den Neubau zu wählen: in [Bevy](bevy) (alles in Rust) und in [Godot](godot) mit Regeln in Rust. Häuser, Bäume, Leute und Bewegungen kommen in beiden aus denselben Dateien. Was entschieden werden soll, steht in Etappe 0 des [Fahrplans](../docs/FAHRPLAN.md).

| Befehl | Wirkung |
|---|---|
| `GPU= node proben/ausfuhr/lauf.mjs` | holt Formen und Bilder aus dem alten Spiel nach `proben/gut` (braucht `npx vite --port 5201`) |
| `proben/godot/einlesen.sh` | lässt Godot sie einlesen |
| `proben/bauen.sh [bevy\|godot]` | baut für diesen Rechner |
| `proben/bild.sh bevy --bild /tmp/b- dorf nacht 17.5` | Bilder ohne Bildschirm |
| `proben/bild.sh godot --messen /tmp/g.json` | Messung ohne Bildschirm |
| `proben/mac/bauen.sh [bevy\|godot]` | baut unter Linux für Apple Silicon |
| `proben/packen.sh` | packt alles für Mac und Linux |

Die Schrift im Menü ist [DejaVu Sans](https://dejavu-fonts.github.io/License.html).
