# Feuer und Rauch

## Was es ist
Alles, was brennt, glimmt, raucht und dampft: Herd, Lagerfeuer, Feuerkorb, Fackel, Johannisfeuer, brennendes Dach, dazu Schornsteine, Kesseldampf, Funken, Löschwasser und die Brandflecken danach.
Umfasst: `Brennt::*`, `Qualm::*`, `Zier::{Lagerfeuer, Feuerkorb, Grossfeuer}`, `Festding::{Feuer, Grossfeuer}`, `Haltung::Giessen`, `Geraet::brotglut`, `flamme.gdshader`, `glut.gdshader`, `rauch.gdshader`, `schwall.gdshader`. Der gemalte Rauch im Titel gehört zur Titelszene, Laternen und Kerzen nicht hierher.

## Wo im Code
- Flammen, Funken, Glutbett, Brandfleck am Boden, Flackern der Lampen: `bild/src/feuer.rs` mit der Tabelle `ARTEN`. Alles, was sich daran bewegt, steht in `flamme.gdshader`.
- Rauch und Dampf: `bild/src/haeuser/rauch.rs` mit der Tabelle `FAHNEN`, dazu `rauch.gdshader`. Wann ein Kamin raucht, entscheidet `qualmt` in `haeuser.rs`.
- Brennendes Dach: `bild/src/brand.rs`. `HERDE` nennt die acht Stellen, wie sie nacheinander Feuer fangen, und wie hoch es dort brennt. Schornsteine lässt es aus, und bei der Backstube brennt nur das Holzdach vorn, nie der Ofen. Ruß und Glutrand malt `haus.gdshader` (`russ`), also an jedem Haus.
- Feuer im Freien: `bild/src/aufbau.rs`, `was_brennt()` sagt je Ding Art, Höhe und Brandfleck.
- Herde der Werkstätten: `Herd` in `bild/src/gewerk.rs`. Fackel der Räuber: `Fackel` in `raubzeug.rs`.
- Löschen: `wirf_hoch()` in `bild/src/guss.rs`, Dampf und Zischen als »loescht« in `wirkung.rs` und `ton.rs`. Regeln: `Bau.brand`, `Bau.schaden`, `Wirkung::Loeschen`.
- Holz und Asche: `lager.rs` und `festzeit.rs` in `zimmerei`.

## Weitere Art hinzufügen
- Feuer: ein Name in `Brennt`, eine Zeile in `ARTEN` (Zungen, Breite, Höhe, `steil` für einen Holzstoß, Funken, Glutbett), dann `vorrat.lege(…)` und je Bild `zeige(lohe, glut)`. Steht es im Freien, genügt eine Zeile in `was_brennt()`.
- Rauch: ein Name in `Qualm`, eine Zeile in `FAHNEN`, dann `haeuser.qualm(…)`. Wind, Sturm, Nacht und Abendlicht kommen von selbst.
Danach dieselbe Stelle bei Tag, bei Nacht und bei `wind 2.2` ansehen.

## Ansichten
```
dach       | feuer-werk | uhr 1 10 1; trocken; brand handwerkerhaus .9 .4; am handwerkerhaus 0 0 330 24 .4 7; zeichne 1; warte 200
dach-nacht | feuer-werk | uhr 1 23 1; trocken; brand handwerkerhaus .9 .4; am handwerkerhaus 0 0 330 50 .6 7; zeichne 1; warte 200
dach-sturm | feuer-werk | uhr 1 10 1; gewitter; wind 2.2 90; brand handwerkerhaus .9 .4; am handwerkerhaus 0 0 330 30 .4 8; zeichne 1; warte 200
verkohlt   | feuer-werk | uhr 1 10 1; trocken; am handwerkerhaus 0 0 330 24 .4 7; brand handwerkerhaus .2 .6; zeichne 1; warte 60; brand handwerkerhaus 0 .6; warte 150
lager      | feuer-werk | uhr 1 22 1; trocken; sicht -70.5 -98.7 110 6 .7; zeichne 1; warte 60
kamine     | feuer-werk | uhr 3 7.5 2; trocken; wind 1.4 270; sicht 6 6 200 60 .5; zeichne 1; warte 200
johanni    | feuer-johanni | wind .5 90; sicht -34.6 33.5 250 9 .3 1.5; zeichne 1; warte 60
kessel     | feuer-weih | sicht -27 31 60 8 .3; zeichne 1; warte 60
```
`brand HAUS FEUER [SCHADEN]` zündet ein Dach an, 0 löscht es. `zeichne 1` muss nach jedem `foto` neu davor, sonst steht der Rauch.
Löschen: `brand handwerkerhaus .8 .3; bis jemand Giessen 300`, dann alle acht Bilder ein Foto. Fackeln: Stand `feuer-raub`, `nah 41 4 60 .2`.
Stände: `werkstaetten -- hand.json feuer-werk.json`, `festbild -- hand.json 7 20.5 feuer-johanni.json`, `festbild -- hand.json 13 18.5 feuer-weih.json`, `kampfstand -- offen paare:2 feuer-raub.json 12 8`, alle aus `regeln/examples`. Im Lager von `feuer-werk` steht am ersten Tag noch ein Baum am Feuer, das Spiel räumt ihn nachts fort (`lager_lichten`).

