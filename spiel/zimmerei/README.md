# Zimmerei

`baue(Art, saat)` liefert zwei Detailstufen desselben Gebäudes. `ziere(Zier, saat)` liefert dieselben Daten für die Ausstattung. In `Art::ALLE` stehen die 31 Gebäudearten, in `Zier::ALLE` die 38 Ausstattungsvarianten. Die Bibliothek hat keine Abhängigkeiten. Alle Maße sind Meter. Die Tür weist entlang +Z, die Höhe entlang +Y. Die Winkel der Plätze sind im Bogenmaß ab +Z in Richtung +X angegeben.

## Einbindung

- Die Netze in `dreht` sind lokal um den Nullpunkt gebaut. Erst um die normierte `achse` drehen, dann um `ort` versetzen. Die Mühlenflügel und die Haspel im Stollen drehen um +Z. Bei Karren enthält jeder Eintrag eine Querachse mit zwei Rädern und dreht um +X. Der Radius für die Rollbewegung ist `ort[1]`. Beide Detailstufen teilen sich die beweglichen Netze.
- Die Saat modulo 8 bestimmt den Wohnhaustyp. Bei `Zier::Marktstand` wählt sie modulo 3 die Tuchfarbe Rot, Blau oder Ocker. `Zier::Zaun` wechselt zwischen Lattenzaun und Flechtzaun. Beide lassen sich auch direkt auswählen.
- Jedes Netz enthält einen Stoff. Die Dreiecke sind von außen gegen den Uhrzeigersinn sortiert. Für Godots ArrayMesh die letzten beiden Indizes jedes Dreiecks vertauschen.
- Die UV-Koordinaten sind in Metern angegeben, U entlang der Holzfaser. Eine Kachel misst 2 m, Ziegel und Schindeln 1 m. Die Farbkarten sind sRGB, die Normalen- und Rauheitskarten linear.
- Die linearen RGB-Faktoren dürfen 1 überschreiten. Bei einer auf 0 bis 1 begrenzten Vertexfarbe RGB durch 3 teilen und im Shader wieder mit 3 multiplizieren. Alpha ist Umgebungsverdeckung.
- Ein Dreieck wird sichtbar, sobald der gelieferte Baufortschritt seine `folge` erreicht. Die drei Ecken teilen sich den Wert. Die Regeln entscheiden, wie viel Material vor Ort ist.
- Die Plätze beschreiben die Auflageflächen für Werkstücke und Waren. Nur die Schau legt dort Beispielbestände aus. Der Spielrenderer belegt die Plätze gemäß Spielstand.

## Dachdecker

`Bau::dachdecker` liefert `Some(Dachdecker)` für Wohnhaus, Gästekammer, Forsthütte, Uferhaus, Taverne, Handwerkerhaus, Bauernhof und Berghütte. Für offene Hallen, Türme, die Burg und sonstige Bauten ohne geeignete Traufe ist der Wert `None`.

- `leiter_fuss` und `leiter_kopf` liegen im Koordinatensystem des Hauses. Die Leiter lehnt mit 72° an der Traufe und ragt 60 cm darüber hinaus. `leiter(laenge)` erwartet den Abstand zwischen beiden Punkten in Metern. Lokales +Y zeigt vom Fuß zum Kopf. Für lokales +X das normierte Kreuzprodukt von Welt-+Y und Leiter-+Y nehmen. Die Leiter ist 60 cm breit, die Sprossen haben einen Abstand von 30 cm. Die Leiter als Ganzes mit Fortschritt 1 darstellen.
- Die Deckung beginnt bei 0,72 an der Traufe. Ab der zweiten Reihe ist der erste Knieplatz frei. Im Intervall `von..bis` die vier `plaetze` nacheinander nutzen. Der Index ist der ganzzahlige Anteil von `4 * (fortschritt - von) / (bis - von)`. Beim Erreichen von `bis` endet die Arbeit auf der Fläche. Die Firststeine folgen bei 0,918.
- `Dachplatz::ort` ist der Kontaktpunkt der Knie auf der gedeckten Fläche. `blick` zeigt zum First, `neigung` ist die positive Dachneigung über der Horizontalen. Beide Winkel sind im Bogenmaß angegeben. Zum Abstieg die Plätze in umgekehrter Reihenfolge nutzen.

## Burg, Markt und Lager

`burg_stufe(stufe, saat)` baut Weiler, Hofdorf, Dorf, Marktflecken und Stadt mit den Nummern 0 bis 4. Höhere Werte ergeben die Stadtburg. `baue(Art::Burg, saat)` entspricht Stufe 2. Die Grundfläche von 26 × 26 m, die Tür bei (0, 13,7) und die Plätze `tor` und `hof` bleiben beim Ausbau erhalten.

Der Marktplatz bietet sechs freie Plätze mit dem Namen `stand`. An Markttagen setzt der Spielrenderer je ein Modell von `stand(sorte, saat)` an den angegebenen Ort und dreht es um `blick`. Die Sorten 0 bis 5 sind Fisch, Brot, Gemüse, Bier, Tuch und Werkzeug. Danach beginnt die Reihenfolge von vorn. Jeder Stand misst 2,4 × 1,8 m und hat einen Platz `haendler`. Die Stangen erscheinen ab 6,5 %, der Tisch ab 35,4 %, das Tuch ab 63,5 % und die Auslage ab 85,8 %. Die Ware gehört zum Stand.

