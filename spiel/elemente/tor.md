# Tor

## Was es ist
Zwei Flügel mit Riegel in Palisade oder Mauer, bei der Mauer mit Torhaus, zwei Türmchen und Fallgitter. Tags offen, nachts zu, von der Ramme aufzubrechen.
Umfasst: `Art::Tor`, `Teil::{Links, Rechts, Riegel, Gitter}`, `Zier::Torgeruest`, die Ramme, soweit sie das Tor trifft, und die Pforte in der Mauer. Das Burgtor gehört zur Burg, benutzt aber `fallgitter()` und `torbogen()` mit.

## Wo im Code
- Form: `holztor()`, `steintor()`, `riegel()`, `schlaufen()` in `zimmerei/src/mauer/tor.rs`. Die Maße beider Stufen stehen in `TORMASS`. Bogen und Gitter in `burg.rs`, Trümmer in `mauer/bruch.rs`, die kleine Pforte in `mauer/holz.rs`, das Gerüst in `baustelle.rs`.
- Hang: `Wehrbau::hang()` in `zimmerei/src/mauer.rs`. Das Holztor steht zwischen seinen Pfosten waagrecht, das Steintor folgt dem Hang.
- Bewegung: `bild/src/wehr.rs`. `TEILE` nennt die beweglichen Teile in der Reihenfolge von `Bau.dreht`, `takt()` sagt, wer wann dran ist, `fluegel()` rechnet die Lage, `liegt()` den abgerissenen Flügel, `risse()` den Riss.
- Fallen und Einhängen: `Torstand` in `bild/src/haeuser.rs`. Klang und Staub: `torlaut()`, dann `ton.rs` und `wirkung.rs` (»torknarrt«, »torzu«, »torstoss«, »torbruch«).
- Regeln: `regeln/src/ring/tore.rs` (auf, zu, wer klopft), `TORFLUCHT` und `Torzu` in `ring.rs` (wer wo hält), Ramme und Wache in `streife.rs`.
- Dieselbe Stelle zweimal: `TORMASS` in `zimmerei` und `TORFLUCHT`, `PFOSTEN` in `regeln/src/ring.rs`. Zusammen ändern.

## Weitere Art hinzufügen
Eine Zeile in `TORMASS`, eine in `TORFLUCHT`, dazu eine Form wie `holztor()`, die ihre Teile in der Reihenfolge von `TEILE` mit `w.dreh` anlegt. Ein weiteres bewegliches Teil braucht einen Namen in `Teil`, eine Zeile in `TEILE`, `takt()` und `fluegel()`. Danach alle Ansichten ansehen und die Tests in `zimmerei` und `regeln` laufen lassen.
Offene Flügel brauchen Platz: Beim Steintor stehen sie in einer Kammer zwischen zwei Bögen. Wer sie höher oder breiter macht, sieht in `stein-vorn` und `stein-riegel` nach, ob sie durch die Wand stoßen.

## Ansichten
```
stein-vorn   | ring | uhr 1 11 1; trocken; warte 12; am 1012 0 0 15 11 .25
stein-halb   | ring | uhr 1 11 1; trocken; warte 12; tempo 0; tor 1012 .3; am 1012 0 0 190 10 .2
stein-riegel | ring | uhr 1 11 1; trocken; warte 12; tempo 0; tor 985 0; am 985 0 0 180 6 .1
stein-hin    | ring | uhr 1 11 1; trocken; warte 12; tor 985 0; warte 2; tor 985 1 1; warte 40; am 985 0 -1.5 180 9 .9
holz-zu      | b2-tag42 | uhr 1 11 1; trocken; warte 12; tempo 0; tor 497 0; am 497 0 0 10 10 .2
holz-riegel  | b2-tag42 | uhr 1 11 1; trocken; warte 12; tempo 0; tor 497 0; am 497 0 0 170 6 .1
holz-gerammt | b2-tag42 | uhr 1 11 1; trocken; warte 12; tempo 0; tor 497 0 .7; am 497 0 0 10 8 .2
holz-hin     | b2-tag42 | uhr 1 11 1; trocken; warte 12; tor 497 0; warte 2; tor 497 1 1; warte 40; am 497 0 0 15 10 .3
```
`tor NUMMER OFFEN [SCHADEN]` stellt das Tor, ab Schaden 1 ist es aufgebrochen. Mit `tempo 0` davor bleibt es so. Zum Fallen braucht es Zeit, darum bei »hin« ohne.
Reihen: `uhr 1 20.75 1`, dann mehrmals `zeichne 1; warte 14; foto …`. Ohne `zeichne 1` stehen Späne und Staub in der Luft. Eine Ramme hat `ring-ramme`.

