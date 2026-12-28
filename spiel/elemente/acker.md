# Acker und Beet

## Was es ist
Ein eingezäunter Acker mit fünf Bahnen Korn, das keimt, wogt, reif wird und Büschel für Büschel unter die Sichel kommt, und das Kohlbeet neben jedem Wohnhaus mit Kohl, Bohnen an Stangen und Blumen. Den Zaun baut das Haus, die Vogelscheuche hat ein eigenes Blatt.
Umfasst: `Art::Acker`, `Haltung::{Saeen, Sicheln, Jaeten}`, `korn.gdshader`, `aehren.gdshader`, `scholle.gdshader`, `kohl.gdshader`, `ranke.gdshader`.

## Wo im Code
- Korn: `landschaft/src/korn.rs`. Fünf Formen: `waende` (Ährenkarten, tragen das Feld von fern), `halme` (bis 34 m), `stoppeln`, `schollen`, `blumen`. Gepflanzt wird einmal (`bueschel`), danach ändern sich nur vier Zahlen, `Stand`: Höhe, Gold, wie weit geschnitten, wie weit umgegraben. `soll` rechnet sie aus den Regeln, für die Äcker der Nachbarherren `nebenan` aus dem Tag im Jahr.
- Beet: `landschaft/src/beet.rs`, genauso. `sorte` sagt, welche Reihe was trägt.
- Shader: `korn`, `aehren`, beide mit `korn.gdshaderinc` (Farbe, Wachsen, Wogen), `scholle`, `kohl`, `ranke`. Erde und Reif darauf für Schollen und Kohlhügel: `krume.gdshaderinc`.
- Furchen im Boden: `furche()` und der Zweig für den Acker in `boden.gdshaderinc`. Ihre Lage malt `boden.rs` nach `korn::REIHE` und `beet::REIHE`, sonst stehen die Reihen neben den Furchen.
- Regeln: `regeln/src/not.rs` (`felder_wachsen`, wer was tut), `bauen.rs` (`mahd`, `mahd_bei`, `schnitt`, `umbruch`: der Weg der Schnitter, 75 m in fünf Bahnen. Auf ihm wird auch umgegraben).

## Weitere Art hinzufügen
- Noch etwas im Feld (Distel, andere Blume): eine Form wie `blumen()`, in `Korn::neu` hinten an `formen`, in `saeen` an die gleich lange Liste mit Reichweite, in `zeige` an die Liste, wann man es sieht. Danach `nah-hoch`, `fern`, und im Herbst, ob sie weg ist.
- Eine Gemüsesorte: eine Form, eine Zeile in `STUFEN`, ein Zweig in `sorte`. Was das Messer nimmt, bekommt `KOPF`. Danach die Ansichten `beet`.
- `live 'acker 288 .6 12 25'` stellt ein Feld auf jeden Stand: Wuchs, Garben noch ungeschnitten, Garben im Jahr. `alle` statt der Nummer nimmt alle, die Nummer eines Wohnhauses sein Beet.

