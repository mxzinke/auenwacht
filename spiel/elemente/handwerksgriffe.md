# Handwerksgriffe

## Was es ist
Wer in einer Werkstatt arbeitet, tut es Griff für Griff: Der Schmied zieht am Balg, schlägt aufs glühende Eisen und löscht es ab, die Bäckerin knetet, formt und schiebt ein, der Brauer rührt und schöpft, der Hauer bricht Stein aus der Wand. Die Hände liegen am Werkzeug, das Werkzeug trifft das Werkstück, und genau dann fliegen Funken, Staub oder Wasser und klingt der Schlag.
Die Häuser, ihre Geräte und Abläufe haben eigene Blätter (schmiede, backstube, braukeller-keller, muehle, salzerei, saege, steinbruch, stollen, handwerkerhaus). Hier steht, was allen gemeinsam ist.
Umfasst: `Haltung::{Gluehen, Schmieden, Abschrecken, Kneten, Aufnehmen, Einschiessen, Ausbacken, Abschieben, Einmaischen, Abfuellen, Brechen, Haspeln, Saegen, Hacken, Scheren, Schmieren, Dreschen, Gabeln, Weben, Naehen, Schustern}`

## Wo im Code
| Datei | Was |
|---|---|
| `regeln/src/werk.rs` | `griffe()`: welcher Griff wann, wo und wie lange. `arbeitspause()` in `not.rs` legt die Pause davor |
| `bild/src/leute/haltung.rs` | welche Bewegung zu welchem Griff gehört, auch je Werkstatt (»brechen« am Fels, »brechen_halde« am Erzhaufen) |
| `bewegung/arbeit.py` | die Bewegungen. `ARBEIT` nennt je Clip Dauer, Gerät und die Sekunden, in denen es trifft |
| `bild/src/leute/ablauf.rs` | `treffer()`: macht aus diesen Sekunden einen Schlag mit Ort und Namen (»amboss«, »fels«, »maische«) |
| `bild/src/wirkung.rs`, `ton.rs` | was bei diesem Namen fliegt und klingt. `umfeld()`: was dauernd fliegt (Mehlstrahl, Schwaden, Glut), `hoefe()`: was dauernd klingt |
| `bild/src/gewerk.rs` | was sich am Werkstück ändert: Teig, Laibe, Maische, Tuch, Balg |
| `bild/src/leute/geraete.rs`, `handgriffe.rs` | was in den Händen liegt. Das Eisen hängt an der Hand mit der Zange, nicht am eigenen Knochen |

Zusammen ändern: der Ort des Treffers in `arbeit.py`, in `ablauf.rs` und die Form in `zimmerei`. `bewegung/pruefen.py` misst einige davon nach.

## Weitere Art hinzufügen
1. Ein Zweig in `arbeit()` (`arbeit.py`) und eine Zeile in `ARBEIT` mit den Treffern, der Winkel des Geräts in der Hand in `bewegung.py`, eine Zeile in `PRUEFUNG.md`. `werkzeug/figuren` bricht ab, wenn eine Hand nicht hinkommt, ein Gelenk zu weit knickt oder ein Fuß rutscht.
2. Eine Zeile in `haltung.rs`, der Schritt in `griffe()`.
3. Name des Schlags in `laut()`, dazu je ein Eintrag in `wirkung.rs` und `ton.rs`.
Danach eine Bildreihe drehen, siehe Ansichten.

