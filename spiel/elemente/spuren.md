# Spuren

## Was es ist
Was Leute, Tiere, Karren und Kämpfe hinterlassen: Sohlen, Klauen, Pfoten, Krallen und Radfurchen in Schnee und Matsch, Blut, vergossenes Wasser, Holzspäne, die Kerbe im Baum und kalte Asche. Alles verblasst mit der Zeit, Regen wäscht es weg, Schnee deckt es zu.
Umfasst: `abdruck.rs`, `abdruck.gdshader`, `spaene.rs`, `fleck.rs`, `fleck.gdshader`, `Zier::{Asche, Kaltkorb}`.

## Wo im Code
| Datei | Was |
|---|---|
| `bild/src/abdruck.rs` | Sohlen und Räder. Tabelle `SOHLEN`, Form in `tiefe()`, wo etwas liegen bleibt in `grund()`, wie lange in `HAELT`. Ein Ring aus 8192 Stück in einem Zeichenaufruf, die ältesten gehen zuerst |
| `godot/shader/abdruck.gdshader` | Vertiefung mit Rand und Sonne von der richtigen Seite, liegt auf Hang und Bodenwellen. Hinter 85 m fällt sie im Vertex-Teil weg |
| `bild/src/fleck.rs`, `fleck.gdshader` | Blut und Wasser, Tabelle `STOFFE`. `liegt()` legt etwas flach auf Hang, Brücke und Bühne. Auch Kerben und Torrisse benutzen `Sorte` |
| `bild/src/spaene.rs` | Späne und Splitter, Tabelle `RESTE`, höchstens 1000 in einem Zeichenaufruf |
| `standfuss.rs` | meldet nahe der Kamera jeden Tritt mit Ort und Richtung (`tritte`). Weiter weg zählt `Abdruecke::geht` die Meter |
| `leute/auskunft.rs`, `tiere.rs`, `hof.rs` | sagen, wer mit welcher Sohle wo läuft (`laeufer`, `raeder`). Je Tierart eine Angabe in `tiere/sorte.rs`, `sohle()` |
| `wirkung.rs` | `spuren()` ruft alles einmal je Bild, `klecks()` legt Blut |
| `winterzeichen.rs` | Fährte der Wölfe aus `welt.winter.faehrte`, mit eigenem Ring |
| `leute/geraete.rs` | `kerbe()`, wächst mit jedem Hieb |
| `zimmerei/src/lager.rs` | `feuer()` und `korb()`, brennend oder kalt |

Die gemalten Tritte auf Wegen (`sohle` in `boden.gdshaderinc`) und in Werkhöfen (`tritte` in `platz.rs`) gehören zum Boden, das Sägemehl zur Säge, die Risse zum Tor.

## Weitere Art hinzufügen
- Neue Sohle: Zeile in `Sohle` und `SOHLEN`, Form in `tiefe()`. Dann `schnee` und `tiere` ansehen.
- Neuer Fleck (Milch, Farbe): Zeile in `Stoff` und `STOFFE`: Ton auf Erde und auf Schnee, wann er kommt und geht, wie schnell Regen und Schnee ihn nehmen.
- Neue Reste: Zeile in `RESTE`, der Name ist der des Schlags (`Schlag::was`).

## Ansichten
```
schnee     | hand   | uhr 3 9 1; trocken; warte 900; sicht 0 -14 200 9 .8
schneeweit | hand   | uhr 3 9 1; trocken; warte 900; sicht 0 -14 200 28 .9
verweht    | hand   | uhr 3 9 1; trocken; warte 900; schnee 1 1; warte 1200; sicht 0 -14 200 9 .8
abend      | hand   | uhr 3 18 1; trocken; warte 1500; sicht 0 -14 200 7 .8
matsch     | hand   | uhr 1 9 1; regen; warte 1500; sicht 2.5 46.5 200 7 .9
wild       | hand   | uhr 3 13 1; trocken; warte 1500; tier reh 7 60 .8
woelfe     | woelfe | uhr 3 2.5 1; vergeht 1; uhr heute 11; warte 5; sicht -70 44 200 8 1
kampf      | ring   | uhr 3 9 1; trocken; warte 5; raub -70 -7 8 6; bis jemand Tot 200; warte 400; nah Tot 6 20 .8
kampfsommer | ring  | uhr 1 10 1; trocken; warte 5; raub -70 -7 8 6; bis jemand Tot 200; warte 400; nah Tot 6 20 .9
faellen    | hand   | uhr 3 9 1; trocken; warte 5; bis jemand Faellen 600; warte 200; nah nochmal 5 60 .7
wasser     | hand   | uhr 1 10 1; trocken; warte 5; sicht -6 -7 290 5 .9; warte 5; tu 31 Giessen 30 -6 -8 0; warte 80
asche      | kirche-turm | uhr 1 10 1; trocken; warte 12; sicht 89.5 -96.5 200 5 .8
```
Der Stand `woelfe` ist `b4-tag60` mit `"winter": {"streng": 5, "markt": 1}`.

## Bewegung
Nichts davon bewegt sich. Ein Abdruck entsteht, wenn der Fuß aufsetzt. Schnee füllt ihn in 70 s Schneefall, sonst hält er 15 min. Im Matsch sind es 4 min. Blut trocknet nach 2,5 bis 4 min, in starkem Regen in unter einer Minute. Späne liegen 18 min und sinken dann ein. Alle Zeiten sind Spielzeit, in der Pause steht sie.

## Zusammenspiel
| | Antwort | Ansicht |
|---|---|---|
| Wetter | Regen weicht getretene Wege auf, dann halten sie Sohlen und Räder, und er wäscht Blut weg. Schneefall füllt Abdrücke, deckt Blut und Späne | matsch, verweht |
| Wind | keine | |
| Jahreszeit | Abdrücke im Schnee gibt es nur, wo er liegt, mit dem Tauen sind sie weg. Blut ist im Schnee heller rot, Wasser macht ihn grau | schnee, kampf |
| Uhrzeit | Die Schattenseite der Sohle folgt der Sonne, nachts dem Mond | abend |
| Nachbarn | Nichts unter Dächern, auf Pflaster, Fels, Eis, Treppen, im Bach. Blut liegt auf dem Boden, nicht auf Beinen und Toten | kampf |

Kosten: siehe unten, KOSTEN

## Offen
- Kahle Stellen auf der Weide (`fleck()` in `zimmerei/src/platz.rs`, am Trog und vor dem Gatter) haben einen Rand wie ausgeschnitten, im Schnee fällt es am meisten auf. Vorschlag: die Stelle als `Stoff` in `fleck.rs` legen oder den Boden sie malen lassen. Im Hausshader geht es nicht ohne `discard`, das kostet an allen Häusern.
- Karren wenden auf der Stelle, dann knickt ihre Furche in einer Spitze. Vorschlag: Bogen im Weg des Karrens (`hof.rs`).
- Wer auf Schnee über einem zugefrorenen Bach geht, hinterlässt nichts, weil `grund()` Wasser und Eis ausnimmt. Vorschlag: Eis mit Schnee darauf wie Schnee behandeln.
- Von weit her, ab 28 m, sieht man einzelne Pfoten kaum noch, nur die Kette. Das ist die wahre Größe.
