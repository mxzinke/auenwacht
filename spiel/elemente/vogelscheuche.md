# Vogelscheuche

## Was es ist
Ein alter Rock auf einem Kreuz aus zwei Latten, mit Stroh gestopft und gut 2 m hoch, auf jedem Acker eine. Vier Trachten, mit Spitzhut, Strohhut oder Mütze.
Umfasst: nichts mit eigenem Namen im Code, sie gehört zum Acker.

## Wo im Code
- Form: `zimmerei/src/scheuche.rs`. `Bahn` näht eine Stoffbahn über ein Netz von Punkten, `scheuche` setzt Hose, Rock, Schoß, Ärmel und Kopf zusammen, `gesicht`, `schal` und `hut` den Rest. Aus der Nähe (`w.nah`) mit Gesicht, Haaren, Flicken und Knöpfen, von fern ohne sie.
- Platz: 3,347 | 2,473 im Acker, vorn rechts neben dem Tor. Er steht dreimal: in `zimmerei/src/land.rs`, in `Welt::scheuche()` (`regeln/src/requisit.rs`), wo die Krähen der kleinen Geschichte landen (`Platz::Scheuche` in `klein.rs`), und in `Rohform::am_hang` (`bild/src/haeuser/form.rs`). Zusammen ändern.
- Wind: alles Lose geht durch `Werk::haengt` und schwingt im Vertex-Teil von `haus.gdshader` wie die Wäsche.

## Weitere Art hinzufügen
Eine Zeile in `TRACHTEN` in `scheuche.rs`: Farben von Rock, Hose, Schal, Flicken und Hut, dazu die Hutform. Eine neue Hutform ist ein Zweig in `hut`. Welche ein Acker bekommt, folgt aus seiner Saat. Danach `nah` und `sturm` ansehen.

## Ansichten
```
nah        | hof  | uhr 1 11 1; trocken; warte 12; am 288 3.35 2.47 20 4.5 .3
hinten     | hof  | uhr 1 11 1; trocken; warte 12; am 288 3.35 2.47 200 4.5 .2
spiel      | hof  | uhr 1 11 1; trocken; warte 12; am 288 3.35 2.47 20 32 .6
sturm      | hof  | uhr 1 9 1; gewitter; wind 2.2 110; warte 40; am 288 3.35 2.47 20 4.5 .3
schnee     | hof  | uhr 3 8.2 2; schnee 1 0; warte 30; am 288 3.35 2.47 20 5 .3
muetze     | hand | uhr 1 11 1; trocken; warte 12; am 616 3.35 2.47 20 5 .3
strohhut   | b4-tag60 | uhr 1 11 1; trocken; warte 12; am 219 3.35 2.47 20 5 .3
kraehe     | hand | uhr 1 11 1; trocken; warte 12; hunger; warte 500; tier kraehe 6 0 .4
```
Den Stand `hof` macht das Beispiel `hofstand`, siehe [bauernhof.md](bauernhof.md).

## Bewegung
Schoß, Ärmel, Hosenbeine, Schalenden und Strohfinger wehen mit dem Wind, je tiefer sie hängen, desto weiter. Kreuz, Rumpf, Kopf und Hut stehen still.

## Zusammenspiel
| | Antwort | Ansicht |
|---|---|---|
| Wetter | Regen macht den Stoff dunkler. Schnee liegt auf Hut und Ärmeln, nicht auf dem Gesicht | sturm, schnee |
| Wind | siehe Bewegung | sturm |
| Jahreszeit | keine eigene. Das Korn um sie wächst und wird geschnitten, sie bleibt | schnee |
| Uhrzeit | nur das Licht | spiel |
| Nachbarn | Krähen picken wenige Meter neben ihr. Das ist der Witz der Geschichte »Die Krähen kommen gern« | kraehe |

## Offen
- Auf dem Hut sitzt keine Krähe, dabei wäre das der bessere Witz. Vorschlag: `Platz::Scheuche` in `klein.rs` auf die Höhe des Hutes legen, dafür müssen Vögel in `bild/src/tiere` auf Dingen sitzen können.
