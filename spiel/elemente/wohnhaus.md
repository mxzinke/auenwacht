# Wohnhaus

## Was es ist
Das Fachwerkhaus einer Familie in acht Gesichtern: mit Giebel oder Traufe zur Straße, ein oder zwei Stock hoch, mit Eckturm, Erkerturm, Balkon, Gaube, Zwerchhaus, Vordach oder Anbau. Davor Bank und Stufen, daneben Beet, Holzstoß, Hühnerstall oder Hundehütte.
Umfasst: `Art::Wohnhaus`, `Zier::{Huehnerstall, Hundehuette}`, `Zeug::{Huehnerstall, Hundehuette}`

## Wo im Code
- Gesichter: Tabelle `plan()` in `zimmerei/src/haus.rs`, `haus()` darunter baut danach. Welches ein Haus bekommt, rechnet `Bau::gesicht()` in `regeln/src/bauen.rs` aus `saat`: Es ist nicht `saat % 8`.
- Türme: `zimmerei/src/ecke.rs`. `mit_durchlass` schneidet das Dach dort aus, wo der Turm steht, `Durchlass::traufe` hebt den Kegel über die Dachschräge, `bleikragen` schließt die Fuge. Das Blei am Schornstein kommt vom Dach (`dach.rs`). `treppenturm` steht am Boden, `haengend` hängt an der Ecke. Die Stuben darin sind `turm::stube`, wie an Burg, Kirche und Mauer.
- Wände, Fenster, Läden, Balkon, Blumenkasten, Türblatt, Flur: `zimmerei/src/fachwerk.rs`. Eine Wand neben einem Turm heißt `wand.turm(seite)` und lässt dort den Laden weg.
- Dach: `zimmerei/src/dach.rs`, Leiter und Dachdecker `dachdecker.rs` und Tabelle `DAECHER` in `regeln/src/bauen/dach.rs`. Wer die Dachform ändert, macht `das_dach_steht_wie_gezeichnet` in `bild` rot und trägt die neuen Zahlen ein.
- Schneerollen an der Traufe: `zimmerei/src/schnee.rs`. Am Eckturm hören sie auf, weil `Durchlass::davor` dort auch den schmalen Streifen Dach vor den Außenseiten wegnimmt.
- Efeu: `efeu()` in `haus.rs`, seine Bewegung im Vertex-Teil von `godot/shader/haus.gdshader` (`UV.x` ab 1800, markiert von `Werk::wehend`).
- Hühnerstall und Hundehütte: `huette()` in `zimmerei/src/zier.rs`, ihr Platz in `hof_roh` in `regeln/src/hof.rs`.
- Tür auf und zu, wer hindurchgeht: `bild/src/tuer.rs`. Licht, Rauch, Blüte: `bild/src/haeuser.rs`. Besen, Kranz, Fass, Leiter: `bild/src/spuren.rs`.
- Wo der Eckturm im Weg steht: `Bau::beiwerk` in `regeln/src/dickicht.rs`, wo die Ware vor dem Haus liegt: `Bau::stapel`.

## Weitere Art hinzufügen
Ein anderes Aussehen ist eine Zeile in `plan()`: Farben, Dachneigung `k`, Sockel und die Schalter `quer`, `zwei`, `balkon`, `eck`, `gaube`, `zwerch`, `vordach`. Es sind genau acht Gesichter. Für ein neuntes die 8 in `haus.rs`, `Bau::gesicht` und `form.rs` in `bild` ändern, dann aber wechseln Häuser in alten Dörfern ihr Gesicht.
Bekommt ein Gesicht einen Turm am Boden (`Eck::Turm`), gehört es auch in `Bau::eckturm`, sonst laufen Leute hindurch. `der_eckturm_steht_auch_in_den_regeln` merkt das. Danach alle Ansichten ansehen, dazu `cargo test` in `zimmerei`: `lod` zählt die Dreiecke, höchstens 28 700 je Haus.

