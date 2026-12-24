# Zimmerei

`baue(Art, saat)` liefert zwei Detailstufen desselben Gebäudes. Die Bibliothek hat keine Abhängigkeiten. Alle Maße sind Meter. Die Tür weist entlang +Z, die Höhe entlang +Y. Die Winkel der Plätze sind im Bogenmaß ab +Z in Richtung +X angegeben.

## Einbindung

- Jedes Netz enthält einen Stoff. Die Dreiecke sind von außen gegen den Uhrzeigersinn sortiert. Für Godots ArrayMesh die letzten beiden Indizes jedes Dreiecks vertauschen.
- Die UV-Koordinaten sind in Metern angegeben, U entlang der Holzfaser. Eine Kachel misst 2 m, Ziegel und Schindeln 1 m. Die Farbkarten sind sRGB, die Normalen- und Rauheitskarten linear.
- Die linearen RGB-Faktoren dürfen 1 überschreiten. Bei einer auf 0 bis 1 begrenzten Vertexfarbe RGB durch 3 teilen und im Shader wieder mit 3 multiplizieren. Alpha ist Umgebungsverdeckung. Die Schau korrigiert zusätzlich die sRGB-Umrechnung des GLB-Imports.
- Ein Dreieck wird sichtbar, sobald der gelieferte Baufortschritt seine `folge` erreicht. Die drei Ecken teilen sich den Wert. Die Regeln entscheiden, wie viel Material vor Ort ist.
- Die Plätze beschreiben die Auflageflächen für Werkstücke und Waren. Nur die Schau legt dort Beispielbestände aus. Der Spielrenderer belegt die Plätze gemäß Spielstand.

## Prüfung

Im Verzeichnis `spiel/zimmerei` ausführen.

```sh
export PATH="$HOME/.cargo/bin:$PATH"
export CARGO_TARGET_DIR="$HOME/.cache/auenwacht-zimmerei"
cargo test
cargo run --example glb -- 42
schau/bild.sh
```

Der Export schreibt GLB und Platzdaten nach `schau/aus`. Godot 4.8 erzeugt dort pro Gebäude vier Seitenansichten, eine Nahaufnahme, fünf Baustände, eine Tag- und eine Abendansicht und das Fernmodell. Einzelne Bauten lassen sich mit `schau/bild.sh Wohnhaus Burg` auswählen. Die Umgebungsvariable `GODOT` überschreibt den voreingestellten Programmpfad.

Die 24 Materialkarten liegen in `../godot/stoffe`. Nur zur Neuzeichnung ist `uv run stoffe.py` nötig.
