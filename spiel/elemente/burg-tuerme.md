# Türme der Burg

## Was es ist
Bergfried, zwei Türme am Tor und bis zu vier in der Ringmauer, dazwischen Zinnen, Strebepfeiler und der hölzerne Wehrgang, auf dem man durch jeden Turm hindurch rundum gehen könnte. Oben drehen sich Fahnen in den Wind. Die Burg wächst in fünf Stufen (0 bis 4), jeder neue Teil steht dabei im Gerüst.
Umfasst: `Art::{Bergfried, Rundtuerme, Stadtburg}`, fahne.gdshaderinc. Palas, Kapelle, Hof und Wirtschaftsbauten gehören zum Kern der Burg.

## Wo im Code
- Form: `zimmerei/src/burg.rs`. `wandtuerme(stufe)` und `tortuerme(stufe)` sind die Tabellen, `fried(stufe)` ist der Bergfried. `strecken()` rechnet daraus die Mauerstücke von Turm zu Turm. Danach richten sich Zinnen, Pfeiler, Geländer, Türen und das Dach auf dem Wehrgang (`verdeckt`, `hurdendach`). `aufgang` ist die Treppe am Tor, `geruest` das Gerüst.
- Der einzelne Turm: `Turm::baue` in `zimmerei/src/turm.rs`. Mühle, Wachturm, Stadttor und Eckturm benutzen ihn oder seine Teile mit.
- Würfel: Jeder Teil hat eigene (`teil(w, nr)` in `burg()`, `an` in `innenhof.rs`). Was eine Stufe weiter gleich bleibt, muss Dreieck für Dreieck gleich sein, sonst reißt `schnitt` in `bild/src/haeuser/form.rs` es beim Bauen ab. Ein Dach ohne Ziegel während des Bauens heißt: Die Würfel sind verrutscht.
- Fahnen: `zimmerei/src/fahne.rs` legt sie flach hin und schreibt die Art in `UV.x`, `godot/shader/fahne.gdshaderinc` bewegt und bemalt sie. `haus.gdshader` und der Schattenshader in `bild/src/formen.rs` binden es ein. Alle Fahnen, die `burg::wimpel`, `burg::langbanner` oder `fahne::banner` rufen, sind dieselben: Stadtmauer, Tor, Kirche, Feste.
- Farbe der Dächer: `BURGBRAND` in `bild/src/haeuser.rs`, für die fertige Burg und ihre Baustelle.
- Gerüst: `zimmerei::burg_geruest`, dieselbe Rüstung wie an der Kirche. Wann es steht, sagt `ruestung` in `bild/src/haeuser.rs`: bis 0,4 hinauf, ab 0,88 von oben wieder ab.
- Licht: `bau.lichter`, `bild/src/haeuser.rs` nimmt bei Burg und Kirche die ersten acht.

## Weitere Art hinzufügen
- Ein Turm mehr: eine Zeile in `wandtuerme` (Ort, Halbmesser, Höhe, Kopf, Fahne). Mauer, Wehrgang, Türen und Gerüst finden ihn selbst. Danach `rund` und `bau4` ansehen.
- Eine andere Fahne: `Fahne { … }.haenge(…)` in `fahne.rs`, ein neues Bild darauf in `Zeichen` und `fahnenfarbe`.
- Das Wappen eines Nachbarn: `banner_von` und `langbanner_von` mit einer Lage aus `bild/src/wappen.rs` (`fahne(nr)`, `behang(nr)`). Gemalt wird es in `zimmerei/src/heraldik.rs`, ansehen mit `mast` und `musterbogen` (WERKZEUGE.md).
- Danach `cargo test` in `zimmerei`: Stufe 4 darf aus der Nähe 114 000 Dreiecke haben und liegt dicht darunter. Wer etwas dazusetzt, spart an anderer Stelle. `Werk::seiten` baut Steine ohne die Seiten, die in der Wand stecken.