| Neue Ausstattung über `ziere` | Breite × Tiefe in m | Besonderheiten |
| --- | --- | --- |
| `Marktglocke`, `Marktfaehnchen` | 1,767 × 0,924 und 1,67 × 0,46 | Jeweils mit Pfosten |
| `Buehne`, `Maibaum` | 4,67 × 4,76 und 3,82 × 3,82 | Bühne mit Platz `gaukler` |
| `Lichterkette`, `Fasstisch` | 8 × 0,49 und 1,53 × 1,53 | Sieben Laternen an drei Lichtpunkten |
| `Geruest`, `Kran` | 6,1 × 2,54 und 4,88 × 2,16 | 5,22 und 6,95 m hoch |
| `Bretterstapel`, `Kalkgrube` | 3,42 × 1,36 und 2,34 × 1,76 | Platz `kalk` |
| `Zelt`, `Lagerfeuer` | 2,6 × 3,2 und 1,64 × 1,64 | Drei Zelte nach Saat modulo 3, Feuer mit Licht und Rauch |
| `Sitzstamm`, `Beutehaufen` | 1,9 × 0,56 und 2,24 × 1,56 | Mittig ausgerichtete Sitzfläche auf 0,51 m |

## Materialflächen

Der Spielrenderer verwendet für Eisen und Erde dieselbe Textur und denselben Shader, ebenso für Pflanzen und Tuch. Solche Flächen teilen sich jetzt pro Bau ein Netz. UV und Farbe werden weiterhin pro Bauteil berechnet. Der erste verwendete Stoff gibt dem Netz seinen Namen.

Bei Saat 42 zählt der GLB-Export für je ein Exemplar der 31 Gebäudearten die folgenden statischen Netze. Bewegte Teile, Schatten, separate Ausstattung und weitere Zeichenläufe sind darin nicht enthalten.

| Auswahl | Nah vorher | Nah jetzt | Fern vorher | Fern jetzt |
| --- | ---: | ---: | ---: | ---: |
| 31 Gebäude | 236 | 210 | 204 | 180 |
| Wohnhaus | 9 | 8 | 8 | 7 |
| Burg Stufe 2 | 11 | 9 | 10 | 9 |
| Marktplatz | 8 | 7 | 7 | 6 |

Der zuvor dauerhaft bestückte Marktplatz ist jetzt frei. Jeder einzeln aufgestellte Marktstand ergänzt drei Flächen je Detailstufe. Vor dem Freiräumen des Platzes ergab die Zusammenlegung insgesamt 210 und 181 Netze.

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
GROESSE=620x480 schau/bild.sh --auge Wohnhaus Burg4 Stand2
schau/bild.sh --fest
schau/bild.sh --bauplatz
schau/bild.sh --dach
schau/bild.sh --lager
```

`auflager` rastet die Dreiecksflächen in 7,5 cm großen Zellen ein. Bei jedem neuen `folge`-Wert muss jede zusammenhängende Gruppe den Boden oder bereits verbaute Teile berühren. Die Prüfung umfasst beide Detailstufen mit beweglichen Teilen, alle Gebäude- und Ausstattungsarten, die Burgstufen, Marktstände, Zelte und acht Wohnhausvarianten. Sie findet größere Lücken. Kleine Fugen können innerhalb benachbarter Rasterzellen liegen.

Mit `--auge` steht die Kamera 6 m vor jeder der vier Seiten der Grundfläche auf 1,63 m Augenhöhe. Pro Seite entstehen eine Tag- und eine Nachtaufnahme. Die Optionen `--fest`, `--bauplatz` und `--lager` zeigen die Stücke in zusammenhängenden Szenen.

`--dach` zeigt die Leiter und je eine Kiste pro Knieplatz auf sechs Häusern, fünf Deckungsstände und die Dachfarben bei Sonne, im Schatten und bei Nacht.

Mit `--probe` liefert die Schau drei Blickrichtungen und Baustände bei 30, 60 und 90 Prozent für alle exportierten Modelle. Mit Namen wie `--probe Saat4 Stollen Handkarren` kann man die Auswahl einschränken. Der GLB-Export bettet die beweglichen Teile in Ruhelage ein und weist ihre Dreieckszahl separat aus.

Der Export schreibt GLB und Platzdaten nach `schau/aus`. Godot 4.8 erzeugt dort pro Gebäude vier Seitenansichten, eine Nahaufnahme, fünf Baustände, eine Tag- und eine Abendansicht und das Fernmodell. Einzelne Bauten lassen sich mit `schau/bild.sh Wohnhaus Burg` auswählen. Die Umgebungsvariable `GODOT` überschreibt den voreingestellten Programmpfad.

Die 24 Materialkarten liegen in `../godot/stoffe`. Nur zur Neuzeichnung ist `uv run stoffe.py` nötig.
