# Karrenschuppen, Karren und Wagen

## Was es ist
Ein offener Schuppen mit zwei Buchten, in denen abends zwei Handkarren stehen, dazu Ersatzräder, ein Karren in Arbeit und eine Auffahrt aus Erde. Außerdem alles, was rollt: der Handkarren, der Ochsenkarren und der Planwagen der Händler, mit ihrer Ladung.
Umfasst: `Art::Karrenschuppen`, `Zier::{Handkarren, Ochsenkarren, Haendlerwagen}`, `Fuhre::Karre`, `Wirkung::{Karre, Zurueck}`. Ochse, Joch und Deichsel stehen in [ochse.md](ochse.md), die Furchen in [spuren.md](spuren.md), Haspel und Karren im Burghof in [burg-kern.md](burg-kern.md).

## Wo im Code
| Datei | Was |
|---|---|
| `zimmerei/src/gewerbe.rs` | `karrenschuppen()`, die Auffahrt `rampe()`, das Rad `lehnrad()`. Maße: `BUCHT` und `EINGESTELLT` (wo der Karren steht), `DIELE` (Höhe des Bodens), `AUFFAHRT` |
| `zimmerei/src/zier.rs` | `wagen()`: die drei Fahrzeuge. Jedes Rad ist ein eigenes Teil (`dreh`) |
| `bild/src/karren.rs` | alles, was man an Karren sieht: Tabelle `SORTEN`, Räder (`stelle`), Neigung (`unter`, `aufgestellt`), Schieben und Kippen (`geschoben`), Ladung (`laden`), Ware, Laterne und Heu der Händler (`auslegen`, `Wagenlaterne`, `Heu`), abgestellte Karren (`abstellen`), Bodenhöhe im Schuppen, auf der Auffahrt und am Lager (`grund`) |
| `regeln/src/karren.rs` | die Buchten (`karrenbucht`, `welche_bucht`), holen, einstellen, rückwärts heraus (`schiebt_zurueck`), wo gewendet wird (`wendeplatz`) |
| `regeln/src/platz.rs` | `karrenplatz` (wie nah an eine Wand), `gespann_steckt` (für die Messwerkzeuge) |
| `bild/src/haeuser/waren.rs` | `auf_dem_wagen`: wie eine Ware im Karren liegt |
| `bild/src/hausrat.rs` | Werkzeug und Vorrat auf den Gestellen |

`BUCHT` und `EINGESTELLT` stehen in `zimmerei` und in `regeln`, ein Test in `bild/src/karren.rs` hält sie gleich.

## Weitere Art hinzufügen
- Noch ein Fahrzeug: Form in `wagen()`, `Zier` dazu, eine Zeile in `SORTEN` (Achsen, Spur, Stütze, Ladefläche) und ein Arm in `art_von`. Dann `ladungen` und `ochsen` ansehen. Räder, Neigung, Furchen und Packen folgen aus der Zeile.
- Eine neue Ware: nichts. `auf_dem_wagen` packt sie nach ihren Maßen, zu lange Stücke liegen auf den Stirnbrettern. Mehr dazu in [geraete-waren.md](geraete-waren.md).
- Dritte Bucht: `karrenzahl` und `karrenbucht` in den Regeln, dazu der Platz im Schuppen.

## Ansichten
Die Stände `parade-voll` und `parade-ochse` zeigen je Ware einen Karren.
```
abends     | hand | uhr 1 19 1; trocken; suche 110 regeln; am karrenschuppen 0.3 1.5 -20 8 20 0.6
winter     | hand | uhr 1 19 1; trocken; suche 60 regeln; uhr 3 13 2; schneefall; warte 300; am karrenschuppen 0.3 1.5 -20 8 20 0.6
hang       | stadt | uhr 1 12 1; trocken; warte 20; am karrenschuppen 0 1 30 12 25 0.5
hinein     | hand | uhr 1 17.9 1; trocken; suche 80 regeln; warte 160; am karrenschuppen 0.8 3.4 -35 7 14 0.6
lager      | hand | uhr 3 10 2; trocken; warte 500; nah 233 9 60 .7
ladungen   | parade-voll | sicht -68.5 -0.4 0 7 50
ochsen     | parade-ochse | sicht -62 -8 20 11 40
haendler   | fremde-markt | warte 30; sicht -31 51 15 6 .45
```

