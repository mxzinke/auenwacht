# Zimmerei

`baue(Art, saat)` liefert zwei Detailstufen desselben Gebäudes. `ziere(Zier, saat)` liefert dieselben Daten für die Ausstattung. In `Art::ALLE` stehen die 31 Gebäudearten, in `Zier::ALLE` die 42 Ausstattungsvarianten. Die Bibliothek hat keine Abhängigkeiten. Alle Maße sind Meter. Die Tür weist entlang +Z, die Höhe entlang +Y. Die Winkel der Plätze sind im Bogenmaß ab +Z in Richtung +X angegeben.

## Einbindung

- Die Netze in `dreht` sind lokal um den Nullpunkt gebaut. Erst um die normierte `achse` drehen, dann um `ort` versetzen. Die Mühlenflügel und die Haspel im Stollen drehen um +Z. Bei Karren enthält jeder Eintrag eine Querachse mit zwei Rädern und dreht um +X. Der Radius für die Rollbewegung ist `ort[1]`. Beide Detailstufen teilen sich die beweglichen Netze.
- Die Saat modulo 8 bestimmt den Wohnhaustyp. Bei `Zier::Marktstand` wählt sie modulo 3 die Tuchfarbe Rot, Blau oder Ocker. `Zier::Zaun` wechselt zwischen Lattenzaun und Flechtzaun. Beide lassen sich auch direkt auswählen.
- Jedes Netz enthält einen Stoff. Die Dreiecke sind von außen gegen den Uhrzeigersinn sortiert. Für Godots ArrayMesh die letzten beiden Indizes jedes Dreiecks vertauschen.
- Die UV-Koordinaten sind in Metern angegeben. U folgt der Holzfaser und bei Stroh der Fallrichtung der Halme. Eine Kachel misst 2 m, Ziegel und Schindeln 1 m. Die Farbkarten sind sRGB, die Normalen- und Rauheitskarten linear.
- Die linearen RGB-Faktoren dürfen 1 überschreiten. Bei einer auf 0 bis 1 begrenzten Vertexfarbe RGB durch 3 teilen und im Shader wieder mit 3 multiplizieren. Alpha ist Umgebungsverdeckung.
- Ein Dreieck wird sichtbar, sobald der gelieferte Baufortschritt seine `folge` erreicht. Die drei Ecken teilen sich den Wert. Die Regeln entscheiden, wie viel Material vor Ort ist.
- Die Plätze beschreiben die Auflageflächen für Werkstücke und Waren. Nur die Schau legt dort Beispielbestände aus. Der Spielrenderer belegt die Plätze gemäß Spielstand.

## Dachdecker

`Bau::dachdecker` liefert `Some(Dachdecker)` für Wohnhaus, Gästekammer, Forsthütte, Uferhaus, Taverne, Handwerkerhaus, Bauernhof und Berghütte. Für offene Hallen, Türme, die Burg und sonstige Bauten ohne geeignete Traufe ist der Wert `None`.

- `leiter_fuss` und `leiter_kopf` liegen im Koordinatensystem des Hauses. Die Leiter lehnt mit 72° an der Traufe und ragt 60 cm darüber hinaus. `leiter(laenge)` erwartet den Abstand zwischen beiden Punkten in Metern. Lokales +Y zeigt vom Fuß zum Kopf. Für lokales +X das normierte Kreuzprodukt von Welt-+Y und Leiter-+Y nehmen. Die Leiter ist 60 cm breit, die Sprossen haben einen Abstand von 30 cm. Die Leiter als Ganzes mit Fortschritt 1 darstellen.
- Die Deckung beginnt bei 0,72 an der Traufe. Ab der zweiten Reihe ist der erste Knieplatz frei. Im Intervall `von..bis` die vier `plaetze` nacheinander nutzen. Der Index ist der ganzzahlige Anteil von `4 * (fortschritt - von) / (bis - von)`. Beim Erreichen von `bis` endet die Arbeit auf der Fläche. Bei 0,918 folgen die Firststeine oder die Reetkappe, bei 0,921 die gekreuzten Stecken.
- `Dachplatz::ort` ist der Kontaktpunkt der Knie auf der gedeckten Fläche. `blick` zeigt zum First, `neigung` ist die positive Dachneigung über der Horizontalen. Beide Winkel sind im Bogenmaß angegeben. Zum Abstieg die Plätze in umgekehrter Reihenfolge nutzen.

## Übergänge

