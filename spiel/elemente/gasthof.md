# Gasthof

## Was es ist
Drei Häuser für Gäste. Die Taverne hat ein grünes Schild mit Krug und zwei Tische vor der Tür, abends stehen und sitzen dort die Zecher. Das Gästehaus hat eine Laube mit vier bunten Kammertüren und eine Treppe hinauf. Die Gästekammer ist ein kleines Haus für einen einzelnen Händler.
Taverne und Gästehaus tragen Türmchen, die auf einem Kelch aus Stein an der Hausecke hängen.
Umfasst: `Art::{Taverne, Gaestehaus, Gaestekammer}`, `Bank::{Redet, Trinkt}`, `Herberge`, `Zimmer`, `Sache::Zecher`, `Haltung::{Trinken, Anstossen, Hinsetzen, Aufstehen, Sitzen}`, `herzlicht`, `bettzeug`, `stiefel`, `kammerfluegel`, `ecke::erker`, die Schilder mit Krug und Mond.

## Wo im Code
- Taverne: `langhaus()` in `zimmerei/src/dorf.rs`, auch Vordach, Tische und Bänke. Gästekammer: `zimmerei/src/haus.rs`, wie ein kleines Wohnhaus.
- Gästehaus: `zimmerei/src/gasthof.rs`. Laube `laube()`, Treppe, Kammertüren `kammern()`, Tisch davor, dazu die losen Teile `stiefel()`, `herzlicht()`, `bettzeug()`.
- Türmchen und der Ausschnitt im Dach: `Durchlass`, `mit_durchlass()` und `erker()` in `zimmerei/src/ecke.rs`.
- Schilder: `anbringen()` und `malen()` in `zimmerei/src/zunft.rs`.
- Stiefel, Kerzenlicht im Herz der Tür, Bettzeug über dem Geländer: `bild/src/herberge.rs`. Die Kammertüren selbst: `bild/src/tuer.rs`.
- Gäste, Zimmer, Zeche, Fegen, wann das Bettzeug hängt (`Welt::bettzeug()`): `regeln/src/gasthaus.rs`. Abend in der Taverne: `schankplatz()` und `bewirten()` in `regeln/src/not.rs`. Sitzplätze: `sitzplatz()` in `regeln/src/hof.rs`.
- Dieselbe Stelle zweimal: `KAMMERN`, `WAND`, `HOCH`, `TREPPE` in `regeln/src/gasthaus.rs` und in `zimmerei/src/gasthof.rs`. `tischbaenke()` in `gasthaus.rs` gegen die Bänke in `langhaus()`. Welche Plätze gefegt werden (`FEGT` in `gasthaus.rs`) gegen die Reihe in `BETTEN`. Zusammen ändern.

## Weitere Art hinzufügen
- Noch eine Decke am Geländer: eine Zeile in `BETTEN` in `gasthof.rs` (Feld der Laube, Breite, Farben) und ein Platz in `FEGT`. Im Feld mit dem Blumenkasten hat keine Platz.
- Noch ein Türmchen: ein `Durchlass` in `mit_durchlass()` und derselbe in `erker()`, an der Wand `.turm(±1.)`. Danach die Probe `netze` in `zimmerei` laufen lassen, sie merkt, wenn das Dach zu weit übersteht.
- Noch ein Reisender: `REISENDE` in `gasthaus.rs`.

## Ansichten
Den Stand »gasthof« macht `cargo run --profile schnell -p regeln --example werkstaetten -- hand.json gasthof.json Taverne Gaestehaus Gaestekammer`. Taverne 810, Gästehaus 811, Gästekammer 812. In »hand« und »stadt« steht nur die Taverne.
```
taverne    | gasthof | uhr 1 10 1; trocken; warte 12; am 810 0 0 25 26 .5 3
turm       | gasthof | uhr 1 10 1; trocken; warte 12; am 810 5 6 35 7 .3 6
zecher     | gasthof | uhr 1 17 1; trocken; warte 12; lauf 201; am 810 0 8 20 9 .35 1.5
gaestehaus | gasthof | uhr 1 10 1; trocken; warte 12; am 811 0 3 20 16 .35 2
betten     | gasthof | uhr 1 8 1; trocken; warte 12; lauf 70; am 811 -1.5 4 0 10 .3 2.2
nacht      | gasthof | uhr 1 13.9 1; trocken; warte 12; lauf 325; am 811 1 4 15 13 .3 1.8
kammer     | gasthof | uhr 1 10 1; trocken; warte 12; am 812 0 2 20 11 .35 2
winter     | gasthof | uhr 3 17 2; trocken; schnee .7 0; warte 12; am 810 0 7 20 14 .35 1.5
sturm      | gasthof | uhr 1 10 1; trocken; wind 2.2 0; warte 40; am 810 3 7 20 6 .1 3
```
Wer sich an den Tisch setzt, zeigt eine Reihe: `uhr 1 17 1; trocken; warte 12; sicht -41 5 20 9 .3; lauf 190; warte 134`, dann alle `warte 5` ein Bild mit `sicht -43.6 4.3 90 3.4 .15 .9`.

