# Burgen und Dörfer der Nachbarn

## Was es ist
Die Burg eines anderen Herrn und die Häuser darum. Fünf Pläne gibt es: Turmhügel, Rundling, Wasserburg, Höhenburg und Gutshof, jeder in vier Stufen von der Hecke bis zur Mauer mit Wehrgang. Im Dorf baut man, was der Landstrich hergibt: Reet und Lehm in der Au, Stein und Schiefer im Karst.
Umfasst: `Burgplan::*`, `Gemuet::*`, `Fremdburg`, `Mundart`.

## Wo im Code
- Die Pläne: `zimmerei/src/fremdburg/plaene.rs`, je Plan eine Funktion. Bauteile dafür (Mauer am Umriss, Graben, Hügel, Viereckturm, Haus, Tor) in `fremdburg/teile.rs`, Farben und Prüfungen in `fremdburg.rs`.
- Wer welchen Plan bekommt: `Burgplan::verteilt` nimmt die Landstriche aller Herren und gibt jedem einen, keinen doppelt.
- Die Häuser: `MUNDARTEN` in `zimmerei/src/mundart.rs`, eine Zeile je Landstrich in der Reihenfolge der Regeln: Dächer, Wände, Läden, wie steil, ob mit Stockwerk und Balkon, und der Stein. Gebaut wird mit `baue_dort`, Mauerstücke mit `Wehrbau::baue_dort`. Grundrisse und Türen sind die unseren.
- Stein und Dach der Burg kommen aus derselben Zeile. Läden und Türen trägt sie in der ersten Farbe ihres Wappens. Nur wer prunkt, kauft Ziegel von weit her.
- `bild/src/haeuser/nachbarn.rs` packt das alles in den Schlüssel der Form. Danach läuft es durch denselben Vorrat wie unsere Häuser, mit derselben Fernstufe.
- Die echten Dörfer: `Haeuser::doerfer_zeigen` in derselben Datei. Weiter als 300 m von der Burg weg ist ein ganzes Dorf ein einziges Netz aus den Fernformen (`zusammengelegt`, im Faden gebaut), näher als 250 m stehen die Häuser einzeln. Das eine Netz geht erst, wenn alle einzelnen da sind. Die Stufe der Burg ist `buch.mauer`, das Gemüt kommt aus dem Wesen des Herrn (`gemuet`).
- Höfe, Äcker und der Weg vom Burgtor: `nachbarflaechen` in `bild/src/spiel/zeichnen.rs`.

## Weitere Art hinzufügen
- Noch ein Plan: eine Zeile in `Burgplan::ALLE`, ein Arm in `passt` und in `baue`, die Funktion in `plaene.rs`. Danach `cargo run --release --example ansicht -- fremd 0` und `cargo test --release fremdburg` in `zimmerei`: höchstens 100 000 Dreiecke nah und 13 000 fern, nichts über den Bauplatz hinaus, der Weg vom Tor bleibt frei.
- Andere Häuser: die Zeile in `MUNDARTEN`. Was häufig sein soll, steht zweimal darin. Ansehen mit `ansicht -- dorf`.

## Ansichten
```
karst      | hand | uhr 1 10 1; trocken; fremddorf hoehenburg 3 8 150 0; warte 4; sicht 150 0 25 75 .5
au         | hand | uhr 1 10 1; trocken; fremddorf wasserburg 2 0 150 0; warte 4; sicht 150 0 25 75 .5
heide      | hand | uhr 1 10 1; trocken; fremddorf rundling 1 1 150 0; warte 4; sicht 150 0 25 75 .5
burgnah    | hand | uhr 1 10 1; trocken; fremddorf gutshof 3 4 150 0; warte 4; sicht 150 0 25 34 .4
fern       | hand | uhr 1 10 1; trocken; fremddorf turmhuegel 3 3 150 0; warte 4; sicht 150 0 25 130 .45
```
Der Platz muss flach und frei sein, die Prüfbefehle ebnen nichts ein.

Die echten Dörfer: `gross 5003; nachbar` schreibt zu jedem Herrn eine Zeile mit der fertigen `sicht` auf seine Burg.

## Bewegung
Fahne und Wandtuch im Wind, Torflügel stehen offen. Hühner, Schafe, ein Schwein und ein Hund laufen herum, solange man vor dem Dorf steht.

## Boden und Höfe
Vom Burgtor laufen ausgetretene Pfade von Tür zu Tür (`Welt::fremde_tritte`). Wo mehr Türen dahinter liegen, sind sie kahler, und einer führt aus dem Dorf in unsere Richtung. Sie folgen den Häusern, auch wenn die umziehen. Um die Häuser stehen dieselben Zäune, Bänke und Holzstapel wie bei uns, sobald man nah ist.

## Zusammenspiel
| | Antwort | Ansicht |
|---|---|---|
| Wetter | Nässe und Schnee wie an unseren Häusern, aus `haus.gdshader` | `karst` mit `regen` |
| Wind | Fahne und Wandtuch | `burgnah` mit `wind 2.2 90` |
| Jahreszeit | keine | |
| Uhrzeit | Fenster leuchten. Die Prüfbefehle nehmen das Licht der Stunde, in der sie aufstellen | `burgnah` mit `uhr 1 21 1` am Anfang |
| Nachbarn | Dach und Stein gehören zum Landstrich, die Läden der Burg zum Wappen (`wappen`) | `karst`, `au` |

## Offen
- Durch die Gartenzäune der Nachbarn gehen ihre Leute noch hindurch, die Wegekarte kennt sie nicht.
- Die Mauer der Regeln (Ring mit 22 m) und die gebaute Mauer der Burg stehen ineinander.
- Das Wasser im Graben ist gemalt und spiegelt nicht.
