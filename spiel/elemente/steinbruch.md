# Steinbruch und Berghütte

## Was es ist
Ein Bruch am Felshang mit Kran und Haspelrad, davor die Berghütte mit Schlägel und Eisen über der Tür, zu der er gehört.
Umfasst: `Art::Steinbruch`, `Art::Berghuette`, `Haltung::{Brechen, Haspeln}`. Der Stollen teilt sich mit ihm die Bewegung des Brechens und die Stoffe des Felsens, hat aber sein eigenes Haus.

## Wo im Code
- Form: `zimmerei/src/bruch.rs`. `WAND` ist die Tabelle der Felsköpfe (Ort, halbe Maße), `kran()`, `werkstein()`, `rohblock()`. Felsköpfe und lose Brocken selbst sind `berg()` und `bruchstueck()` in `gewerbe.rs`, die nimmt auch der Stollen. Platz, Mauer und Stufen: `sockel()` in `platz.rs`. Wo `am_fels()` gilt, steht keine Einfassung.
- Die Berghütte ist `langhaus()` in `dorf.rs`, das Zeichen über der Tür `schlaegel_und_eisen()` in `haus.rs`.
- Stoff: Fels ist an `LEBEND` in `UV.x` zu erkennen, das malt der Zweig `fels` in `haus.gdshader`, samt Moos auf der Nordseite und Schnee auf den Absätzen. Der Boden ist `zertreten`.
- Was sich am Kran bewegt: `bild/src/bruchkran.rs`. Seile, Haken, Schlinge und der Stein daran. Das Rad dreht sich mit der Höhe des Hakens, zwei halbe Umdrehungen sind 1,13 m Seil.
- Der Block, der sich unter der Hacke löst: `Bruch` in `gewerk.rs`. Splitter und Staub: `"fels"` in `wirkung.rs`. Loses Werkzeug: `hausrat.rs`.
- Bewegung: `brechen` und `haspeln` in `bewegung/arbeit.py`.
- Regeln: `BRUCHPLATZ`, `HASPEL`, `UNTERSTE`, `HUBZEIT` in `regeln/src/werk.rs`, dort auch `griffe()` und `ertrag()`. Hindernisse in `gestelle()` und `vorbau()` in `hof.rs`.
- Dieselbe Stelle zweimal: Nabe und Griffe in `bruch.rs` (`NABE`, `GRIFF`), in `arbeit.py` (`HASPEL`) und als Standplatz in `werk.rs`. Felsköpfe in `WAND` und als zwei Rechtecke in `gestelle()`. Zusammen ändern, `bild/tests/werk.rs` prüft Nabe, Stapel und Fels.

## Weitere Art hinzufügen
Ein Felskopf mehr: eine Zeile in `WAND`, dann `rund` ansehen und das Rechteck in `gestelle()` nachziehen. Ein anderes Zeichen über einer Tür: eine Funktion wie `schlaegel_und_eisen()` und `Some(…)` bei `vordach()`.

## Ansichten
```
bruch     | steinbruch-frei | neu; ohne; uhr 1 10 1; trocken; warte 12; am 811 0 0 30 14 26
rueckseite| steinbruch-frei | neu; ohne; uhr 1 10 1; trocken; warte 12; am 811 0 0 200 14 26
haspeln   | steinbruch-haspel | neu; ohne; trocken; warte 3; bis jemand Haspeln 120; warte 60; am 811 1.56 0.6 60 3.6 12 1
brechen   | steinbruch-haspel | neu; ohne; trocken; warte 3; bis jemand Brechen 120; warte 38; am 811 -2.5 0.7 55 3 25 0
winter    | steinbruch-frei | neu; ohne; uhr 3 11 2; trocken; warte 12; am 811 0 0 20 14 24
huette    | steinbruch-frei | neu; ohne; uhr 1 10 1; trocken; warte 12; am 810 0 1 25 15 18
haufen    | steinbruch-frei | neu; ohne; uhr 1 10 1; trocken; warte 12; am 810 -4 2.4 -60 6 20
hang      | hand | uhr 1 10 1; trocken; warte 12; am 114 0 0 45 16 30
```
Eine Reihe statt eines Bildes: hinter `am …` noch `zusehen 6 .2 PFAD`.
Die Stände, aus `spiel/`, mit S für den Ordner der Stände:
```
cargo run --profile schnell -p regeln --example werkstaetten -- S/hand.json S/steinbruch-frei.json Steinbruch Berghuette
```
Berghütte 810, Steinbruch 811 mit Hannes 792 und Luitgard 793. Danach in 811 `lager[3]` auf 4 und in `buch.rein[3]` dieselben 4 dazu. `steinbruch-haspel`: ebenso, aber 6 Steine, dann wird nach 16 s gebrochen und nach 76 s gehaspelt.