## Ansichten
Alle Werkstätten beieinander hat der Stand `feuer-werk` in der Ablage unter `briefe/staende` (Schmiede 811, Braukeller 812, Mühle 813, Salzerei 814, Steinbruch 817, Säge 822). Backstube: 810 in `salzerei`.
```
schmieden   | feuer-werk | uhr 1 9 1; trocken; warte 6; bis @811 Schmieden 900; zeichne 1; am 811 .2 .9 -60 1.9 .3 .05; warte 45
abschrecken | feuer-werk | uhr 1 9 1; trocken; warte 6; bis @811 Abschrecken 900; am 811 .8 .2 10 1.9 .35 -.1; zeichne 1; warte 60
abfuellen   | feuer-werk | uhr 1 9 1; trocken; warte 6; bis @812 Abfuellen 900; am 812 -.5 .8 -20 2.4 .4 -.2; zeichne 1; warte 45
absacken    | feuer-werk | uhr 1 9 1; trocken; warte 6; bis @813 Abfuellen 900; am 813 3.1 2 60 1.8 .3 -.1; zeichne 1; warte 45
brechen     | feuer-werk | uhr 1 9 1; trocken; warte 6; bis @817 Brechen 900; lauf 12; am 817 -2.4 1.4 90 6 .9 0
ausbacken   | salzerei   | uhr 1 9 2; trocken; warte 6; bis @810 Ausbacken 900; am 810 .1 2.3 55 3 .35 .1; warte 45
abschieben  | salzerei   | uhr 1 9 2; trocken; warte 6; bis @810 Ausbacken 900; am 810 .6 2.3 25 3.4 .35 .1; warte 180
erz         | stollen-haspel | neu; ohne; bis @810 Brechen 900; zeichne 1; am 810 2.1 2.9 90 3.4 .25 .3; warte 105
weben       | handwerkerhaus | uhr 2 10 1; warte 12; lauf 30; bis jemand Weben 1500; lauf 8; am handwerkerhaus .3 6 -20 3 .2 .3; warte 45
winter      | feuer-werk | uhr 3 10 2; schneefall; warte 60; bis @811 Schmieden 900; am 811 .6 1.6 25 5 .4 .3
spiel       | feuer-werk | uhr 1 9 1; trocken; warte 6; bis @817 Brechen 900; am 817 -1 1 60 34 .8
```
Ein Bild zeigt den Takt nicht. Bildreihe: `… bis @811 Schmieden 900; zeichne 1; am …; warte 2; zusehen 2.9 .24 PFAD`. Für Strahl und Schwaden `zusehen 1.1 .1`, sonst liegen zwischen zwei Bildern zu wenige Teilchen. Das Haus wird für `bis @HAUS` versorgt.
`bis` springt in der Zeit, der Körper federt danach rund eine halbe Sekunde nach (die Bäckerin lehnt sich weit zurück, eine Hand ist neben dem Stiel). Im laufenden Spiel gibt es das nicht. Darum erst nach `warte 45` (Bilder, 30 je Sekunde) urteilen.

## Bewegung
- Hammer 3 Schläge in 2,8 s, Hacke und Axt ein Schlag in 2,6 und 4,7 s, Rühren eine Runde in 2,9 s, Weben zwei Würfe in 4,4 s. Dazwischen steht nie jemand starr: Rumpf und Kopf gehen mit.
- Am Webstuhl geht der Litzenstab mit jedem Wurf 6 cm vor oder zurück, die fertige Bahn wandert auf den Baum.
- Der Faden des Schneiders spannt sich zwischen Naht und Nadel.
- Der Brotschieber senkt sich auf Tisch und Ofensohle, fährt flach unter die Laibe und kippt sie in die Körbe.
- Still steht der Bottichrand unter der linken Hand des Brauers: Sie stützt sich auf und gleitet mit.

## Zusammenspiel
| | Antwort | Ansicht |
|---|---|---|
| Wetter | Unter Dach und im Steinbruch wird weitergearbeitet, mancher mit Kapuze. Vor dem Handwerkerhaus packen alle ein | winter |
| Wind | Dampf und Mehlstaub treiben mit, der Mehlstrahl fällt gerade | abschrecken |
| Jahreszeit | Kleidung. Gedroschen wird ab Herbst, geschoren im Frühling | winter |
| Uhrzeit | Arbeit bis zum Feierabend, am Abend vor dem Markt schmiedet einer länger. Glühendes Eisen leuchtet, siehe schmiede | schmieden |
| Nachbarn | Zwei am selben Platz halten vor der Arbeit einen Schwatz und drehen sich danach wieder zum Werkstück | brechen |

## Offen
- Salzerei, Schöpfen: Die Kelle kommt leer aus dem Trog, die Fische liegen mit einem Mal im Korb. Vorschlag: ein Fisch als zweites Gerät an der Kelle, `Salztisch` zählt mit den Treffern hoch.
- Stollen, Haspel am Schacht: Die rechte Hand löst sich beim Umgreifen mit offenen Fingern von der Sprosse. Vorschlag: »haspeln« in `arbeit.py`, Finger erst nach dem Loslassen öffnen.
- Schmiede: Am Schleifstein arbeitet niemand (siehe schmiede).
- Glühendes Eisen wirft kein Licht auf Hand und Schürze. Vorschlag: im Shader der Figur eine Farbe je Person, keine Lampe.
