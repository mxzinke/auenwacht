# Bauernhof

## Was es ist
Ein langes Strohdachhaus mit Vieh und Vorrat: Weide mit Tor, Unterstand und Trog, offener Ochsenstall, Heuhaufen, Misthaufen, Dreschtenne, dazu die Zäune um Felder, Weiden und Gärten.
Umfasst: `Art::{Bauernhof, Weide, Ochsenstall}`, `Zier::{Heuhaufen, Misthaufen, Tenne, Futterheu, Gatter, Zaun, Lattenzaun, Flechtzaun, Lattenfeld, Flechtfeld, Zaunpfosten}`, `Zeug::{Heuhaufen, Misthaufen, Tenne, Lattenzaun, Flechtzaun}`

## Wo im Code
- Haus: `langhaus` in `zimmerei/src/dorf.rs`. Ochsenstall, Weide, Unterstand, Tröge, Tenne: `zimmerei/src/land.rs`.
- Alles, was in Haufen liegt: `zimmerei/src/heu.rs`. `Huegel` ist die Form, `haufen` das Heu, `krippe` das Futter, `mist` der Mist. `Werk::geschuettet` markiert, was an den Seiten keinen Schnee hält, `Werk::wasser` das Wasser im Trog.
- Zaun: `zaunfeld`, `zaunpfosten`, `torpfosten`, `fluegel`, `latte` in `land.rs`. Je Stoß steht ein Pfosten. Das Tor ist in der Mitte der Front und zwei Felder breit; bei ungerader Zahl (Weide: 7) bleibt von den Nachbarfeldern je die halbe Länge. Dieselbe Rechnung steht in `Bau::feldzaun` (`regeln/src/hof.rs`) und `doppelte_zaeune` (`regeln/src/bauen.rs`): zusammen ändern.
- Zäune, Haufen und Tenne am Haus: `hof_roh` und `tenne_suchen` in `regeln/src/hof.rs`, gezeichnet in `bild/src/hof.rs`. Das Tor schwingt in `bild/src/haeuser.rs`.
- Kahler Boden an Trog, Tor und Unterstand: `WEIDE_KAHL` in `landschaft/src/boden.rs`. `kraut.rs` lässt dort die Büschel weg.
- Trog der Schafe 3,756 | 3,583: in `land.rs`, `TROG` in `bild/src/tiere/futter.rs`, `am_hang` in `bild/src/haeuser/form.rs`, `WEIDE_KAHL`. Trog der Schweine: `Bau::sautrog`. Heu im Winter: `HEUPLATZ` in `regeln/src/tenne.rs`.
- Heu im Ochsenstall: Wer den Haufen verschiebt, verschiebt den Fressplatz des Ochsen mit (`am_haus` in `futter.rs`).
- Dreschen, Heu bringen: `regeln/src/tenne.rs`.

## Weitere Art hinzufügen
- Heuhaufen: eine Zeile in `ARTEN` in `heu.rs`. In den Höfen kommen drei vor (`saat % 3` in `Hoefe::stueck`), für eine vierte dort die 3 ändern. Danach `heu` und `schneeheu` ansehen.
- Kahle Stelle auf der Weide: eine Zeile in `WEIDE_KAHL`.
- Zaun: in `fuellung` ein weiterer Zweig, aus der Nähe und von fern.

## Ansichten
Den Stand mit einem Hof, der von allen Seiten frei steht, macht
`cargo run --profile schnell -p regeln --example hofstand -- b1-tag6.json hof.json`. Haus 282, Acker 288, Weide 289, Ochsenstall 290. Mit `steil` dahinter steht derselbe Hof am steilsten Hang, der ihn noch trägt (`hof-steil.json`).
```
tor       | hof | uhr 1 11 1; trocken; warte 12; am 289 0 7 0 8 .3
weide     | hof | uhr 1 11 1; trocken; warte 12; am 289 0 0 20 22 .4
heu       | hof | uhr 1 11 1; trocken; warte 12; am 282 5.8 -1.6 60 7 .4
alles     | hof | uhr 1 11 1; trocken; warte 12; am 282 2 5 20 62 .75
trogregen | hof | uhr 1 9 1; regen; warte 40; am 289 3.76 3.58 20 4 .6
mist      | hof | uhr 3 12 2; trocken; warte 12; am 282 -6.1 -2.1 -70 7 .5
stall     | hof | uhr 3 8.2 2; schnee 1 0; warte 30; am 290 0 1 15 9 .2 1.2
schneeheu | hof | uhr 3 8.2 2; schnee 1 0; warte 30; am 282 5.8 -1 60 6 .3
toroffen  | hof | uhr 1 11 1; trocken; warte 12; tu 30 Stehen 90 61.7 8.45 20; warte 10; am 289 0 7 0 7 .45
hang      | hof-steil | uhr 1 11 1; trocken; warte 12; am 289 0 0 20 20 .4
```