`uebergang(Uebergang, lang, breit, saat, bahn)` baut Furt, Steg oder Bogenbrücke entlang +Z um die Mitte. `bahn(t, x)` nennt die Gehhöhe über der mittleren Uferhöhe, `t` von 0 bis 1 längs, `x` in Metern quer. Bei der Furt ist es die Oberkante der Steine.

## Burg, Markt und Lager

`burg_stufe(stufe, saat)` baut Weiler, Hofdorf, Dorf, Marktflecken und Stadt mit den Nummern 0 bis 4. Höhere Werte ergeben die Stadtburg. `baue(Art::Burg, saat)` entspricht Stufe 2. Die Grundfläche von 26 × 26 m, die Tür bei (0, 13,7) und die Plätze `tor` und `hof` bleiben beim Ausbau erhalten. Das gilt auch für je zwei Vorratsplätze für `stamm`, `bretter`, `stein` und `brennholz`. Die Lagerhölzer liegen neben der 2,90 m breiten freien Torgasse.

Auf dem Marktplatz sind sechs Positionen mit dem Namen `stand` vorgesehen. Die Winkel beginnen bei 0,6 rad und nehmen um je 1,047 rad zu. Die Händler stehen im Abstand von 5,8 m zum Brunnen. Die Modelle von `stand(sorte, saat)` stehen 0,372 m weiter innen und zeigen mit `blick` zum Brunnen. Die Regeln halten eine der sechs Richtungen für die Bühne frei. Die Sorten 0 bis 5 sind Fisch, Brot, Gemüse, Bier, Tuch und Werkzeug. Danach beginnt die Reihenfolge von vorn. Jeder Stand misst 2,4 × 1,8 m und hat einen Platz `haendler`. Die Stangen erscheinen ab 6,5 %, der Tisch ab 35,4 %, das Tuch ab 63,5 % und die Auslage ab 85,8 %. Die Ware gehört zum Stand.

| Neue Ausstattung über `ziere` | Breite × Tiefe in m | Besonderheiten |
| --- | --- | --- |
| `Handkarren` | 1,32 × 2,15 | Holmenden bei (±0,411 / 0,746 / 0,818), Achse bei z = −0,725 |
| `Ochsenkarren`, `Haendlerwagen` | 1,95 × 3,50 | Deichselende bei (0 / 0,489 / 1,474), Achsen bei z = −0,851 ± 0,585 |
| `Marktglocke`, `Marktfaehnchen` | 1,767 × 0,924 und 1,67 × 0,46 | Jeweils mit Pfosten |
| `Buehne`, `Maibaum` | 4,67 × 4,76 und 3,82 × 3,82 | Bühne mit Platz `gaukler` |
| `Lichterkette`, `Fasstisch` | 8 × 0,49 und 1,53 × 1,53 | Sieben Laternen an drei Lichtpunkten |
| `Geruest`, `Kran` | 6,1 × 2,54 und 4,88 × 2,16 | 5,22 und 6,95 m hoch |
| `Bretterstapel`, `Kalkgrube` | 3,42 × 1,36 und 2,34 × 1,76 | Platz `kalk` |
| `Zelt`, `Lagerfeuer` | 2,6 × 3,2 und 1,64 × 1,64 | Drei Zelte nach Saat modulo 3, Feuer mit Licht und Rauch |
| `Blumenzuber`, `Prellstein` | 0,82 × 0,82 und 0,4 × 0,4 | Für den Straßenrand |
| `Sandhaufen`, `Steinstapel` | 1,7 × 1,5 und 1,3 × 1 | Vorrat der Pflasterer |
| `Sitzstamm`, `Beutehaufen` | 1,9 × 0,56 und 2,24 × 1,56 | Mittig ausgerichtete Sitzfläche auf 0,51 m |

## Stadtkirche

`kirche(Kirche)` baut die Kirche auf 15 × 22 m. `Kirche::stufe` zählt die fertigen Abschnitte (0 bis 6), `krumm`, `hoch` und `gesicht` halten fest, was der Baumeister gefragt und die Herrschaft geantwortet hat. Jeder Abschnitt läuft einmal von Fortschritt 0 bis 1. Was schon fertig ist, trägt eine `folge` unter `FERTIG` und ist bei jedem Fortschritt zu sehen.

- `kirche_geruest` liefert das Gerüst des zuletzt fertigen Abschnitts als eigenes Netz. Es wird abgebaut, indem der Fortschritt von 1 auf 0 läuft. `kirche_notwand` sind die Bretter vor der offenen Seite, solange dahinter noch nichts steht.
- `tretrad()` steht bei `TRETRAD` und dreht sein Rad um +X. Wer darin läuft, steht auf der Höhe `TRITT`. `Kirche::ausleger(fortschritt)` nennt Fuß und Spitze des Kranarms und den Platz der Last am Boden, `kranlast(0..3)` sind Korb, Quader, Balken und Glocke.
- Der Turm mit Hahn misst 23,6 m, mit dem höheren Geschoss 25,4 m. Die Burg der letzten Stufe bleibt ohne Fahnen höher.
- Farbiges Glas erkennt `glas.gdshader` an der hellen Vertexfarbe.