## Bewegung
- Auf geht es in 2,2 s, zu in 5 s, bei Alarm in 2,6 s: erst zieht der Riegel zurück, dann der linke Flügel, dann der rechte, das Gitter hebt sich mit dem linken. Zu geht es rückwärts. Es knarrt, wenn ein Flügel anläuft. Fällt es zu, schlägt es und wirbelt auf, was auf der Schwelle liegt.
- Wer nachts klopft, bekommt einen Flügel. Karren und Ochsen bekommen beide, fahren erst los, wenn beide offen stehen, und hinter ihnen geht nichts zu, solange der Wagen noch in der Durchfahrt ist. Wie weit davor sie halten, steht in `Torzu::davor`: der Handkarren am weitesten, weil er vor dem Schiebenden rollt und die Flügel nach innen schwenken.
- Unter der Ramme geben die Flügel bei jedem Stoß nach, der Riss in der Fuge wächst, Späne fliegen. Ist sie durch, kippt der linke Flügel in 0,6 s nach innen und liegt flach auf dem Boden, auch am Hang. Der rechte hängt schief, das Gitter klemmt. Ausgebessert wird er in 1,6 s wieder eingehängt.
- Die Pforte schwenkt auf, sobald jemand davorsteht.
- Es steht absichtlich niemand an Riegel oder Winde.

## Zusammenspiel
| | Antwort | Ansicht |
|---|---|---|
| Wetter | Regen macht Holz und Stein dunkler, der Schlag beim Schließen wirft Staub, Spritzer oder Schnee auf. Schnee liegt auf Dach und Wehrgang | zustaende |
| Wind | Die Wimpel wehen, Flügel und Laternen nicht | zustaende |
| Jahreszeit | keine eigene, der Efeu bleibt grün | zustaende |
| Uhrzeit | Offen von 5.24 bis 20.48 Uhr, außer bei Alarm. Laternen brennen ab dem Abend | zustaende |
| Nachbarn | Die Mauer schließt fugenlos an und nimmt den ganzen Knick. Die Wache steht nachmittags und nachts innen zwischen Weg und Bank und sieht in die Durchfahrt. Beim Umbau zu Stein bleibt das Holztor in Betrieb, das Gerüst lässt die Mitte frei | stein-riegel, holz-riegel |

Aufwand: im Mittel 3258 Dreiecke in Holz und 9129 in Stein (vorher 3276 und 9041), von fern 385 und 1283. Je Tor ein Knoten mehr, der Riegel. Keine neue Lampe, kein neuer Schatten.

## Offen
- Durchfahrt beider Tore im Winter: Der Boden liegt unter dem Dach so weiß wie davor. Der Bodenshader kennt keine Dächer. Vorschlag: In der Karte, aus der `boden.gdshaderinc` den Hof liest, überdachte Felder kennzeichnen und dort den Schnee weglassen. Das hilft auch Schuppen und Markthalle.
- Tor 516 in `b2-tag42`: steht im Bach, wer klopft, steht bis zu den Hüften im Wasser. Nur in alten Ständen, `pruefe_tor` verbietet es heute. Vorschlag: beim Laden nichts verschieben, so lassen.
- Tor am Bach (1012 in `ring`): Zersplitterte Bretter schwimmen davor auf der Stelle. Vorschlag: bachab treiben lassen.
- Efeu am Torhaus trägt im Winter keinen Schnee. Gehört zum Bewuchs der Mauer (`bewuchs()` in `mauer/beiwerk.rs`).
- Burgtor: Flügel und Gitter bewegen sich nie. Vorschlag: `TEILE` und `takt()` auch dort benutzen, sobald die Burg dran ist.
