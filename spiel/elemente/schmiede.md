# Schmiede

## Was es ist
Offene Hütte mit gemauerter Esse, Blasebalg, Amboss und Löschtrog, in der einer aus Eisen und Brennholz Werkzeug oder Klingen macht. Er zieht am Balg, bis das Eisen glüht, schmiedet es am Amboss, dreimal, und schreckt es im Trog ab.
Umfasst: `Art::Schmiede`, `Haltung::{Schmieden, Gluehen, Abschrecken}`, `Geraet::{glut, glut_2, glut_3, glut_4, roheisen, beil_roh, klinge_roh, balgdeckel, balgleder, balgstange, balggriff, zange, schmiedehammer}`, `Spur::Loeschtrog`, `gluheisen.gdshader`. Flammen und Glutbett teilt sie mit allen anderen Feuern (Blatt feuer-rauch), das Schild gehört zu den Zunftschildern (wind-nebel).

## Wo im Code
- Form: `schmiede()`, `esse()`, `amboss()`, `kohle()` und `wasserkasten()` in `zimmerei/src/gewerbe.rs`. Löschtrog, Schleifstein und Eisenstäbe vor der Hütte: `spuren.rs`. Zangen, Kohlenkörbe, Hufeisen: `Art::Schmiede` in `bild/src/hausrat.rs`.
- Ablauf: `griffe()` in `regeln/src/werk.rs`. Bewegung: »schmieden«, »gluehen«, »abschrecken« in `bewegung/arbeit.py`.
- Balg, Glut, Flammen und Licht: `Esse` in `bild/src/gewerk.rs`. `blaest()` sagt, wann die Luft kommt, danach richten sich auch die Funken.
- Glutbett: `glutbett()` in `bild/src/feuer.rs`, `glut.gdshader`. Es liegt in jedem Feuer, auch in Backofen, Sudkessel und Lagerfeuer.
- Eisen in der Zange: `eisen()` in `bild/src/leute/handgriffe.rs` gibt Form und Hitze (0 bis 1), `gluheisen.gdshader` die Farbe dazu.
- Schlag: `ablauf.rs` in `leute` sagt, wo der Hammer trifft. Funken, Dampf und Spritzer: `wirkung.rs`, Klang: `ton.rs`. Unter 0,7 Hitze heißt der Schlag »amboss_matt«: gleicher Klang, wenige Funken.
- Dieselbe Stelle zweimal: Die Ambossbahn liegt auf 0,7495. Dort trifft »schmieden« in `arbeit.py`, und dort entstehen in `ablauf.rs` die Funken. Zusammen ändern.

## Weitere Art hinzufügen
- Noch ein Werkstück: zwei Formen in `bewegung/geraete.py` (glühend mit dem Material »Glut«, kalt ohne), ein Zweig am Ende von `eisen()`. Wärmen, Auskühlen und Löschen gehen von selbst.
- Noch eine Einrichtung: eine Liste mehr unter `Art::Schmiede` in `hausrat.rs`. Die Schmieden im Dorf nehmen sie reihum. Links der Esse ist Platz, rechts zieht der Schmied am Balg.
- Balken und Wände der Esse stehen bei z −0,43 und −2,4. Wer sie rückt, rückt Zangen und Hufeisen mit.
Danach »esse«, »amboss« und »trog« ansehen.

