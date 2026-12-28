# Hühner und Krähen

## Was es ist
Hennen laufen auf den Höfen, beim Bauern auch Hahn und Küken. Krähen suchen auf dem Markt und an den Äckern nach Futter.
Umfasst: `Sorte::{Huhn, Kraehe}`, Hahn und Küken.

## Wo im Code
- `bewegung/tierwesen.py` und `bewegung/tiere.py` für Federn, Flügel und Gang.
- `bild/src/tiere/bestand.rs` für die Höfe und den Markt, `wesen.rs` für Picken, Flattern und Flug.
- `wege.rs` kennt die Wände in der Nähe, `zuflucht.rs` die Schlafbäume.

## Weitere Art hinzufügen
Für eine andere Größe zuerst `Wuchs` in `sorte.rs` und die zugehörigen Bewegungen in `tiere.py` prüfen.

## Ansichten
```
henne   | hand   | uhr 0 11 3; trocken; warte 40; sicht 0 0 0 12 .8; tier huhn 2.4 80 .45
kueken  | hand   | uhr 0 11 3; trocken; warte 40; sicht -44.86 10.44 0 3 1.15 -.52
hof     | hand   | uhr 0 11 3; trocken; warte 40; sicht 0 0 10 34 .8
regen   | hand   | regen; warte 70; sicht -44.86 10.44 0 6 .8
nacht   | hand   | uhr 1 23 1; trocken; warte 160; sicht -44.86 10.44 0 6 .8
kraehe  | winter | neu; sicht -20.2 23.2 45 11 .95 5; warte 121; tempo 0
```

## Bewegung
Vor dem Abheben läuft die Krähe kurz an. Auf dem Weg über die Häuser prüft sie die Dachhöhe voraus. Sie steigt vor dem First und nimmt für den Sinkflug Tempo heraus. Ein Ziel im Haus verlegt sie auf freien Grund.

## Zusammenspiel
| Wann | Beobachtung | Ansicht |
|---|---|---|
| Frühling | Küken laufen mit den Hennen | kueken |
| Regen und Nacht | Hühner suchen ihren Stall, Krähen einen Baum | regen, nacht |
| Häuser | Der Flug vom Markt führt über die Dächer | kraehe |

## Offen
Die Meldung „Tier in der Wand“ prüft nur den Grundriss. Auch Überflüge erscheinen dort. Für den Vergleich auf dem Weg über das Dach zusätzlich `sicht -25.4 24.4 130 13 .93 7` verwenden.