## Bewegung
| Was | Wie | Dauer |
|---|---|---|
| Schilder | pendeln im Wind, frei von Vordach und Wand | nach der Uhr des Windes |
| Bettzeug | gleitet über das Geländer und wieder zurück, unten bewegt es der Wind ein wenig | gut 1 s |
| Fegen | Wer das Gästehaus führt, fegt morgens an drei Stellen der Laube. Nach jeder hängt eine Decke mehr | je 9 s |
| Hinsetzen | Am Tisch gerade herunter und wieder hoch, sonst mit dem Oberkörper nach vorn | 1,2 und 0,9 s, sonst 1,85 und 1,6 s |
| Gäste | Treppe hinauf, Tür auf, Stiefel vor die Tür, Kerze an | Treppe rund 3 s |

Still stehen Tische, Bänke, Becher und die Blumen im Kasten.

## Zusammenspiel
| | Antwort | Ansicht |
|---|---|---|
| Wetter | Bei Regen und Schnee kommt das Bettzeug herein, und es geht niemand mehr zum Trinken vor die Tür. Unter der Laube bleibt es trocken und schneefrei | winter |
| Wind | siehe Bewegung | sturm |
| Jahreszeit | Im Winter wird drinnen getrunken, das Bettzeug bleibt drin, im Blumenkasten steckt Tanne. Es kommen weniger Reisende | winter |
| Uhrzeit | Reisende kommen zwischen 14 und 18 Uhr. Getrunken wird ab 17 Uhr, solange Bier da ist. Abends leuchten die Fenster und in jeder bewohnten Kammer das Herz. In der Taverne bleibt es hell bis zur Sperrstunde (`SPERRSTUNDE` in `not.rs`, 23,2 Uhr), dann geht ein Fenster nach dem anderen aus. Im Gästehaus brennt nachts nur noch im Türmchen Licht. Das Bettzeug hängt bis halb vier nachmittags | zecher, nacht |
| Nachbarn | Vor der Front beider Häuser wächst kein Obstbaum. Andere Häuser dürfen dicht davor stehen, dann sieht man die Tische nicht | taverne |

Aufwand: Taverne 48287 Dreiecke nah (vorher 48107), Gästehaus 38165 (vorher 38343). Bettzeug sind drei kleine Netze, bis 130 m, nur wenn es hängt. Bildrate nicht gemessen. Keine Lampe, kein Durchgang dazu.

Was hier geändert wurde und andere mit trifft:
- `ecke.rs`: `Durchlass` geht an jeder Ecke, `Decke` kennt ihre Mitte (`um`). Der Schnitt prüft erst, ob eine Fläche den Turm überhaupt berührt. Das Wohnhaus mit Erker ist dadurch in 9 statt 22 ms gebaut und gleich geblieben, die Taverne braucht 25 statt 8 ms, das Gästehaus 17 statt 9.
- `haus.rs`: Die Gaube darf nicht mehr über den First ragen, `giebel()` prüft es in den Proben.
- `bild/src/haeuser.rs`: Das Licht der Taverne richtet sich nach der Sperrstunde. Vorher wurde sie ab 21,3 Uhr dunkel, während davor noch getrunken wurde.
- `obst.rs`: `vor_der_front()` gilt jetzt auch für Taverne und Gästehaus.
- Die Häuser haben eine neue Form: `godot/vorrat.sh` einmal neu rechnen, sonst rechnet das Spiel sie beim ersten Laden selbst (rund 0,4 s je Haus).

## Offen
- Wer die Taverne führt, ist abends selten da. Gemessen in vier Ständen über fünf Abende (17 bis 22 Uhr, immer Bier im Haus): rund neun Zehntel der Zeit unterwegs, mit Lasten, beim Essen, auf dem Fest. Seit hier wartet sie wenigstens drinnen, wenn sie frei hat und noch kein Gast da ist. Vorschlag: ab 16 Uhr keine weiten Wege mehr. Das ändert aber, wer Lasten trägt.
- Krüge auf dem Tablett (`bewirten()`): im Code da, nicht gesehen, weil die Wirtin in keiner Bildreihe rechtzeitig zurück war.
- Gästekammer: Sie hat kein Schild, von außen ist sie ein kleines Wohnhaus. Vorschlag: der Mond in klein, eine Zeile in `anbringen()`.
- Bettzeug: Zwischen Windstille und Sturm ist wenig Unterschied zu sehen. Vorschlag: in `decke()` den Faktor 0,4 erhöhen und im Sturm von der Seite ansehen.
- Bei Regen stellen sich Leute neben das Vordach der Taverne statt darunter (`dachkante()` in `feierabend.rs` rechnet nur mit der Traufe). Vorschlag: für die Taverne die zwei Plätze unter dem Vordach nehmen.
- Wer am Tisch aufsteht, geht hinten durch die Bank, und wer sich setzt, kommt auch so. Seitlich hinaus geht es nicht: Zwischen Tisch und Bank sind keine 15 cm. Vorschlag: beim Aufstehen ein Schritt über die Bank, als eigene Bewegung.
- Tische der Taverne: auf ihnen steht nur etwas, wenn Bier im Lager ist. Wer sitzt, trinkt sonst an einem leeren Tisch.
