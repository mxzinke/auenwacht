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

## Messungen

In [messungen](messungen) liegen die Berichte vom MacBook Air M2. Der erste mit Godot entstand vermutlich im Stromsparmodus (der Absturzbericht von Bevy aus denselben Minuten nennt ihn), bei 2940 × 1846 Punkten. Er zählt deshalb nur als Untergrenze: Dorf 32, Leute nah 43, Burg am Abend 16, Nacht 18 Bilder je Sekunde. In allen Ansichten wartet das Bild auf den Grafikchip, der Prozessor braucht zum Zeichnen 2 bis 5 ms.
