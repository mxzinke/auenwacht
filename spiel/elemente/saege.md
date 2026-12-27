# Säge

## Was es ist
Offene Hütte, in der einer allein Stämme zu Brettern sägt. Kein Wasserrad: Der Antrieb ist der Säger. Er schultert einen Stamm, legt ihn auf zwei Böcke, holt die Rahmensäge vom Holm und sägt der Länge nach, mit dem Schnitt Schritt für Schritt am Stamm entlang. Danach liegen drei Bretter auf dem Bock und wandern ins Lager.
Umfasst: `Art::Saege`, `Haltung::Saegen`, `Geraet::{klobsaege, saegestamm, saegefuge}`, `Staub::Saegemehl`, die Haufen aus Sägemehl. Die Stämme im Wald gehören zum Holzfäller, die Stapel am Lager zum Lager. Die kleine »saege« am Gurt der Bauleute ist ein anderes Gerät.

## Wo im Code
- Form: `saege()` in `zimmerei/src/hof.rs`, Hütte und Dach aus `platz.rs`. Haufen und Späne: Zweig `Art::Saege` in `abfall()` und `wehe()` in `platz.rs`. Kleinkram (Axt, Krug): `bild/src/hausrat.rs`.
- Ablauf: `griffe()` in `regeln/src/werk.rs`. Dort stehen `BOCK` (Mitte des Stamms), `SCHNITT` (von wo bis wo er sägt) und `ZURUECK` (Sekunden für den Rückweg). `saegt()` sagt, wie weit der Schnitt ist, `waehrend()` in `leute/wirkung.rs` stellt den Säger dorthin.
- Bewegung: »saegen« und »saegen_zurueck« in `bewegung/arbeit.py`. Wie weit ein Durchlauf trägt, steht in `SAEGEGANG`.
- Schnitt im Stamm: `Stueck::Saege` in `bild/src/gewerk.rs`. Späne: Zweig `(Art::Saege, "bock")` in `bild/src/wirkung.rs`. Bretter auf dem Bock: `bild/src/haeuser/waren.rs`.
- Die Säge am Holm: Platz `saegenlehne` in `hof.rs`, dazu `bild/src/geraetschaft.rs`. Solange jemand sie führt, ist der Platz leer (`Leute::genommen`).
- Dieselbe Stelle zweimal: `BOCK` in `regeln/src/werk.rs` und der Platz »bock« in `hof.rs` (Test in `bild/tests/werk.rs`), `SAEGEGANG` in `arbeit.py` und in `bild/src/leute/ablauf.rs`. Zusammen ändern.

## Weitere Art hinzufügen
Noch ein Handwerk, bei dem jemand an der Arbeit entlanggeht: eine Funktion wie `saegt()`, eine Zeile in `waehrend()`, ein Clip mit Seitschritt über `seitschritt()` in `arbeit.py` und sein Weg in `SAEGEGANG` auf beiden Seiten. Sonst rutschen die Füße. Die Haltung muss dann auch in der Ausnahme in `welt/takt.rs` stehen, sonst bleibt er im Zeitraffer stehen.
Ein Gerät, das einen festen Platz hat: Platz in `zimmerei`, Zeile in `geraetschaft.rs`, Name in `am_gurt()`. Holen, Leeren und Zurückstellen gehen von selbst.

## Ansichten
```
vorn      | waldhuetten | uhr 1 11 1; trocken; warte 12; bis jemand Saegen 200; lauf 14; trocken; warte 30; am 822 0 0 20 9 .3 1.2
schnitt   | waldhuetten | uhr 1 8 1; trocken; warte 12; bis jemand Saegen 200; lauf 26; trocken; warte 30; am 822 -.6 -.4 200 3 .7 .9
bock      | waldhuetten | uhr 1 8 1; trocken; warte 12; am 822 -.2 -.5 165 5.5 .3 .7
bretter   | waldhuetten | uhr 1 8 1; trocken; warte 12; lauf 67; trocken; warte 12; am 822 0 -.4 165 4.6 .3 .8
hinten    | waldhuetten | uhr 1 11 1; trocken; warte 12; am 822 0 0 200 12 .3 1.2
hoch      | waldhuetten | uhr 1 11 1; trocken; warte 12; am 822 0 0 30 34 .75
winter    | winter | uhr 3 12 2; trocken; warte 12; am 40 0 0 20 12 .35 1.2
regen     | waldhuetten | uhr 1 8 1; regen; warte 40; am 822 1.6 1.8 40 5 .5 .3
```

