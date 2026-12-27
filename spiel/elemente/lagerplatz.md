# Lagerplatz

## Was es ist
Womit ein neues Dorf anfängt, solange es keine Burg gibt: für jede Familie ein Zelt, ein größeres für Herrschaft und Vogt, der Reisekarren mit der Ladung, die Feuerstelle mit Sitzstämmen, Klötzen und gespaltenem Holz. Alles steht vor dem künftigen Burgtor, der Baugrund dahinter bleibt frei.
Umfasst: `Zier::Reisewagen`, `Zier::Feuerholz`, `Zier::Sitzklotz`, `zimmerei::lagerplatz::zelt`, zelt.gdshader.

Das Zelt der Räuber ist ein anderes (`Zier::Zelt`, `zimmerei/src/lager.rs`). Flammen, Glut und Rauch: [feuer-rauch.md](feuer-rauch.md). Der Wagen unter der Plane: [karrenschuppen.md](karrenschuppen.md).

## Wo im Code
| Datei | Was |
|---|---|
| `zimmerei/src/lagerplatz.rs` | `form`: Maße und Farben der vier Zelte. `haut`: das Tuch von First bis Saum, `klappe`, `flicken`, `vordach`, `volant`. `gestell`: Stangen, Schnüre, Pflöcke, Stroh, Decken. `reisewagen`, `feuerholz`, `sitzklotz` |
| `godot/shader/zelt.gdshader` | Wind, Klappen, Nähte, Nässe, Schnee, Licht durch den Stoff, Fallen, Falten, Rollen |
| `bild/src/lagerplatz.rs` | `lager`: die einzige Stelle, die die Regeln fragt. `Zelt::weiter`: auf und zu, Laterne, Abbau. `plaetze`: wo jede Ware auf oder neben dem Karren liegt. `sitzholz`: unter jedem Sitzplatz ein Stamm oder ein Klotz. `stuecke`: Feuer, Sitze und Holz für `aufbau.rs`. `hoefe`: die getretene Erde |
| `bild/src/tuer.rs` | `Gang::zelt`: zwischen den Klappen hinein und hinaus |
| `bild/src/haeuser.rs` | Lässt Bau 0 weg, solange `statt_burg` gilt |

## Weitere Art hinzufügen
Ein Zweig in `form` und `ZELTE` eins höher. Welche Familie welches bekommt, steht in `Lagerplatz::zelt` (`haushalt % 3`). Den Reisekarren baut `zier::wagen`, er folgt also dem Ochsenkarren.
Danach `cargo test` in `zimmerei`, `werkzeug/bau` und die Ansichten unten.

## Ansichten
`lagerplatz ZELTE [LADUNG] [BURG]` stellt das Lager vor die Burg eines fertigen Dorfes, ohne dass die Regeln davon wissen: Zahl der Zelte, Anteil der Ladung, Fortschritt der Burg. Ohne Zahl steht die Burg, und das Lager wird abgebaut. Eines weniger als zuvor: Eine Familie zieht aus.
Alle auf `tal 5`, davor `ohne`, danach `warte 420`, bis das Feuer steht.
```
morgen    | uhr 0 7.2 2; trocken; lagerplatz 3 1 0; am burg 0 24 205 27 .5
oben      | uhr 0 7.2 2; trocken; lagerplatz 3 1 0; am burg 0 24 25 27 .5
feuer     | uhr 1 21.6 1; trocken; lagerplatz 3 1 0; am burg 0 23 60 13 .35
herr      | uhr 1 21.6 1; trocken; lagerplatz 3 1 0; am burg 6.6 19.6 330 8 .25
vordach   | uhr 0 7.2 2; trocken; lagerplatz 3 1 0; am burg -6.4 20.6 95 5 .15
karren    | uhr 0 7.2 2; trocken; lagerplatz 3 1 0; am burg 6.4 28.4 330 8 .4
regen     | regen; lagerplatz 3 1 0; am burg 0 24 25 22 .45
schnee    | uhr 3 10 2; schnee .9; lagerplatz 3 1 0; am burg 6.6 19.6 60 8 .35
baustelle | uhr 0 7.4 2; trocken; lagerplatz 3 1 0; warte 420; tempo 0; lagerplatz 3 .4 .45; am burg 0 14 25 34 .5
auszug    | uhr 0 7.2 2; trocken; lagerplatz 3 1 0; warte 60; lagerplatz 2 1 0; warte 60; am burg -5.2 27.6 60 9 .4
abbau     | uhr 0 7.2 2; trocken; lagerplatz 3 1 0; warte 420; lagerplatz; warte 900; am burg 0 24 25 27 .5
```
`begleite zeltrolle` folgt dem, der gerade ein gerolltes Zelt trägt.

## Bewegung
- Das Tuch atmet zwischen den Pflöcken, Böen drücken die Seite ein, auf der sie stehen. Eine Klappe ist zurückgeschlagen und festgebunden, die andere spielt im Wind. Sie gehen auf, wenn jemand davor steht, und zu, wenn nachts einer drin schläft.
- Zieht eine Familie aus, lösen sich erst die Schnüre, dann fällt das Tuch von vorn nach hinten (4 s), wird zur Mitte gelegt und nach vorn zum Eingang gerollt (6,5 s). Es beginnt, sobald ein Erwachsener in der Nähe ist, spätestens nach 25 s. Die Rolle nimmt mit, wer aus der Familie mit freien Händen vorbeikommt. Kommt 45 s lang niemand, ist sie weg, sobald keiner hinsieht.
- Ist die Burg fertig, schwindet die Ladung in 24 s Stück für Stück. Dabei gehen Feuer, Stämme, Zelte und zuletzt der Karren nacheinander, je Zelt 9 s versetzt. Auf der getretenen Erde wächst erst wieder Gras, wenn die Kamera woanders ist.
- Jedes Stück der Ladung hat seinen festen Platz. Wird eines geholt, bleiben alle anderen liegen.

## Zusammenspiel
| Was | Wie | Ansicht |
|---|---|---|
| Regen | Das Tuch wird vom First her dunkel, innen weniger. Unter den Zelten bleibt es trocken | `regen` |
| Schnee | Liegt auf flachen Bahnen und rutscht in Zungen von den steilen, der Saum bleibt frei | `schnee` |
| Uhrzeit | Morgens scheint die Sonne durch das Tuch, Nähte und Flicken bleiben dunkel. Abends hängt eine Laterne am First. Das Feuer brennt tags klein, abends hoch | `morgen`, `feuer`, `herr` |
| Baustelle | Die Burg wächst hinter dem Lager, es bleibt ganz stehen, bis sie fertig ist | `baustelle` |
| Leute | Sitzen auf dem, was `sitzholz` unter die Plätze der Regeln stellt. Der Weg ins Zelt geht am Mittelpfosten vorbei | |

Kosten: ein Zelt hat nah 4000 bis 4800 Dreiecke, ab 42 m höchstens 416, der Karren 7464 und 646 (ohne Ladung). Zeichenaufrufe je Zelt nah: Gestell, Tuch, Laterne, nachts das Glas, dazu ein Schatten. Karren: einer, je Ware einer, ein Schatten.

## Offen
- Die Regeln sind noch nicht angeschlossen. In `lager` gehören `welt.feuerstelle()`, `feuersitze()`, `karren()`, `zelte()` und `schlafplatz()` (als `HERR`), `statt_burg` ist `bauten[0].zeltlager`. Die Probe fällt dann weg.
- Bis dahin sitzt und schläft niemand im Lager, und Leute laufen durch das Feuer.
- Was neben dem Karren liegt, sperrt in den Regeln noch keinen Weg.