## Bewegung
- Die Torflügel der Weide schwingen nach innen, sobald jemand auf 2,4 m heran ist, und fallen danach zu. Die am Acker stehen offen.
- Der Mist dampft: im Winter den ganzen Tag, im Frühling und Herbst nachts und bis 10 Uhr, im Sommer nur vor 7. Er steht als `Qualm::Mist` in `FAHNEN` (`bild/src/haeuser/rauch.rs`), wann er steigt, sagt `Hoefe::zeige` in `bild/src/hof.rs`. Zu sehen bis 60 m.
- Übers Wasser im Trog ziehen Streifen, mit dem Wind schneller. Jeder Tropfen malt einen Ring.
- Still stehen Heu, Zaun, Seile und Tenne.

## Zusammenspiel
| | Antwort | Ansicht |
|---|---|---|
| Wetter | Regen macht Heu und Holz dunkler und malt Ringe in den Trog. Schnee liegt oben auf dem Heu, nicht an seinen Seiten, nicht in Krippe und Stall. Auf dem Mist schmilzt er bis auf wenige Flecken | trogregen, stall, schneeheu, mist |
| Wind | Dampf und Trogwasser | mist |
| Jahreszeit | Im Winter liegt Heu auf der Weide, sobald es jemand bringt. Klee blüht nicht unter dem Schnee | stall |
| Uhrzeit | Dampf in der Kälte, Laterne am Stall | mist |
| Hang | Zaun, Tor und Füße folgen dem Boden, Dach und Trog bleiben gerade. Wie weit das Dach reicht, steht in `am_hang`: Wer den Unterstand größer baut, ändert es dort mit | hang |
| Nachbarn | Wo zwei Felder aneinander liegen, steht ein Zaun. Die Tenne liegt nie auf dem Trog der Schweine, in alten Dörfern zieht sie um fünf Uhr früh um | alles |

Dreiecke, vorher und jetzt: Weide 14 963 und 15 843, Ochsenstall 13 388 und 13 672, Acker 5 363 und 8 804 (die Vogelscheuche), Bauernhof 25 928 und 26 180. Mit `passe` abwechselnd gegen den alten Shader, Weide im Regen aus 26 m in 2560x1664, »Chip«: alt 209,5 und 210,6, neu 210,6 ms.

`fuellung` und `zaunpfosten` stehen auch um die Gärten der Wohnhäuser, `heu::haufen` auch im Burghof (`innenhof.rs`), `trog` auch im Ochsenstall. Die Zweige für `UV.y` unter -450 in `haus.gdshader` treffen nur Heu, Mist und Trogwasser.

## Offen
- Schafe stehen im Regen auf der Wiese statt unter dem Dach und gehen nie an den Trog, das Schwein schon (`futterplatz` in `bild/src/tiere/futter.rs`). Vorschlag: bei Regen ein Platz unter dem Unterstand, ab und zu einer am Trog.
- Trog im Ochsenstall: Das Wasser bleibt im Winter offen und dunkel, es friert nicht. Vorschlag: im Zweig für Trogwasser in `haus.gdshader` bei `schnee` ein heller Rand aus Eis.
- Tenne im Schnee: Auf den Brettern liegt Schnee, auch während darauf gedroschen wird. Vorschlag: Bretter mit `Werk::gewischt` bauen, solange jemand drischt.
- Unterstand der Weide: Regen fällt durchs Dach, und auf dem kahlen Fleck darunter steht eine kleine Pfütze (`trogregen`, dann `am 289 0 0 20 22 .4`). `Boden::zeige` in `landschaft/src/boden.rs` lässt Weiden bei `dach()` aus. Vorschlag: `dach()` Mitte und Maß des Unterstands geben statt der ganzen Weide, und `boden.gdshaderinc` malt unter einem Dach keine Pfütze.
