# Kleintiere

## Was es ist
Am Brunnen ruft ein Frosch, aus dem Brot springt eine Maus und nachts raschelt ein Igel am Haus. Im Sommer fliegen Bienen im Garten, am Wasser Libellen und Glühwürmchen.
Umfasst: `Zutat::{Maus, Igel, Frosch}`, Bienen und Insekten am Ufer.

## Wo im Code
- `bewegung/requisiten.py` baut die Tiere. `bild/src/requisiten.rs` bewegt sie in den Geschichten.
- `landschaft/src/beet.rs` und `godot/natur/biene.gdshader` für die Bienen.
- `landschaft/src/luft.rs` und `godot/natur/luft.gdshader` für das Ufer.

## Weitere Art hinzufügen
Für ein Tier zum Anfassen zuerst die Füße auf die Höhe null setzen. Die Geschichte gibt die Höhe von Boden, Hand oder Brunnenrand vor.

## Ansichten
```
frosch | hand          | uhr 1 11 1; trocken; geschichte 10; warte 5; sicht -1.9 -5.2 180 1.8 .47 .12
maus   | hand          | uhr 1 11 1; trocken; geschichte 8; antwort 0; ding; tempo 0; sicht 3.4 42 100 2.8 .4 .24
igel   | hand          | uhr 1 23 1; trocken; geschichte raschelt 1; antwort 0; ding; warte 10; sicht 11.1 -26.9 140 2.3 .52 -.7
bienen | garten-sommer | trocken; warte 60; am 816 6.4 -1.8 10 3.6 .5 .5
spiel  | garten-sommer | trocken; warte 60; am 811 3 0 60 36 .75
regen  | garten-sommer | regen; warte 60; am 816 6.4 -1.8 10 3.6 .5 .5
ufer   | strasse       | uhr 1 11 1; trocken; warte 20; am 58 2 2.2 70 14 .4
nacht  | strasse       | uhr 1 22 1; trocken; warte 20; am 58 2 2.2 70 14 .4
```

## Bewegung
In der Ansicht der Maus mit `tempo 1; warte 3; tempo 0` den Sprung verfolgen. Seitlich bei 17 Grad sieht man sie am Boden weglaufen.

## Zusammenspiel
| Wann | Beobachtung | Ansicht |
|---|---|---|
| Sommer | Die Bienen pendeln zwischen den Fluglöchern und dem Beet | bienen |
| Regen | Rund um die Körbe bleibt es ruhig | regen |
| Nacht | Über dem Ufer leuchten gelbe Punkte | nacht |
