# Zimmerei

`baue(Art, saat)` liefert zwei Detailstufen desselben Gebäudes. `ziere(Zier, saat)` liefert dieselben Daten für die Ausstattung. In `Art::ALLE` stehen die 31 Gebäudearten, in `Zier::ALLE` die 24 Ausstattungsvarianten. Die Bibliothek hat keine Abhängigkeiten. Alle Maße sind Meter. Die Tür weist entlang +Z, die Höhe entlang +Y. Die Winkel der Plätze sind im Bogenmaß ab +Z in Richtung +X angegeben.

## Einbindung

- Die Netze in `dreht` sind lokal um den Nullpunkt gebaut. Erst um die normierte `achse` drehen, dann um `ort` versetzen. Die Mühlenflügel und die Haspel im Stollen drehen um +Z. Bei Karren enthält jeder Eintrag eine Querachse mit zwei Rädern und dreht um +X. Der Radius für die Rollbewegung ist `ort[1]`. Beide Detailstufen teilen sich die beweglichen Netze.
- Die Saat modulo 8 bestimmt den Wohnhaustyp. Bei `Zier::Marktstand` wählt sie modulo 3 die Tuchfarbe Rot, Blau oder Ocker. `Zier::Zaun` wechselt zwischen Lattenzaun und Flechtzaun. Beide lassen sich auch direkt auswählen.
- Jedes Netz enthält einen Stoff. Die Dreiecke sind von außen gegen den Uhrzeigersinn sortiert. Für Godots ArrayMesh die letzten beiden Indizes jedes Dreiecks vertauschen.
- Die UV-Koordinaten sind in Metern angegeben, U entlang der Holzfaser. Eine Kachel misst 2 m, Ziegel und Schindeln 1 m. Die Farbkarten sind sRGB, die Normalen- und Rauheitskarten linear.
- Die linearen RGB-Faktoren dürfen 1 überschreiten. Bei einer auf 0 bis 1 begrenzten Vertexfarbe RGB durch 3 teilen und im Shader wieder mit 3 multiplizieren. Alpha ist Umgebungsverdeckung.
- Ein Dreieck wird sichtbar, sobald der gelieferte Baufortschritt seine `folge` erreicht. Die drei Ecken teilen sich den Wert. Die Regeln entscheiden, wie viel Material vor Ort ist.
- Die Plätze beschreiben die Auflageflächen für Werkstücke und Waren. Nur die Schau legt dort Beispielbestände aus. Der Spielrenderer belegt die Plätze gemäß Spielstand.

## Prüfung

Im Verzeichnis `spiel/zimmerei` ausführen.

```sh
export PATH="$HOME/.cargo/bin:$PATH"
export CARGO_TARGET_DIR="$HOME/.cache/auenwacht-zimmerei"
cargo test
cargo run --release --example auflager
cargo run --example glb -- 42
schau/bild.sh
GROESSE=620x480 schau/bild.sh --probe
```

`auflager` rastet die Dreiecksflächen in 7,5 cm großen Zellen ein. Bei jedem neuen `folge`-Wert muss jede zusammenhängende Gruppe den Boden oder bereits verbaute Teile berühren. Die Prüfung umfasst beide Detailstufen mit beweglichen Teilen, alle Arten und die acht Wohnhausvarianten. Sie findet größere Lücken. Kleine Fugen können innerhalb benachbarter Rasterzellen liegen.

Mit `--probe` liefert die Schau drei Blickrichtungen und Baustände bei 30, 60 und 90 Prozent für alle exportierten Modelle. Mit Namen wie `--probe Saat4 Stollen Handkarren` kann man die Auswahl einschränken. Der GLB-Export bettet die beweglichen Teile in Ruhelage ein und weist ihre Dreieckszahl separat aus.

Der Export schreibt GLB und Platzdaten nach `schau/aus`. Godot 4.8 erzeugt dort pro Gebäude vier Seitenansichten, eine Nahaufnahme, fünf Baustände, eine Tag- und eine Abendansicht und das Fernmodell. Einzelne Bauten lassen sich mit `schau/bild.sh Wohnhaus Burg` auswählen. Die Umgebungsvariable `GODOT` überschreibt den voreingestellten Programmpfad.

Die 24 Materialkarten liegen in `../godot/stoffe`. Nur zur Neuzeichnung ist `uv run stoffe.py` nötig.