## Bewegung
- Flammen züngeln in eigenem Takt je Zunge und neigen sich mit dem Wind. Je schwächer das Feuer, desto weniger und kürzere Zungen. Jedes Feuer flackert für sich.
- Ein Dach fängt an einer Stelle an und brennt an immer mehr der acht, je größer das Feuer in den Regeln wird. Ein Eimer drückt die Flammen, es zischt und dampft. Danach qualmt es 70 s, solange glimmt auch der Rand. Der Ruß bleibt, bis die Regeln das Dach geflickt haben.
- Die Esse lodert auf, wenn der Balg zusammengeht. Ofen und Sudkessel glimmen vier Minuten nach.
- Das Johannisfeuer brennt nach Mitternacht herunter, am Morgen liegt noch Glut. Der schwarze Fleck verwächst in einem halben Tag.
- Rauch steigt, zieht nur mit dem Wind und wird im Sturm flachgedrückt. Wer zu einem Kamin schwenkt, findet die halbe Fahne schon vor. Ein frisch entzündeter beginnt mit dem ersten Wölkchen.
- Die Fackel bleibt aufrecht, ihre Flamme weht beim Rennen zurück. Fällt der Träger, brennt sie am Boden aus.

## Zusammenspiel
| | Antwort | Ansicht |
|---|---|---|
| Wetter | Regen nimmt offenen Feuern Zungen und fast alle Funken, ein Herd merkt nichts. Auf Feuer, Topf und Ruß liegt kein Schnee | dach-sturm |
| Wind | Flammen, Funken und jeder Rauch folgen demselben Wind wie Fahnen und Wetterhahn | dach-sturm, kamine |
| Jahreszeit | Wohnhäuser heizen im Sommer nur von 17 bis 21 Uhr, sonst ganztags. Johannisfeuer im Sommer | kamine, johanni |
| Uhrzeit | Nachts leuchten Flammen und die Unterseite des Brandrauchs. Abends und morgens vergoldet die Sonne den Rauch, Ruß nicht | dach-nacht, kamine |
| Nachbarn | Ein brennendes Dach beleuchtet Bäume, Boden und Häuser 30 m weit. Löschwasser fliegt bis zu 13 m auf das Feuer | dach-nacht |

Aufwand, 26.12.-Maß 2560x1664 auf dem Entwicklungsrechner (`passe`): Das Johannisfeuer aus 10 m Nähe 1,8 ms, aus 45 m unter 0,5 ms. Aller Kaminrauch im Winterdorf 2,8 ms, die Zahl der Teilchen je Kamin ist gleich geblieben. Jedes Feuer ist ein Netz mit einem Aufruf statt bis zu 130 Teilchen.

## Offen
- Titelbild: `titelrauch.gdshader` treibt den gemalten Rauch mit fester Drift (`0.08 * t * t` nach X, `0.045 * t * t` nach Z), die es im Dorf nicht mehr gibt. Zweig element/titelszene gibt ihm den Wind dazu. Sind beide Zweige zusammen, die zwei Glieder auf null setzen und »gemalt« mit »echt« vergleichen.
- Brandflecken im Gras stehen nicht im Spielstand. Nach dem Laden sind Flecken verlassener Feuer weg, die unter Asche und brennenden Feuern nicht.
- Ein Dach brennt immer an denselben acht Stellen, je nach Haus gespiegelt. Feuer springt nie auf ein Nachbarhaus über. Das zweite wäre eine Spielregel.
- Ein Loch im verkohlten Dach gibt es nicht, nur Ruß. Vorschlag: im schwärzesten Teil Ziegel weglassen und Sparren zeigen, das braucht je Dach eine Lage darunter.
- Die Herde haben keinen Rauch unter der Esse, nur oben am Kamin.