## Bewegung
- Räder: Jedes dreht sich um den Weg, den es selbst über den Boden macht, vorwärts und rückwärts. In der Kurve läuft das äußere schneller. Kippt der Karren, dreht sich das Rad gegen die Kiste nicht mit.
- Handkarren: Er liegt quer und längs so, wie der Boden unter seinen Rädern liegt. Die Fäuste bestimmen, wo die Holme sind. Beim Auf- und Abladen gehen die Holme mit den Händen hoch, die Ladung rutscht mit. Losgelassen sinkt er auf seine zwei Beine.
- In den Schuppen fährt man vorwärts, abends stellt man ab und geht zu Fuß heim. Morgens zieht man ihn Schritt für Schritt rückwärts heraus (0,75 m/s) und wendet draußen.
- Still mit Absicht: Ersatzräder, der Karren in Arbeit, die Karren im Burghof.

## Zusammenspiel
| | Antwort | Ansicht |
|---|---|---|
| Wetter | Unter dem Dach trocken und ohne Schnee, draußen nass und auf Kanten und Rädern weiß. Furchen in Schnee und Matsch, in der Kurve rund | winter, lager |
| Wind | keine | |
| Jahreszeit | Auf den Gestellen liegt Werkzeug, das zu jeder Zeit passt, keine Garben | abends |
| Uhrzeit | Feierabend: Karren hinein. Laterne am Pfosten, sobald es dämmert | abends |
| Nachbarn | Steht der Schuppen über dem Hof, führt eine Auffahrt mit Randsteinen hinauf. Gewendet wird diesseits der Stadtmauer. Am Lager stehen die Räder auf den Steinplatten. Die Karren von zweien, die sich vor dem Schuppen treffen, kommen aneinander vorbei. Alles um den Händler herum: [fremde-haendler.md](fremde-haendler.md) | hang, lager, haendler |

Gemeinsames, das auch andere trifft: `lehnrad()` (alle Speichenräder: Haspel im Steinbruch, Kran an der Baustelle, alles, was `rad` nimmt), `Weg::offen` und `offen_dazwischen` in `gang.rs` (wer in einer offenen Werkstatt von Platz zu Platz geht, wird nicht durch die Wand gedrückt), `leute/klettern.rs` (Füße auf Schuppenboden, Auffahrt und Lagerboden), kurze Stücke in Kurven in `abdruck.rs`, `STEINBODEN` und `STUFE` in `zimmerei/src/hof.rs` (Lager).

Ecken nah und fern, vorher und jetzt: Schuppen 30 546 und 3 360, jetzt 30 661 und 3 468. Handkarren 768 und 144, jetzt 828 und 174. Dazu je Fahrzeug ein Knoten mehr für jede Achse.

## Offen
- Am Ziel schwenkt, wer schiebt, den 2,5 m langen Karren auf der Stelle herum. An engen Stellen streift er dabei Fass oder Wand (Säge bei -4,1 -30,2; Wachturm bei 7,4 -14,2, `hand`). Zwei Schritte Anlauf davor halfen nicht: `suche 900 regeln` zählte weiter 14 Fälle, davon 11 am Lager, wo der Karren zu Recht auf den Platten steht. Vorschlag: den Karren in der Wegsuche als langes Ding führen.
- Auf dem Markt stehen Karrenschieber mittags mit dem Karren zwischen den Leuten und essen (-37,1 37,7), andere stehen dabei im Karren (`suche 900 regeln`: 11 oder 12 Fälle). Vorschlag: vor dem Essen am Rand abstellen.
- Wer einen Stamm trägt, geht dicht am Schuppen vorbei, der Stamm fährt durch das Ersatzrad am Pfosten (`stadt`, abends; `suche 900 regeln` zählt in `hand` 26 Fälle). Vorschlag: Rad in `regeln/src/hof.rs` als Hindernis führen.
- Der Ochsenkarren hat seinen Platz am Ochsenstall im Freien, dort wird er nass.
- Die Bildrate ist nicht mit `passe` gemessen, nur die Zahl der Ecken.
