# Schnee und Winter

## Was es ist
Schnee bleibt auf Wiesen, Dächern und Ästen liegen. Auf dem Weg liegen Reste zwischen den Steinen. Der See friert vom Ufer her zu und taut im Frühjahr in Schollen auf.
Umfasst: Schneedecke, Fußspuren, Eis, Angellöcher und Tauwetter.

## Wo im Code
- `regeln/src/wetter.rs` bestimmt Schneehöhe, Frost und Tauwetter. `regeln/src/eis.rs` prüft die Tragfähigkeit vor Ort.
- `landschaft/src/licht.rs` gibt das Wetter ans Bild weiter. `godot/natur/schnee.gdshaderinc` stimmt den Schneeton ab, `boden.gdshaderinc` legt den Schnee auf die Wiese und `eis.gdshaderinc` auf das Eis.
- `bild/src/abdruck.rs` setzt die [Spuren](spuren.md). `bild/src/eisloch.rs` legt den dunklen Rand und die Eissplitter vor den [Fischersteg](fischerei-steg.md).

## Weitere Art hinzufügen
Für ein neues Dach bei schräger Sicht die Traufe mit dem trockenen Boden darunter vergleichen. Für neue Spuren dieselbe Strecke bei frischem Schnee, nach dem Kehren und im Tauwetter ansehen.

## Ansichten
```
herbst    | strasse          | uhr 2 14 5; trocken; warte 20; sicht 10 -40 20 45 .8
anfang    | strasse          | uhr 3 8 0; trocken; warte 15; sicht 10 -40 20 45 .8
dorf      | strasse          | uhr 3 11 2; trocken; warte 15; sicht 10 -40 20 45 .8
abend     | strasse          | uhr 3 16 2; trocken; warte 15; sicht 5 -36 100 9 .5
nacht     | strasse          | uhr 3 22 2; trocken; warte 15; sicht 5 -36 100 9 .5
regen     | strasse          | regen; warte 18; sicht 5 -36 100 9 .5
dach      | waldhuetten-holz | schneefall; warte 30; am 811 0 0 30 7 33 0
aeste     | waldhuetten-holz | schneefall; warte 30; tier reh 12 60 .57
esse      | schmiede         | uhr 1 10 1; trocken; am 810 .4 0 10 5 .3 1; bis jemand Gluehen 1500; schnee 1 1; zeichne 1; warte 120
spuren    | hand             | uhr 3 9 1; trocken; warte 900; sicht 0 -14 200 9 .8
eis       | strasse          | uhr 3 7.5 1; trocken; warte 5; bis jemand Eishacken 1200; warte 20; am 58 0 3.9 40 7 .45
schollen  | strasse          | uhr 0 12 1; trocken; warte 12; am 58 2.9 2.9 45 18 .64
schwimmer | strasse          | uhr 0 12 1; trocken; warte 12; am 58 .2 4.2 45 7 .55
fruehling | strasse          | uhr 0 12 3; trocken; warte 15; am 58 2.9 2.9 45 18 .64
```

## Bewegung
Der Fischer steigt aufs tragfähige Eis. Jeder Hieb weitet die Öffnung. Wenn im Frühjahr nur noch dünne Schollen treiben, schwimmen die beiden roten Posen frei. Bei `esse` stellt der Schneebefehl gezielt während der Arbeit das Bild um.

## Zusammenspiel
| Wann | Beobachtung | Ansicht |
|---|---|---|
| Wetter | Schnee bleibt auf der Hütte liegen, unter ihr bleibt die Erde frei | dach |
| Wind | Schnee zeichnet die Oberseiten der Zweige nach | aeste |
| Jahreszeit | Erst wird der Boden fleckig weiß, im März bleibt auf dem See noch Resteis | anfang, schollen |
| Uhrzeit | Schatten wandern über die Schneeränder am Pflaster | abend, nacht |
| Nachbarn | Das Feuerbett bleibt frei, die Spuren zeichnen sich neben den Häusern ab | esse, spuren |

## Offen
Nichts.
