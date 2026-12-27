# Vogelscheuche

## Was es ist
Ein alter Rock auf einem Kreuz aus zwei Latten, mit Stroh gestopft und 2,1 m hoch, auf jedem Acker eine. Mit dem Acker zusammen gebaut, sie braucht keine eigene Arbeit.
Umfasst: nichts mit eigenem Namen im Code, sie gehört zum Acker.

## Wo im Code
- Form: `scheuche()` in `zimmerei/src/land.rs`. Aus der Nähe mit Gesicht, Flicken, Schal, Gürtel und Strohfingern (`w.nah`), von fern ohne sie.
- Platz: 3,35 | 2,47 im Acker, vorn rechts neben dem Tor. Er steht zweimal: in `zimmerei/src/land.rs` und in `Welt::scheuche()`, `regeln/src/requisit.rs`. Dort landen die Krähen der kleinen Geschichte (`Platz::Scheuche` in `klein.rs`). Beide zusammen ändern.
- Stoff: wie am ganzen Haus, `Tuch` und `Eisen`.

## Weitere Art hinzufügen
Heute gibt es eine einzige, `scheuche(w, p)` nimmt nur den Platz. Für eine zweite bekommt sie die Farben von Rock und Hose als Angabe und der Aufruf in `land.rs` wählt aus. Danach `nah` und `spiel` ansehen.

## Ansichten
```
nah        | hand | uhr 1 11 1; trocken; warte 12; am 616 3.35 2.47 20 5 .3
hinten     | hand | uhr 1 11 1; trocken; warte 12; am 616 3.35 2.47 180 5 .3
spiel      | hand | uhr 1 11 1; trocken; warte 12; am 616 3.35 2.47 270 35 .6
sturm      | hand | uhr 1 8 1; gewitter; wind 2.2 90; warte 12; am 616 3.35 2.47 20 5 .3
schnee     | hand | uhr 3 8 1; schneefall; warte 12; am 616 3.35 2.47 20 5 .3
nacht      | hand | uhr 1 23.5 1; trocken; warte 12; am 616 3.35 2.47 20 5 .3
kraehe     | hand | uhr 1 11 1; trocken; warte 12; hunger; warte 500; tier kraehe 6 0 .4
```

## Bewegung
Rockschoß und Hosenbeine wehen ab dem Gürtel mit dem Wind, in der Bö am stärksten (`Werk::lose`, `haus.gdshader`). Kopf, Hut, Ärmel und Strohfinger sind auf den Latten fest.

## Zusammenspiel
| | Antwort | Ansicht |
|---|---|---|
| Wetter | Regen macht den Stoff dunkler. Schnee liegt auf Hut, Krempe, Ärmeln und Schultern, nicht unter der Krempe | sturm, schnee |
| Wind | Rock und Hose wehen dorthin, wohin sich auch das Korn neigt | sturm |
| Jahreszeit | keine eigene. Das Korn um sie wächst und wird geschnitten, sie bleibt | zustaende |
| Uhrzeit | nur das Licht | nacht |
| Nachbarn | Krähen picken wenige Meter neben ihr. Das ist der Witz der Geschichte »Die Krähen kommen gern« | kraehe |

## Offen
- Hutkrempe und Strohfinger stehen im Sturm still. Vorschlag: auch sie mit `w.lose` bauen, die Krempe braucht dafür Stoff statt Filz am Stück.
- Ärmel, Rumpf und Hosenbeine sind glatte Röhren mit harten Enden, aus der Nähe wie gedrechselt. Vorschlag: Falten und ungleiche Ränder, zwei bis drei Ringe mehr in `w.kranz`.
- Alle Vogelscheuchen sehen gleich aus. Vorschlag: Farben und Hut aus der Nummer des Ackers.