| Dreiecke | nah | fern |
| --- | --- | --- |
| Grundstein | 5 700 | 1 100 |
| Chor | 23 600 | 3 600 |
| Langhaus | 41 000 | 5 200 |
| Turm mit Gerüst | 54 000 bis 103 000 | 6 100 bis 12 000 |
| fertig, hoher Turm | 95 300 | 10 800 |

`schau/k.sh ZIEL.jpg Kirche6:v:1:40:0:7.5:0:nacht …` zeigt einzelne Abschnitte aus der Nähe, siehe den Kopf der Datei.

## Materialflächen

Der Spielrenderer verwendet für Eisen und Erde dieselbe Textur und denselben Shader, ebenso für Pflanzen und Tuch. Solche Flächen teilen sich jetzt pro Bau ein Netz. UV und Farbe werden weiterhin pro Bauteil berechnet. Der erste verwendete Stoff gibt dem Netz seinen Namen.

Bei Saat 42 entstehen aus je einem Exemplar der 32 Gebäudearten 213 statische Netze in der Nahansicht und 188 in der Ferne. Der Spielrenderer fasst die Stoffe mit einem `Texture2DArray` zusammen. Glas hat einen eigenen Shader. Der zusätzliche Stoff `Stroh` liegt auf Schicht 8 und teilt den Zeichenaufruf der anderen undurchsichtigen Flächen.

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
schau/bild.sh --hof
schau/bild.sh --details
schau/bild.sh --platten
schau/bild.sh --wagen
GROESSE=488x362 schau/bild.sh --rundgang Bauernhof Wachturm Burg4
```

`auflager` rastet die Dreiecksflächen in 7,5 cm großen Zellen ein. Bei jedem neuen `folge`-Wert muss jede zusammenhängende Gruppe den Boden oder bereits verbaute Teile berühren. Die Prüfung umfasst beide Detailstufen mit beweglichen Teilen, alle Gebäude- und Ausstattungsarten, die Burgstufen, Marktstände, Zelte und acht Wohnhausvarianten. Sie findet größere Lücken. Kleine Fugen können innerhalb benachbarter Rasterzellen liegen.

Mit `--auge` steht die Kamera 6 m vor jeder der vier Seiten der Grundfläche auf 1,63 m Augenhöhe. Pro Seite entstehen eine Tag- und eine Nachtaufnahme. Die Optionen `--fest`, `--bauplatz` und `--lager` zeigen die Stücke in zusammenhängenden Szenen.

`--dach` zeigt die Leiter und je eine Kiste pro Knieplatz auf sechs Häusern, fünf Deckungsstände und die Dachfarben bei Sonne, im Schatten und bei Nacht.

`--hof` zeigt alle Ausbaustufen mit Beispielvorräten und die festen Marktobjekte. `--details` zeigt die Sockel am Hang, Traufen und Deckungsstände des Bauernhofs. `--platten` zeigt Schiefer, Ziegel und den Erdkeller aus je drei Winkeln. `--wagen` stellt die drei Wagen neben eine Figur aus dem Spiel. `--rundgang` erzeugt zu jedem angegebenen Modell vier Nahbilder, vier Ansichten aus Spielhöhe und ein Bild der Fernstufe.

Mit `--probe` liefert die Schau drei Blickrichtungen und Baustände bei 30, 60 und 90 Prozent für alle exportierten Modelle. Mit Namen wie `--probe Saat4 Stollen Handkarren` kann man die Auswahl einschränken. Der GLB-Export bettet die beweglichen Teile in Ruhelage ein und weist ihre Dreieckszahl separat aus.

Der Export schreibt GLB und Platzdaten nach `schau/aus`. Godot 4.8 erzeugt dort pro Gebäude vier Seitenansichten, eine Nahaufnahme, fünf Baustände, eine Tag- und eine Abendansicht und das Fernmodell. Einzelne Bauten lassen sich mit `schau/bild.sh Wohnhaus Burg` auswählen. Die Umgebungsvariable `GODOT` überschreibt den voreingestellten Programmpfad.

Die 27 Materialkarten liegen in `../godot/stoffe`. Nur zur Neuzeichnung ist `uv run stoffe.py` nötig.