## Ansichten
Den Stand macht `cargo run --profile schnell -p regeln --example werkstaetten -- hand.json schmiede.json Schmiede`, die Schmiede ist Haus 810.
```
haus      | schmiede | uhr 1 10 1; trocken; warte 60; am 810 0 0 20 15 .45 2
spiel     | schmiede | uhr 1 10 1; trocken; warte 60; am 810 0 0 20 40 .75
hinten    | schmiede | uhr 1 10 1; trocken; warte 60; am 810 0 0 150 11 .3 1.5
rauchfang | schmiede | uhr 1 10 1; trocken; warte 60; am 810 -1.4 -.8 -35 4.5 .25 1.2
esse      | schmiede | uhr 1 10 1; trocken; am 810 .2 -.7 40 2.6 .5 1.1; bis jemand Gluehen 1500; warte 200; zeichne 1; warte 60
amboss    | schmiede | uhr 1 10 1; trocken; am 810 .2 1.5 -30 2.4 .4 .75; bis jemand Schmieden 1500; zeichne 1; warte 45
trog      | schmiede | uhr 1 10 1; trocken; am 810 1 .5 20 1.9 .6 .9; bis jemand Abschrecken 1500; zeichne 1; warte 50
sturm     | schmiede | uhr 1 8 1; gewitter; wind 2.2 90; warte 60; am 810 0 1 30 12 .3 2; zeichne 1; warte 100
winter    | schmiede | uhr 3 14 2; trocken; am 810 .4 0 25 5.5 .3 1; bis jemand Gluehen 900; warte 180; zeichne 1; warte 45
```
»trog« liegt am Sommerabend, da sieht man den Schein der Glut auf Mauer, Boden und Schmied. Eine ganze Arbeit: nach `bis jemand …` mehrmals `zeichne 1; warte 35; foto …`. Ohne `zeichne 1` stehen nach einem `foto` Funken und Dampf.

## Bewegung
| Was | Wie | Dauer |
|---|---|---|
| Balg | Stange, Seil und Leder folgen der Hand. Bei jedem Zug lodern die Flammen auf, und ein paar kleine Funken steigen in den Rauchfang | 3,2 s je Zug |
| Eisen | Es liegt kalt in der Glut und wird dunkelrot, orange, gelb. Unter dem Hammer kühlt es bis Dunkelrot aus, dann muss es zurück | 9, 7 und 6 s im Feuer, je rund 29 s am Amboss |
| Funken | Sprühen beim Schlag aus dem Eisen, bei hellem viele, bei dunklem wenige | drei Schläge in 2,8 s |
| Abschrecken | Spritzer und Dampfstoß, die Glut verlischt, danach steigen noch Schwaden vom Wasser | 5,2 s |
| Glut | Atmet langsam, Stück für Stück anders, oben mit Asche. Ohne Schmied wird sie dunkler und röter, bis nur Kohle liegt | rund 4 min |
| Wasser im Trog | Zittert leicht | immer |

Absichtlich still: der Schleifstein und das Löschwasser draußen, daran arbeitet niemand.

## Zusammenspiel
| | Antwort | Ansicht |
|---|---|---|
| Wetter | Unter dem Dach wird nichts nass oder weiß. Der Trog draußen bekommt Ringe vom Regen | sturm, zustaende |
| Wind | Schild, Kaminrauch und Dampf gehen mit, Flammen auch | sturm |
| Jahreszeit | Keine eigene, der Schmied trägt im Winter Gugel | winter |
| Uhrzeit | Am Abend färbt die Glut Mauer, Boden und Schmied. Nachts arbeitet niemand, dann ist die Esse schwarz und ohne Licht | trog, zustaende |
| Nachbarn | Niemand läuft durch die Hütte, nur der Schmied. Eisen und Brennholz kommen aus dem Lager, der Werkzeugkasten geht dorthin | haus |

Aufwand: 14994 Dreiecke nah und 1653 fern (vorher 13291 und 1561), dazu je Schmiede ein Netz für den Hausrat. Keine Lampe und kein Durchgang mehr. Das Glutbett hat 936 Dreiecke statt 552, bei jedem Feuer. Mit `passe` nicht gemessen.

Was hier geändert wurde und andere mit trifft: Das Glutbett liegt in jedem Feuer und ist jetzt ein Haufen Kohlen, die aus den Fugen leuchten (angesehen an Lagerfeuer, Johannisfeuer, Backofen und Sudkessel).

## Offen
- Schleifstein vor der Hütte: Niemand schleift daran. Vorschlag: nach dem Abschrecken ein vierter Griff, das verlängert aber die Arbeit und ist damit eine Spielregel.
- `Geraet::brotglut` in `bewegung/geraete.py` braucht niemand mehr. Beim nächsten Rechnen der glb streichen.
