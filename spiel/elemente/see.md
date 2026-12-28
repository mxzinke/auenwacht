# See

## Was es ist
Im flachen Wasser vor dem Steg sieht man den Grund, weiter draußen spiegeln sich Wolken und Licht. Das Boot liegt an einer Leine neben dem Steg.
Umfasst: Wasserfläche, Ufer, Spiegelungen und Wasserlinie des Ruderboots.

## Wo im Code
- `landschaft/src/gelaende.rs` legt die Wasserfläche mit Uferhöhe und Tiefe an.
- `godot/natur/wasser.gdshaderinc` mischt Grund, Wellen, Spiegelbild und Licht. Die Strömung gehört zum [Fluss](bach-fluss.md).
- `bild/src/boote.rs` sucht in `liegeplatz` eine freie Stelle. `wiegt` lässt das Boot rollen und nicken. `zimmerei/src/fischerei.rs` formt den Rumpf mit `spant`. Zum Steg siehe [Fischerei](fischerei-steg.md).

## Weitere Art hinzufügen
Für ein neues Boot zuerst Breite, Länge und Tiefgang am Spant bestimmen. Den Umriss in der Liegeplatzsuche anpassen. Bei Wind aus der Nähe über die Bordwand und vom Wasser her auf den Kiel sehen.

## Ansichten
```
steg      | strasse | uhr 1 11 1; trocken; warte 12; am 58 2 2.2 45 12 .53
abend     | strasse | uhr 1 19 1; trocken; warte 12; am 58 2 2.2 45 12 .53
nacht     | strasse | uhr 1 23 1; trocken; warte 12; am 58 2 2.2 45 12 .53
boot      | strasse | uhr 1 11 1; trocken; wind 2.2 90; warte 16; am 58 2.9 2.9 45 6 .85
wasserlinie | strasse | uhr 1 11 1; trocken; wind 2.2 90; warte 20; am 58 2.9 2.9 45 11 .16
regen     | strasse | regen; warte 24; am 58 2.9 2.9 45 36 .7
winter    | strasse | schneefall; warte 24; am 58 2.9 2.9 45 13 .43
weit      | hand    | uhr 1 11 1; trocken; warte 15; sicht 46 12 205 38 .58
weitabend | hand    | uhr 1 19 1; trocken; warte 15; sicht 46 12 205 38 .58
weitnacht | hand    | uhr 1 23 1; trocken; warte 15; sicht 46 12 205 38 .58
```

## Bewegung
Bei `boot` mehrere Wellen abwarten. Dabei bleiben die Bodenbretter trocken. Vom See her sieht man, wie der Bug sich hebt und senkt.

## Zusammenspiel
| Wann | Beobachtung | Ansicht |
|---|---|---|
| Wetter | Im Regen verliert das Wasser den hellen Glanz | regen |
| Wind | Das Boot rollt und bleibt neben dem Steg | boot, wasserlinie |
| Jahreszeit | Neben dem vereisten Steg liegt das Boot umgedreht an Land | winter |
| Uhrzeit | Die Spiegelung wird abends warm und nachts dunkelblau | steg, abend, nacht |
| Nachbarn | Das Schilf steht im flachen Saum zwischen Boot und Ufer | steg |

## Offen
Nichts.