## Ansichten
```
brache     | hof | uhr 0 11 0; trocken; acker 288 0; warte 12; am 288 0 0 20 22 .5
umbruch    | hof | uhr 0 11 0; trocken; acker 288 .05; warte 12; am 288 -3 0 20 5 .4
nah-stoppel| hof | uhr 1 11 5; trocken; acker 288 .02 0 25; warte 12; am 288 0 0 20 5 .4
nah-keimt  | hof | uhr 0 11 1; trocken; acker 288 .27; warte 12; am 288 0 0 20 5 .4
nah-halb   | hof | uhr 1 11 0; trocken; acker 288 .6; warte 12; am 288 0 0 20 5 .4
nah-hoch   | hof | uhr 1 11 3; trocken; acker 288 1 25 25; warte 12; am 288 0 0 20 5 .4
schnitt    | hof | uhr 1 11 4; trocken; acker 288 .6 12 25; warte 12; am 288 0 0 20 22 .5
fern       | hof | uhr 1 11 4; trocken; acker alle 1 25 25; warte 12; am 288 0 0 20 48 .7
frost      | hof | uhr 3 11 1; trocken; schnee .45 0; acker 288 .3; warte 30; am 288 0 0 20 22 .5
winter     | hof | uhr 3 11 1; trocken; schnee 1 0; acker 288 .3; warte 30; am 288 0 0 20 22 .5
sturm      | hof | uhr 1 9 1; gewitter; wind 2.2 110; acker 288 1; warte 40; am 288 0 0 20 14 .4
beet       | hof | uhr 1 11 2; trocken; acker 5 1; warte 12; am 5 -6 0 -60 9 .55
beet-ernte | hof | uhr 2 11 0; trocken; acker 5 1 5; warte 12; am 5 -6 0 -60 9 .55
beet-winter| hof | uhr 3 11 1; schnee 1 0; acker 5 0; warte 12; am 5 -6 0 -60 9 .55
```
Eine Ernte von Anfang an: Stand `b1-tag26`, Acker 191, `uhr 1 9 4; acker 191 1 25 25`, dann mehrmals `warte 20; foto …`.

## Bewegung
- Das Korn wogt mit dem Wind (`wogt`), je höher, desto weiter, und weicht aus, wo jemand geht. Der Kohl zittert nur an den Rändern. Schollen, Stoppeln und Stangen stehen still.
- Die Regeln lassen um Mitternacht wachsen. Zu sehen ist es über Minuten (`waechst`), nie als Ruck.
- Unter der Sichel sinken die Halme zur Seite, liegen und sind mit der Garbe fort. Beim Graben hebt sich die Erde auf den letzten anderthalb Metern hinter dem Spaten.

## Zusammenspiel
| | Antwort | Ansicht |
|---|---|---|
| Wetter | Regen macht Erde und Korn dunkler. Angeschneit liegt es weiß auf den Schollen, unter geschlossener Decke sind sie fort und die Saat schaut in Reihen heraus | frost, winter |
| Wind | siehe Bewegung | sturm |
| Jahreszeit | Mohn und Kornblumen blühen von Mai bis zur Ernte, die Blumen im Beet von Mai bis Herbst. Die Bohnenstangen bleiben auch im Winter | nah-hoch, beet-winter |
| Uhrzeit | nur das Licht, nachts der Schein der Fenster | |
| Nachbarn | Wo die Torflügel stehen, wächst nichts. Krähen picken auf frischer Erde | schnitt |

Kosten, `passe` 2560x1664 aus 20 m, Arbeit des Chips vorher und jetzt: umgegraben 109 und 105 ms, hohes Korn 128 und 128 ms. Die Schollen sind mit Absicht nicht ausgeschnitten (kein ALPHA) und nur von vorn gemalt: Mit dem Shader des Kohls kosteten sie 10 ms mehr.

## Offen
- Wer gräbt oder sät, steht irgendwo im Feld statt an der Kante. Das löst `element/feld-waldarbeit`. Beim Zusammenführen gibt es in `korn.rs` eine Stelle zu klären: `umbruch` ist auf beiden Seiten gleich, sonst gilt die Fassung mit `naeher(…, eile, …)`.
- Der Erdklumpen auf dem Spaten leuchtet orange, die Erde daneben ist braun. Er kommt aus `bewegung/geraete.py`, danach müssten die glb neu gerechnet werden. Vorschlag: Farbe von `beet::ERDE`.
- Kein Pflug und kein Ochse vor dem Acker, es wird von Hand umgegraben. Ein Pflug ist eine neue Arbeit in den Regeln.
- Die geschnittenen Garben stehen nirgends zum Trocknen auf dem Feld, jede geht sofort zum Hof. Vorschlag: `garben` minus `reif` als Hocken auf den Stoppeln, bis der Karren kommt.