## Bewegung
- Brechen: Hacke hoch, in den Fels, ein Ruck. Ein Schlag alle 2,6 s, beim Treffer fliegen helle Splitter und Staub zurück. Der Block lockert sich und fällt vor die Füße, von dort trägt man ihn unter den Haken.
- Haspeln: Vier Steine liegen nebeneinander. Liegen sie schon, geht, wer den nächsten gebracht hat, ans Rad. Eine Hand zieht einen Griff herunter, dann die andere, 5,6 s lang. Der Stein steigt in der Schlinge, schwenkt über den Stapel und setzt sich, während man wartet. Die Zeit dafür geht vom Brechen ab.
- Haken und Seil pendeln im Wind. Mast und Ausleger stehen fest.

## Zusammenspiel
| | Antwort | Ansicht |
|---|---|---|
| Wetter | Schnee liegt auf Fels, Ausleger, Blöcken und Tisch, der Boden scheint zertreten durch. Unter Ausleger und Tisch bleibt er dünn. Im Regen wird alles dunkler | winter |
| Wind | Der Haken pendelt, im Sturm um eine Handbreit | bruch mit `wind 2.2 90` |
| Jahreszeit | Außer dem Schnee keine. Gebrochen wird das ganze Jahr | winter |
| Uhrzeit | Nachts ruht der Bruch und hat kein Licht. Die Berghütte leuchtet und raucht, solange in Bruch oder Stollen jemand arbeitet | huette |
| Nachbarn | Fels, Kran, Blöcke und Stapel sind Hindernisse. Am Hang führen Stufen hinauf (`STUFEN`), `klettern.rs` lässt die Leute sie steigen | hang |

Kosten in Dreiecken, nah und fern: Bruch rund 10 000 und 2 500 mit dem Rad, vorher 7 000 und 700. Berghütte unverändert, 21 000 und 2 400. Dazu fünf Knoten für Seile, Haken, Schlinge und Stein.
Gemessen mit `passe` in 2560x1664, Summe der Schritte: nah vor dem Bruch vorher 95 ms, jetzt 96 und 92, aus Spielhöhe vorher 86 ms, jetzt 86 und 87. Der Unterschied liegt in der Streuung.
Die Arbeit am Rad geht vom Brechen ab: im Schnitt 75 und 79 s je Stein, ohne Haspeln 81 und 78 (zwei Stände, je 16 Tage). Zwölf Täler über 20 Tage: vorher 1375 Steine, jetzt 1340, der Karrenschuppen kommt am selben Tag bis auf Saat 3 (13,5 und 16,5) und 10 (18,5 und 19,5).

Was auch andere betrifft: `formen.rs` erkennt Fels jetzt auch dort, wo Eisen vor der Erde gebaut wurde (sie teilen ein Netz), vorher waren die Brocken der Berghütte glatt wie Plastik. Steine liegen überall als 4 + 2 + 1 (`in_reihe` in `waren.rs`), vorher steckten der fünfte und sechste in den ersten beiden. `vordach()` nimmt statt eines Schalters, was daran hängt.

## Offen
- Wer Stein bringt, während ein anderer haspelt, legt ihn unter dem hängenden ab. Vorschlag: in `ertrag()` warten, bis der Platz am Stapel frei ist.
- Der Bruch wird nicht tiefer, so viel man auch holt. Vorschlag: drei Stände der `WAND` nach gebrochenen Steinen, dazu muss der Bau sie zählen.
- Bei Schneefall wird gebrochen wie sonst. Ob er im Winter ruht, ist eine Frage der Spielregeln.
- Winter neben der Berghütte: Brennholz und Bank tragen Schnee, obwohl sie wie die Brocken unter dem Dachüberstand stehen. Richtig sind die Brocken. Der Hausrat müsste fragen, was unter einem Dach liegt (`gedeckt`).
- Die Steine auf dem Stapel tragen keinen Schnee, wie alle Waren im Freien.
