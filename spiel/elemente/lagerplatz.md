# Lagerplatz

## Was es ist
Womit ein neues Dorf anfängt, solange es keine Burg gibt: für jede Familie ein Zelt, ein größeres für Herrschaft und Vogt, der Reisekarren mit der Ladung, die Feuerstelle mit drei Sitzstämmen und gespaltenem Holz. Alles steht vor dem künftigen Burgtor, der Baugrund dahinter bleibt frei.
Umfasst: `Zier::Reisewagen`, `Zier::Feuerholz`, `zimmerei::lagerplatz::zelt`, zelt.gdshader.

Das Zelt der Räuber ist ein anderes (`Zier::Zelt`, `zimmerei/src/lager.rs`). Flammen, Glut und Rauch: [feuer-rauch.md](feuer-rauch.md). Der Wagen unter der Plane: [karrenschuppen.md](karrenschuppen.md).

## Wo im Code
| Datei | Was |
|---|---|
| `zimmerei/src/lagerplatz.rs` | `form`: Maße und Farben der vier Zelte. `haut`: das Tuch von First bis Saum, `klappe`, `flicken`, `vordach`, `volant`. `gestell`: Stangen, Schnüre, Pflöcke, Stroh, Decken. `reisewagen`, `feuerholz` |
| `godot/shader/zelt.gdshader` | Wind, Klappen, Nähte, Nässe, Schnee, Licht durch den Stoff, Fallen, Falten, Rollen |
| `bild/src/lagerplatz.rs` | `lager`: die einzige Stelle, die die Regeln fragt. `Zelt::weiter`: auf und zu, Laterne, Abbau. `plaetze`: wo jede Ware auf oder neben dem Karren liegt. `stuecke`: Feuer, Stämme und Holz für `aufbau.rs` |
| `bild/src/tuer.rs` | `Gang::zelt`: zwischen den Klappen hinein und hinaus |
| `bild/src/haeuser.rs` | Lässt Bau 0 weg, solange `statt_burg` gilt |
| `bild/src/spiel/zeichnen.rs` | `flaechen`: die getretene Erde um Feuer, Zelte und Karren |

## Weitere Art hinzufügen
Ein Zweig in `form` und `ZELTE` eins höher. Welche Familie welches bekommt, steht in `Lagerplatz::zelt` (`haushalt % 3`). Den Reisekarren baut `zier::wagen`, er folgt also dem Ochsenkarren.
Danach `cargo test` in `zimmerei`, `werkzeug/bau` und die Ansichten unten.

## Ansichten
`lagerplatz ZELTE [LADUNG] [BURG]` stellt das Lager vor die Burg eines fertigen Dorfes, ohne dass die Regeln davon wissen: Zahl der Zelte, Anteil der Ladung, Fortschritt der Burg. Ohne Zahl steht die Burg, und das Lager wird abgebaut. Eines weniger als zuvor: Eine Familie zieht aus.
```
ANSICHTEN
```

## Bewegung
- Das Tuch atmet zwischen den Pflöcken, Böen drücken die Seite ein, auf der sie stehen. Eine Klappe ist zurückgeschlagen und festgebunden, die andere spielt im Wind. Sie gehen auf, wenn jemand davor steht, und zu, wenn nachts einer drin schläft.
- Zieht eine Familie aus, lösen sich erst die Schnüre, dann fällt das Tuch von vorn nach hinten (4 s), wird zur Mitte gelegt und gerollt (6,5 s). Es beginnt, sobald ein Erwachsener in der Nähe ist, spätestens nach 25 s. Die Rolle nimmt mit, wer aus der Familie mit freien Händen vorbeikommt.
- Ist die Burg fertig, gehen Feuer, Stämme, Zelte und zuletzt der Karren nacheinander, je Zelt 9 s versetzt.
- Jedes Stück der Ladung hat seinen festen Platz. Wird eines geholt, bleiben alle anderen liegen.

## Zusammenspiel
ZUSAMMENSPIEL

## Offen
OFFEN
