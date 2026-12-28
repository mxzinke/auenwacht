# Wiese und Kraut

## Was es ist
Alles, was zwischen den Bäumen wächst: Halme und Grasbüschel, Gänseblümchen, Butterblumen, Mohn, Samenstände, Farn, Büsche, Schilf und Seerosen am Ufer, im Herbst Pilze.
Umfasst: `kraut.rs`, `saat.rs`, `halm.gdshader`, `kraut.gdshader`, `wiese.gdshaderinc`, die gemalten Blumen in `boden.gdshaderinc`. Heubüschel gehören zum Wald, Beete zum Hof, Seegrund und Wellen zum Wasser.

## Wo im Code
- Form: `form()` in `landschaft/src/kraut.rs`, je Art ein Netz, dazu `pilze()`. Nah stehen Halme, weiter weg dieselbe Wiese aus Karten.
- Wo was steht: `landschaft/src/kraut/saat.rs`, gewürfelt aus dem Tal und nicht aus der Uhr. Büsche kommen aus `regeln/src/dickicht.rs`, weil Leute darum herumgehen. Pilze stehen im Wald am Fuß jedes fünften Baumes.
- Was plattliegt: `Boden::druecken()` in `landschaft/src/boden.rs`. Unter Häusern, Kisten, Bühne und Feuern wächst kein Halm hoch.
- Was blüht: `BLUEHT` und `blueht()` in `wiese.gdshaderinc`, für Karten und gemalte Blumen am Boden dieselbe Tabelle. Dort auch `grashoch()` und `zertreten()`.
- Farbe, Laub und Winter der Karten: `kraut.gdshader`. `reiser()` sind die kahlen Zweige der Büsche, `HUETE` und `STIELE` die Pilze.
- Bilder: `blatt.png` (Nummer 7 bis 15 sind Kraut, 0 bis 3 Büsche) und `reisig.png`.

## Weitere Art hinzufügen
- Blume: eine Zeile in `WIESENARTEN` (Art, Bildnummer, Breite, Höhe) und eine in `BLUEHT` (Anfang, voll, welkt, vorbei; das Jahr läuft von 0 bis 1 ab dem 1. März). Danach `mai`, `wiese` und `winter` ansehen.
- Pilz: eine Farbe in `HUETE`, eine in `STIELE`, `PILZSORTEN` um eins höher. Danach `pilze`.

## Ansichten
```
wiese        | hand | uhr 1 10 1; trocken; warte 12; sicht -75 0 200 7 .35
hoch         | hand | uhr 1 10 1; trocken; warte 12; sicht -78 0 160 38 .75
anger        | hand | uhr 1 10 1; trocken; warte 12; sicht -5 -6 200 5 .5
ufer         | hand | uhr 1 10 1; trocken; warte 12; sicht 72 7 240 8 .4
rosen        | hand | uhr 1 10 1; trocken; warte 12; sicht 80 20 60 9 .5
maerz        | hand | uhr 0 11 0; trocken; warte 12; sicht -75 0 200 7 .35
ufermaerz    | hand | uhr 0 11 0; trocken; warte 12; sicht 72 7 240 8 .4
mai          | hand | uhr 0 11 2; trocken; warte 12; sicht -75 0 200 7 .35
herbst       | hand | uhr 2 11 1; trocken; warte 12; sicht -75 0 200 7 .35
pilze        | hand | uhr 2 11 1; trocken; warte 12; sicht 70 -8 200 2.5 .4
uferherbst   | hand | uhr 2 11 2; trocken; warte 12; sicht 72 7 240 8 .4
spaetherbst  | hand | uhr 2 12 3; trocken; warte 12; sicht -75 0 200 7 .35
reif         | hand | uhr 2 12 3; trocken; warte 12; schnee .3; sicht -75 0 200 7 .35
winter       | hand | uhr 3 11 2; trocken; warte 12; schnee; sicht -75 0 200 7 .35
uferwinter   | hand | uhr 3 11 2; trocken; warte 12; sicht 72 7 240 8 .4
regen        | hand | uhr 1 8 1; regen; warte 12; sicht -75 0 200 7 .35
sturm        | hand | uhr 1 8 1; gewitter; wind 2.2 90; warte 12; sicht 72 7 240 8 .4
nacht        | hand | uhr 1 23.5 1; trocken; warte 12; sicht 72 7 240 8 .4
feuer        | johanni-regen | wind; lauf 40; sicht 1.94 -20.38 210 7 .5 .4
```
Den Stand `johanni-regen` macht das Blatt [fest-sommer.md](fest-sommer.md).

## Bewegung
- Halme, Kraut und Schilf biegen sich mit dem Wind, die Böe läuft sichtbar über die Wiese. Seerosen heben sich mit dem Wasser und treiben ein wenig hin und her.
- Wer durchs Gras geht, tritt es zur Seite und nach unten, bis 26 m vor der Kamera, für die 16 nächsten Menschen und Tiere. Hinter ihm steht es wieder auf.
- Im Herbst verlieren die Büsche Blatt für Blatt, im Frühling treiben sie ebenso aus. Dabei gehen einige Büschel ganz, ein kahler Busch ist lichter. Farn rollt sich auf und liegt im Winter braun am Boden.
- Pilze stehen still. Sie sind steif.

## Zusammenspiel
| | Antwort | Ansicht |
|---|---|---|
| Wetter | Regen drückt Halme und Kraut um ein Siebtel nach unten und macht sie dunkler. Reif beginnt an den Spitzen. Schnee deckt Niedriges zu, liegt auf den Zweigen der Büsche, das Schilf ragt heraus | regen, reif, winter, uferwinter |
| Wind | Biegt alles außer Pilzen, bei Sturm liegt das Schilf schräg | sturm |
| Jahreszeit | März: Gras kurz, Büsche kahl. Bald danach Butterblumen, dann Weißdorn, Gänseblümchen, im Sommer Mohn, Samenstände und Seerosen. Herbst: bunte Büsche, brauner Farn, Pilze, dunkle Kolben. Winter: Kolben werden wollig | maerz, mai, wiese, herbst, pilze, uferherbst |
| Uhrzeit | Nur das Licht ändert sich | nacht |
| Nachbarn | Am Weg wird das Gras kürzer und hört auf, unter Häusern, Festdingen und Feuern liegt es platt | anger, feuer |

Aufwand, `passe` in 2560x1664 auf dem Entwicklungsrechner, Spalte »Chip«, erst ohne, dann mit dieser Fassung der Shader: Wiese nah 141 und 130 bis 139 ms, Dorf 130 und 126 bis 138, Sommerufer 194 und 189, alles im Rahmen der Schwankung. Am Winterufer und bei kahlen Büschen wuchs die Summe der Schritte von 112 auf 124 und von 124 auf 137 ms, weil man durch die Zweige den Boden dahinter sieht. Vorher standen dort Laubkugeln. Deshalb verliert ein kahler Busch vier von zehn Büscheln. Der teuerste Blick bleibt das Sommerufer.

## Offen
- Gänseblümchen und Seerosen bleiben nachts offen. Vorschlag: in `kraut.gdshader` die Blüte mit dem Sonnenstand schließen.
- Büsche wachsen manchmal um einen Birkenstamm herum (Ansicht `pilze`). Den Platz bestimmt `dickicht.rs`, eine Änderung dort ändert auch die Wege der Leute.
- Wird ein Baum gefällt, bleiben seine Pilze stehen.
- Die kleinsten Blumen sind auf den Boden gemalt und aus der Nähe flach (Ansicht `anger`).
