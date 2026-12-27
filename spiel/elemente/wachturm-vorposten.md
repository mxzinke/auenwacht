# Wachturm und Vorposten

## Was es ist
Der Wachturm steht rund und steinern neben dem Hof der Wachen, mit offenem Ausguck unter rotem Dach, darauf ein Türmchen mit Glocke und Wimpel. Der Vorposten im Wald ist derselbe Turm ganz aus Holz, auf vier Beinen und mit freier Leiter. Oben geht reihum eine Wache die Brüstung ab.
Umfasst: `Art::{Wachturm, Vorposten}`, `Zier::Strohmann`, `Wirkung::Ausguck`. Der hölzerne Bergfried der ersten Burg benutzt die Form des Vorpostens mit. Feuerkörbe gibt es nur im Räuberlager, sie gehören zu Feuer und Rauch.

## Wo im Code
- Form: `turm()` in `zimmerei/src/land.rs` für beide, `stein` unterscheidet sie. `plattform()` legt Dielen, Luke, Lukenblatt und Leiter, `sprosse()` ist die Linie der Leiter. Dächer und Glocke: `kegel()` und `laterne()` in `turm.rs`. Tür: `steintuer()` in `fachwerk.rs`. Strohmann: `strohmann()` in `zier.rs`.
- Orte: `fuss`, `luke` und `wache` in `bau.plaetze`. Daran hält sich das Bild, sonst kennt es keine Maße des Turms außer `RAND` und `STUBE`.
- Wer wann hinaufgeht: `regeln/src/ausguck.rs`. Für die Regeln steht er die ganze Zeit neben der Tür oder der Leiter, dort trifft man ihn, und von dort läuft er bei Alarm los.
- Wie er hinaufkommt und was er oben tut: `bild/src/leute/ausguck.rs`. Es führt ihn durch Tür und Luke und gibt ihn unten an den Regeln ab, `standort.rs` lässt ihn deren Weg nachlaufen.
- Glocke: `haeuser.rs` (schwingt), `ton.rs` (läutet vom Turm). Strohmann: `Puppe` in `bild/src/hof.rs`.
- Wer die Leiter ändert: Hände und Füße greifen nur an Leitern mit 30 cm von Sprosse zu Sprosse (`SPROSSEN` in `land.rs`) und mit ungefähr dieser Neigung (`LEHNT` in `bild/src/leute/ausguck.rs`).

## Weitere Art hinzufügen
Ein weiterer Turm mit Ausguck ruft `land::turm` oder legt selbst die drei Orte `fuss`, `luke` und `wache` an. Dazu gehört er in `ausguck()` neben `Wachturm` oder `Vorposten`. Hat er eine Tür (`bau.blatt`), sieht man die Wache erst ab der Höhe `STUBE` auf der Leiter, sonst von unten an. Danach `wt-luke`, `wt-wache` und `vp-wache` ansehen und die Probe `auf_dem_turm_steht_einer` laufen lassen.

## Ansichten
```
wt-ganz     | hand | uhr 1 11 1; trocken; warte 12; am 425 0 0 0 24 .12 6.5
wt-kopf     | hand | uhr 1 11 1; trocken; warte 12; am 425 0 0 20 10 .1 7.6
wt-dach     | hand | uhr 1 11 1; trocken; warte 12; am 425 0 0 60 11 .1 12
wt-unten    | hand | uhr 1 11 1; trocken; warte 12; am 425 0 0 40 9 -.5 6
wt-tuer     | hand | uhr 1 11 1; trocken; warte 12; am 425 0 2 25 7 .15 1.4
wt-luke     | dorf0 | uhr 1 11 1; trocken; warte 12; am 336 0.4 .8 250 3.6 .3 6.8
wt-wache    | dorf0 | uhr 1 14 1; lauf 125; warte 20; am 336 0 0 350 8 .15 7
strohmann   | hand | uhr 1 11 1; trocken; warte 12; am 425 4 .6 30 6 .15 1.2
wt-nachts   | dorf0 | lauf 177; warte 25; am 336 0 0 330 8 .15 7
vp-ganz     | dorf0 | uhr 1 11 1; trocken; warte 12; am 328 0 0 90 22 .1 6
vp-leiter   | dorf0 | uhr 1 11 1; trocken; warte 12; am 328 0 1.6 60 11 .12 3.6
vp-unten    | dorf0 | uhr 1 11 1; trocken; warte 12; am 328 0 1 0 7 -.6 5
vp-wache    | b4-tag60 | lauf 265; warte 25; am 803 0 0 200 10 .12 7.4
vp-winter   | dorf0 | uhr 3 11 2; warte 12; am 328 0 0 120 18 .2 6
```
`am 425` ist der Wachturm in `hand`, `am 336` der in `dorf0`, `am 328` ein Vorposten, `am 803` einer in `b4-tag60`. `lauf` springt, danach steht die Wache schon oben. Wer sie klettern sehen will, lässt die Zeit laufen: `stand dorf0; uhr 1 14 1; lauf 113; tempo 1; warte 330`, dann abwechselnd `foto …; warte 24` mit der Kamera von `wt-luke`. Den Alarm zeigt der Stand `turm-alarm` (Glocke: `am 336 0 0 90 3.4 .02 11.2`, Tür: `am 336 1 2.5 30 11 .3 1.4` nach 3 Sekunden). Neu machen: `Welt::ueberfall` in einem Beispiel von `regeln` rufen, während jemand oben steht, und speichern.