## Ansichten
Den Stand mit allen acht Gesichtern frei nebeneinander macht
`cargo run --profile schnell -p regeln --example wohnhaeuser -- hand.json wohnhaus.json`, er sagt auch, welche Nummer welches Gesicht hat. `BAU=0.5` davor stellt sie halb gebaut hin.
```
eckturm  | wohnhaus | uhr 1 11 1; trocken; warte 12; am 810 2.8 3.6 45 9 .3 3.1
blau     | wohnhaus | uhr 1 11 1; trocken; warte 12; am 830 0 0 30 26 .7
erker    | wohnhaus | uhr 1 11 1; trocken; warte 12; am 840 2.8 3.6 45 9 .3 3.6
tuer     | wohnhaus | uhr 1 11 1; trocken; warte 12; am 815 0 4.6 20 8 .15 .9
stall    | wohnhaus | uhr 1 11 1; trocken; warte 12; am 810 -3.7 -7.5 200 6 .3 .3
sturm    | wohnhaus | uhr 1 8 1; gewitter; wind 2.2 90; warte 12; am 825 1.5 4.4 20 5 .15 .8
schnee   | wohnhaus | uhr 3 11 2; trocken; warte 12; am 830 0 0 330 13 .6 5.1
nacht    | wohnhaus | uhr 0 22 1; trocken; warte 12; am 810 0 0 40 22 .5 3.1
fern     | wohnhaus | uhr 1 11 1; trocken; warte 12; am 840 0 0 20 92 .6
```

## Bewegung
- Die Tür geht in einer Drittelsekunde auf und in gut einer halben zu, solange jemand auf den Stufen oder im Rahmen ist. Das Blatt schwingt nach innen, dahinter ist ein Flur gemalt, bei Licht im Haus warm.
- Efeu und Blumenkästen zittern, je stärker der Wind, desto mehr. Über das Efeu laufen die Böen nach oben.
- Rauch aus dem Schornstein, wenn geheizt wird, im Sommer nur abends zum Kochen.
- Läden, Kranz, Laterne und der Schieber am Hühnerstall stehen still. Die Läden sind eingehakt.

## Zusammenspiel
| | Antwort | Ansicht |
|---|---|---|
| Wetter | Regen macht Ziegel, Putz und Holz dunkler. Schnee liegt auf Dach, Kegel, Stufen, Geländer und Bank, an der Traufe eine Rolle mit Eiszapfen, unter dem Dach keiner. Um den warmen Schornstein liegt er dünner | sturm, schnee |
| Wind | Efeu, Blumen und Rauch | sturm |
| Jahreszeit | Blumenkästen blühen und sind im Winter fast leer, der Kranz an der Tür wechselt, Besen oder Schneeschippe. Efeu bleibt grün | schnee |
| Uhrzeit | Abends Licht in allen Fenstern, auch in den Turmschlitzen, und die Laterne an der Tür. Nachts brennt es schwächer, wie sehr, ist je Haus verschieden | nacht |
| Nachbarn | Steht ein Haus dicht daneben, zieht sich der Dachüberstand ein (`Bau::schmiege` in `zimmerei`). Obstbäume halten Abstand vom Eckturm, Leute gehen um ihn herum | blau |

Kosten: mit `passe` bei 2560x1664 abwechselnd gegen den Stand davor gemessen, Stand `wohnhaus`, »Chip«, fünf bis acht Spiele nebenher: 175 und 174 statt 177 und 191 ms vor dem Haus, 127 und 127 statt 109 und 140 in der Gasse, 145 und 142 statt 136 und 143 von weitem, kein klarer Unterschied.

Turmstuben, Turmringe und die Türen gehören auch anderen: Was hier in `turm.rs`, `werk.rs` (`kranz`) und `tuer.rs` geändert wird, sieht man an Burg, Mauer, Kirche, Mühle, Gasthaus und Herberge.

## Offen
- Taverne und Herberge, `haengeturm` in `dorf.rs` und `gasthof.rs`: Dort läuft das Dach noch durch das Türmchen, wie es beim Wohnhaus war. Vorschlag: das Dach in `ecke::mit_durchlass` bauen und `haengend` statt `haengeturm` nehmen.
- Balkon: Hinter ihm ist ein Fenster, keine Tür. Vorschlag: `rundfenster` bis zum Boden ziehen.
- Zweistöckig mit Balkon: Dessen Knagge steht vor der Ecke des Fensters oder dem Laden darunter. Vorschlag: in `fachwerk::balkon` die Knaggen auf die Ständer der Wand setzen.
- Der Flur hinter der Tür ist auf die Öffnung gemalt, denn gleich dahinter hängt noch das geschlossene Blatt. Für echte Tiefe müsste es aus dem Hausnetz heraus.
