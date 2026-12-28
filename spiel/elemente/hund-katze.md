# Hunde und Katzen

## Was es ist
Hunde folgen ihren Leuten, Katzen sitzen im Hof und streifen nachts umher.
Umfasst: `Sorte::{Hund, Katze}`, `Wuchs::Rasse`.

## Wo im Code
- `bild/src/tiere/sorte.rs` bestimmt Rasse, Größe, Farbe und Übergangsdauer.
- `bestand.rs` setzt Tiere in den Hof, `wesen.rs` führt sie, `tiere.rs` spielt die Bewegung.
- `futter.rs` kennt Haus, Napf und Schlafplatz.

## Weitere Art hinzufügen
Die fünf Hundetypen sind abgenommen. Für eine andere Gangart müssen Clip, Geschwindigkeit und Fußkontakt zusammenpassen.

## Ansichten
```
aufstehen | hand | uhr 1 11 1; trocken; warte 85; sicht -13.76 10.74 7 3 .32 -.38
katze     | hand | uhr 1 11 1; trocken; warte 40; sicht -.44 6.42 283 2.3 .37 -.66
hof       | hand | uhr 1 11 1; trocken; warte 40; sicht 0 0 0 36 .8
regen     | hand | regen; warte 90; tier hund 4 80 .4
nacht     | hand | uhr 1 23 1; trocken; warte 260; tier hund 3 45 .35
winter    | kirche-frei | warte 88; sicht 74 -5.6 210 4 .55 -.38
gasse     | winter | neu; warte 12; sicht -10.7 27.4 90 2.4 .24 -.03
```

## Bewegung
Vor dem Loslaufen aus dem Sitzen oder Liegen richtet sich der Hund auf. Währenddessen bleibt das Ziel erhalten. Die Wartezeit ergibt sich aus der Dauer des Übergangs und dem Tempo der Ruhebewegung. Erst danach dreht er sich zum Ziel.

## Zusammenspiel
| Wann | Beobachtung | Ansicht |
|---|---|---|
| Regen | Der Hund sucht Schutz, die Katze geht hinein | regen |
| Nacht | Hunde ruhen, Katzen gehen auf Mäusejagd | nacht |
| Nachbarn | Das Huhn geht am Hund vorbei, während er aufsteht | aufstehen |
| Enge Gasse | Die Katze sitzt neben der Leiter und lässt den Hennen die Stufen frei | gasse |

## Offen
Keine weiteren sichtbaren Fehler bei der Drehung am Hof und am unteren Treppenrand.