## Bewegung
- Am Wachturm geht die Wache durch die Tür, die sich dafür öffnet, kommt nach der Treppe aus der Luke, geht von Seite zu Seite die Brüstung ab und schaut dort 6 bis 15 Sekunden hinaus. Wer beim Laden Wache hat, steht gleich oben. Am Vorposten sieht man die ganze Leiter, Hand über Hand. Hinunter geht es denselben Weg.
- Gewechselt wird alle anderthalb Stunden, nachmittags von 14 bis 17 Uhr und nachts. Von halb elf bis Mitternacht bleibt der Turm leer, danach ist jeder zweite Wechsel frei, damit unten jemand Streife geht. Eine Wache allein bleibt nachts unten. Hat die Stadtmauer Aufgänge, stehen die Schützen dort und nicht auf dem Turm.
- Wer am Strohmann noch zu lernen hat, übt nachmittags zuerst und geht danach hinauf.
- Zu einem Vorposten geht an ruhigen Nachmittagen einer für eine Minute, wenn er vor der Dunkelheit dort ist. Er bricht spätestens kurz vor vier auf und nur, wenn auf dem Wachturm schon jemand steht. In den Probeständen kam das in acht Tagen ein- bis fünfmal vor. Lagern Räuber in der Nähe, lässt er es.
- Bei Alarm schwingt und läutet die Glocke 4 Sekunden, und wer oben ist, eilt hinunter und aus der Tür.
- Wimpel drehen sich in den Wind, siehe `burg-tuerme.md`.
- Der Strohmann nickt bei jedem Stich nach hinten und kommt nach gut zwei Sekunden zur Ruhe.
- Mit Absicht: Oben hat die Wache keinen Pfeil auf der Sehne, er stäche durch die Brüstung.

## Zusammenspiel
| | Antwort | Ansicht |
|---|---|---|
| Wetter | Regen macht Stein, Holz und Ziegel dunkler, Schnee liegt auf Dach und Türmchen, die Dielen darunter bleiben frei | zustaende, vp-winter |
| Wind | Der Wimpel weht, Glocke und Laterne nicht | zustaende |
| Jahreszeit | keine eigene, die Wache trägt im Winter, was sie unten auch trägt | vp-winter |
| Uhrzeit | Die Laterne am Wachturm brennt ab dem Abend, die Wache hat nachts ihre eigene dabei und leuchtet die Brüstung an. Am Vorposten bleibt es dunkel, nachts ist dort niemand | wt-nachts |
| Nachbarn | Der hölzerne Bergfried der ersten Burg hat dieselbe Luke und Leiter. `steintuer()` und `laibung()` teilen sich Turm und Burg | wt-tuer |

Aufwand: der Wachturm hat 8472 Dreiecke (vorher 8379), der Vorposten 7164 (vorher 6412), von fern je 1194 (vorher 1130 und 1014). Je Turm ein Knoten für die Glocke und zwei für das Türblatt, je Strohmann einer. Keine neue Lampe, kein neuer Schatten.

## Offen
- Alarm am Wachturm: Wer oben war, kommt erst nach einigen Sekunden aus der Tür und läuft den Regeln hinterher, nur 1,35-mal so schnell. Beginnt sein Kampf vorher, springt er dorthin. Vorschlag: In den Regeln bei Alarm die Zeit für den Abstieg abziehen. Das macht Wachtürme etwas schwächer und ist damit eine Frage des Spielgleichgewichts.
- Auf dem hölzernen Bergfried der ersten Burg steht niemand. Vorschlag: `ausguck()` und die drei Orte auch dort benutzen, wenn die Burg ihre Wachen auf den Wehrgang schickt.
- Wachen am Tor: `streife()` und `wehren()` in `regeln/src/streife.rs` suchen die eigene Nummer in `wachen()`. Wer gerade plant, steht dort aber nicht drin, also zählt sich jeder als der Erste und nimmt denselben Platz (gelesen, nicht im Bild nachgestellt). In `ausguck.rs` ist es mit `.chain([m])` gelöst. Vorschlag: dort ebenso, danach die Kampfproben laufen lassen.
- Feuerkorb: Am Wachturm hängt nur die Laterne. Ein Feuer oben wäre ein neues Ding und eine Lampe mehr, darum hier nicht erfunden.
