# Bach und Fluss

## Was es ist
Vom Hang fließt der Bach in seinem Bett ins Tal. An der Flachstelle des Flusses schäumt das Wasser zwischen den Trittsteinen.
Umfasst: `laeufe`, `bach`, `stroemung`, `wasser` und die Ufer am Übergang.

## Wo im Code
- `landschaft/src/boden.rs` zeichnet den Bach und gibt dem Fluss die Strömung mit. `landschaft/src/gelaende.rs` legt die Wasserfläche an.
- `godot/natur/bach.gdshader` und `wasser.gdshaderinc` bewegen die Wellen. In alten Tälern ohne Bachbett malt `boden_gemalt.gdshader` den Bach auf die Wiese.
- `landschaft/src/obst.rs` hält die Obstbäume von Bach und Ufer frei. Den Anschluss der Wege beschreibt [Brücken und Furten](bruecke-furt.md).

## Weitere Art hinzufügen
Bei einer weiteren Strömung die Richtung am Ufer und in der Mitte prüfen. Die Wellen an festen Weltorten ablesen und mit der Strömung versetzen. Dreht man die ganzen Koordinaten mit, entstehen in Kurven weitab der Talmitte lange Streifen.

## Ansichten
```
steg     | bruecke-hand | uhr 1 11 1; trocken; warte 12; sicht -29.5 10.5 150 8 .3
ufer     | bruecke-hand | uhr 1 11 1; trocken; warte 12; sicht -27.8 12.5 55 9 .72 -.45
abend    | bruecke-hand | uhr 1 19 1; trocken; warte 28; sicht -29.5 10.5 110 29 .75
nacht    | bruecke-hand | uhr 1 23 1; trocken; warte 18; sicht -29.5 10.5 40 8 .4
regen    | bruecke-hand | regen; warte 24; sicht -29.5 10.5 40 11 .5
winter   | bruecke-hand | uhr 3 12 2; schnee 1 1; warte 18; sicht -29.5 10.5 40 11 .5
obst     | furt-hand    | uhr 1 11 1; trocken; warte 12; sicht -29.8 10.2 8 7 .35
fluss    | furt-ochse   | uhr 1 11 1; trocken; warte 12; sicht 28 23 95 17 .46
steine   | furt-ochse   | uhr 1 11 1; trocken; warte 12; sicht 26.8 23 125 9 .4
streife  | ring         | tempo 0; lauf 10.5; licht 19; warte 12; nah 152 6 260 .78
```

## Bewegung
Der Schaum treibt mit der Strömung durch die Kurve. Der Ochse zieht den Karren neben den Trittsteinen durch die Furt. In den vier Bachläufen von `bruecke-hand` steigt die Wasserlinie in Fließrichtung an keiner Stelle an.

## Zusammenspiel
| Wann | Beobachtung | Ansicht |
|---|---|---|
| Wetter | Im Regen verliert das Wasser den Sonnenglanz | regen |
| Wind | Schilf wiegt sich am Rand der Strömung | fluss |
| Jahreszeit | Schnee säumt den offenen Bach | winter |
| Uhrzeit | Das Ufer liegt abends im Schatten des Stegs | abend, nacht |
| Nachbarn | Das Obst steht neben den Trittsteinen am trockenen Ufer | obst |

## Offen
Im alten Tal `ring` führt der Weg von Wache 152 bei (42,5 / 4,3) durch den gemalten Bach. Dort gibt es keinen Übergang. Auch die Dorfbewohner nehmen solche Wege. Die Wegsuche liegt in den Regeln.
