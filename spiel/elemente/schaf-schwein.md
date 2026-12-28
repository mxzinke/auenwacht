# Schafe und Schweine

## Was es ist
Schafe und Lämmer auf der Weide, Schweine und gestreifte Ferkel am Bauernhof.
Umfasst: `Sorte::{Schaf, Schwein}`, `Wuchs::Jung` für Lamm und Ferkel.

## Wo im Code
- `bewegung/tierwesen.py` und `bewegung/tiere.py` für Fell, Körper und Bewegungen.
- `bild/src/tiere/bestand.rs` für die Herde, `sorte.rs` für Größe und Farbe.
- `wesen.rs` für Muttertier, Weide und Ausweichen, `futter.rs` für Trog und Schlafplatz. Die ersten Plätze vor der Treppe legt `kommt` in `bestand.rs` fest.

## Weitere Art hinzufügen
Für eine andere Fellfarbe die Auswahl in `faerbung` ergänzen. Ein weiteres Jungtier braucht auch Platz am Ausgang.

## Ansichten
```
schaf  | hand | uhr 0 11 3; trocken; warte 40; sicht -58 5 0 10 .8; tier schaf 3 65 .27
weide  | hand | uhr 0 11 3; trocken; warte 40; sicht -56 7 0 36 .8
ferkel | hand | uhr 0 11 3; trocken; warte 140; sicht -43.2 11.4 90 3 .35 .5
hof    | hand | uhr 0 11 3; trocken; warte 40; sicht 22.5 7.28 90 32 1.15
regen  | hand | regen; warte 90; tier schaf 4 45 .45
nacht  | hand | uhr 1 23 1; trocken; warte 300; sicht -58 5.6 0 11 .8
```

## Bewegung
Jungtiere folgen ihrer Mutter. Am Hof brauchen die drei Ferkel beim Herauskommen nebeneinander Platz, sonst stehen sie mit dem Kopf in der Stufe.

## Zusammenspiel
| Wann | Beobachtung | Ansicht |
|---|---|---|
| Frühling | Lämmer und Ferkel kommen hinzu | ferkel |
| Regen | Das Fell der Schafe wird dunkler | regen |
| Nacht | Schafe bleiben auf der Weide, Schweine suchen ihren Schlafplatz | nacht |

## Offen
Keine weiteren sichtbaren Fehler in den gezeigten Ansichten.