## Ansichten
```
spiel      | stufe4 | uhr 1 10 1; trocken; warte 12; am 1 0 0 30 46 .5 5
vorn       | stufe4 | uhr 1 10 1; trocken; warte 12; am 1 0 4 0 34 .2 5
tor        | stufe4 | uhr 1 10 1; trocken; warte 12; am 1 3 10 20 15 .25 4
hurde      | stufe4 | uhr 1 10 1; trocken; warte 12; am 1 10 -6 130 22 .4 4
hinten     | stufe4 | uhr 1 10 1; trocken; warte 12; am 1 0 -6 180 34 .4 6
krone      | stufe4 | uhr 1 10 1; trocken; warte 12; am 1 -6.1 -2.85 200 20 .2 17
stufe1     | stufe4 | burg 1; uhr 1 10 1; trocken; warte 12; am 1 0 0 30 38 .5 4
stufe2     | stufe4 | burg 2; uhr 1 10 1; trocken; warte 12; am 1 0 0 30 38 .5 4
stufe3     | stufe4 | burg 3; uhr 1 10 1; trocken; warte 12; am 1 0 0 30 42 .5 5
wehrgang   | stufe4 | burg 3; uhr 1 10 1; trocken; warte 12; am 1 4.5 9.5 215 9 .75 2.5
bau1       | stufe4 | uhr 1 10 1; trocken; warte 12; burg 0 .45; am 1 0 0 30 38 .5 4
bau2       | stufe4 | uhr 1 10 1; trocken; warte 12; burg 1 .3; am 1 0 0 30 38 .5 4
bau3       | stufe4 | uhr 1 10 1; trocken; warte 12; burg 2 .35; am 1 0 0 30 42 .5 5
bau4       | stufe4 | uhr 1 10 1; trocken; warte 12; burg 3 .5; am 1 0 0 30 46 .5 6
flaute     | stufe4 | uhr 1 10 1; trocken; wind .05 90; warte 12; am 1 2 10 0 20 .1 9
wind       | stufe4 | uhr 1 10 1; trocken; wind .6 90; warte 12; am 1 2 10 0 20 .1 9
sturm      | stufe4 | uhr 1 8 1; gewitter; wind 2.2 270; warte 12; am 1 2 10 0 20 .1 9
nacht      | stufe4 | uhr 1 23.5 1; trocken; warte 12; am 1 0 6 0 30 1. 2
winter     | stufe4 | uhr 3 8 1; schneefall; warte 12; am 1 0 0 30 46 .5 5
fern       | stufe4 | uhr 1 10 1; trocken; warte 12; am 1 0 0 30 110 .5 5
```

## Bewegung
- Wimpel und Banner: drehen sich um den Mast in den Wind, hängen bei Flaute in Falten herab, stehen im Sturm waagrecht und schlagen mit der Spitze. Der Schatten macht es mit. Jede in ihrem eigenen Takt, nach ihrem Ort.
- Die langen Tücher am Tor heben sich unten von der Mauer ab, nie in sie hinein.
- Gerüst: wächst mit dem Mauerwerk und wird mit den letzten Ziegeln abgeschlagen.
- Still stehen mit Absicht: Fallgitter und Torflügel.

## Zusammenspiel
| | Antwort | Ansicht |
|---|---|---|
| Wetter | Regen macht Stein und Ziegel dunkel. Schnee liegt auf Dächern, Zinnen, Pfeilern und Wehrgang, unter dem Dach des Wehrgangs nicht | winter, zustaende |
| Wind | alle Fahnen, wie der Rauch daneben | flaute, wind, sturm |
| Jahreszeit | nur Schnee und Licht | zustaende |
| Uhrzeit | Turmstuben leuchten, Laternen brennen am Tor und oben, wo die Treppen auf den Wehrgang kommen | nacht |
| Nachbarn | Palas und Kapelle stehen frei neben den Türmen, das Dach auf dem Wehrgang läuft in beide Türme hinein, das Treppentürmchen wächst aus dem Dach des Bergfrieds | hurde, krone |

## Offen
- Auf dem Wehrgang geht niemand, und am Gerüst der Burg klettert niemand. An der Kirche und an Häusern und Türmen tun sie es (`aufstieg` in `bild/src/leute/klettern.rs`). Vorschlag: eine Wache je Nacht auf dem Wehrgang, Wege und Höhen aus `GANG` und `aufgang`.
- Turm rechts vorn: Im Winter rutscht der Schnee auf einem Viertel des Kegels ab, der Rand folgt den Ziegeln und nicht der Neigung. Das ist die Regel »Even a full cover has slid off« in `haus.gdshader`, sie gilt für alle Dächer.
- Türen und Schießscharten sind dunkle Flächen hinter einem Blatt, sie gehen nicht auf.
- Stufe 4 hat fast keinen Platz mehr im Dreiecksmaß. Der Palas allein braucht 31 000.
- Titelbild: In der Titelstadt steht eine Burg der Stufe 3. Die gemalten Bilder (`godot/bilder/titel*`) zeigen noch ihre braunen Dächer und die alten Fahnen, beim Überblenden springt sie auf Rot. Vorschlag: `werkzeug/titelbild` einmal rufen, wenn alle Elemente zusammengeführt sind.