`bis jemand Saegen 200` hält am Anfang des Schnitts, er dauert 33 s. `lauf SEK` geht weiter hinein, `warte` zählt nur Bilder. Eine ganze Reihe: `werkstatt 822 38 3 5.2 .25 PFAD 165 -.4 -.2`.

## Bewegung
| Was | Wie | Dauer |
|---|---|---|
| Stamm holen | Heben am Stapel, auf der Schulter um die Böcke, quer ablegen | 13 s mit Säge holen |
| Sägen | Drei Züge je Durchlauf, ab schnell, auf langsamer, dazwischen ein Seitschritt. Das Blatt bleibt senkrecht im Schnitt | 4,2 s je Durchlauf, zusammen rund 30 s |
| Zurück | Säge aus dem Schnitt, zügig zum Anfang | 3,6 s |
| Schnitt | Helle Fuge mit dunkler Mitte, wächst hinter dem Blatt | mit dem Säger |
| Späne | Rieseln nur beim Zug nach unten, dort, wo die Zähne sind | mit dem Zug |
| Bretter | Drei übereinander auf dem Bock, einzeln weggetragen | je Stamm |

## Zusammenspiel
| | Antwort | Ansicht |
|---|---|---|
| Wetter | Unter dem Dach bleibt der Boden trocken und schneefrei, der Rand ist weich. Vorn, wo nur Sparren stehen, schneit und regnet es hinein. Der Haufen draußen wird nass und weiß | winter, regen |
| Wind | Nichts an der Säge weht. Das Zunftschild hängt still, wie bei allen Betrieben | zustaende |
| Jahreszeit | Keine eigene, der Säger trägt im Winter Gugel | zustaende |
| Uhrzeit | Gearbeitet wird am Tag. Nachts ist es dunkel, eine Laterne hat sie nicht | zustaende |
| Nachbarn | Stämme kommen vom Holzfäller, Bretter gehen ins Lager. Wer durchgeht, umgeht Bock und Stapel (`regeln/src/hof.rs`) | hoch |

Aufwand: 8663 Dreiecke nah, 1048 fern. Während gesägt wird, ein Knoten mehr für die Fuge. Keine Lampe, kein Schattenwurf dazu.

Was hier geändert wurde und andere mit trifft:
- `sockel()`, `abfall()` und `spur` in `platz.rs` legen den Boden jetzt mit `zertreten`: Alle Betriebe mit Sockel haben denselben weichen Rand von Schnee und Nässe (im Winter und bei Regen bei elf davon angesehen).
- `gedeckt()` in `zimmerei/src/lib.rs`: Einzelne Balken zählen für begangenen Boden nicht mehr als Dach.
- `wehe()`: runde Haufen statt Stern, auch bei Mehl in der Mühle, Stroh im Stall und Mehl in der Backstube.
- `geraetewechsel()`: Ein Gerät kehrt an seinen Platz zurück, auch wenn dazwischen die Bewegung wechselt. Trifft Schmiedehammer, Brotschieber, Angel.
- `vorrat.rs`: `FASSUNG` 2, `godot/vorrat.sh` muss neu gerechnet werden.

## Offen
- Bock, Ansicht schnitt: Gesägt wird nur das freie Drittel des Stamms, dann liegen drei fertige Bretter da. Vorschlag: den Stamm zur Halbzeit einmal wenden und von der anderen Seite sägen.
- Mittelpfosten links: Der Stamm auf der Schulter schwenkt beim Umlaufen der Böcke auf Handbreite an ihm vorbei, ein Ende kann ihn kurz streifen. Vorschlag: beim Tragen langer Lasten die Drehung an der Ecke verteilen, gehört zum Tragen allgemein.
- Zunftschild aller Betriebe: hängt auch im Sturm starr. Vorschlag: das Schild als eigenes drehendes Stück wie die Wimpel, für alle zusammen.
- Einfügen: `element/waldhuetten` und `element/lager` ändern ebenfalls `zimmerei/src/hof.rs` und `regeln/src/werk.rs`. Nach dem Zusammenführen die glb neu rechnen.
