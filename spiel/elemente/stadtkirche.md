# Stadtkirche

## Was es ist
Eine Kirche aus Bruchstein mit Chor, Langhaus, zwei Seitenschiffen und einem Turm im Westen, die über Jahre in sechs Abschnitten wächst, jeder mit eigenem Gerüst. Daneben stehen die offene Hütte der Steinmetze, ein Tretrad mit Seil und Lasten und die Kalkgrube. Bunte Fenster, eine Rosette, blaue Türflügel, zwei große Glocken und ein Glöckchen auf dem First.
Umfasst: `Art::Stadtkirche`, `Abschnitt::*`, `Haltung::{Steigen, Absteigen}` an ihrem Gerüst, `Geraet::werkstein`.

## Wo im Code
| Datei | Was |
|---|---|
| `zimmerei/src/kirche.rs` | `kirche`: alles, was steht, Abschnitt für Abschnitt (`grundstein`, `huette`, `chor`, `langhaus`, `turm`, `portal`, `dachwerk`, `glocken`). `turmgang`: der Umgang am hohen Turm. `bretterwand` mit der kleinen Tür, solange der Turm fehlt. `kirchentor`: das offene Tor mit dem gemalten Mittelgang. `takt`: wie sich die Zeit eines Abschnitts verteilt |
| `zimmerei/src/kirche/geruest.rs` | `ruestung` (ein Gerüst vor einer Wand), `geruest` (welches wo), `tretrad`, `ausleger`, `kranlast`, `werkstein` (Block auf dem Schemel) |
| `zimmerei/src/kirche/steine.rs` | Mauern, Eckquader, Pfeiler, Fenster, `auge`, `rosette`, Wasserspeier `fratze` |
| `bild/src/kirche.rs` | `Kran`: Rad, Seil, Haken, Lasten, Leitern. `LAEUTEN`: Schwung der Glocken, `kleine_glocke`: wann das Glöckchen läutet |
| `bild/src/haeuser.rs`, `ton.rs`, `tuer.rs` | Ausschlag der Glocken, ihre Schläge (`schlaege`), die Türflügel |
| `bild/src/leute/klettern.rs` | `aufs_geruest`: die Leiter hinauf und auf die Bretter |
| `regeln/src/kirche.rs` | Preise, Material, Arbeit, Pilger. `leitern`: Fuß, Platz und Blick jedes Maurers. `BANKEISEN`, `kalkgrube`, `TRITTE`. `kaesten`: wo niemand hindurchgeht |

Fertiges steht im Netz ganz vorn (`folge` kleiner als `FERTIG`), der laufende Abschnitt danach. Was mit dem nächsten Abschnitt verschwindet, ist ein eigenes Haus: `kirche_notwand` (Bretter) und `kirche_geruest` (das alte Gerüst).

## Weitere Art hinzufügen
- Noch ein Fenster: `fenster`, `auge` oder `burg::bogen` im Abschnitt, zu dem die Wand gehört. Danach `rund` ansehen, ob ein Gesims oder ein Dach hindurchgeht.
- Noch eine Glocke: eine Zeile in `LAEUTEN` und ein `w.dreh` in `glocken`, der Ton folgt.
- Noch eine Last am Kran: ein Fall in `kranlast` und die Hakenhöhe in `HAKEN`.
- Noch ein Platz auf dem Gerüst: eine Zeile in `leitern`. Der Blick geht die Bretter entlang, 62 cm davor steht der Stein, beides muss auf die Bretter passen.

## Ansichten
```
vorn     | kirche-frei | uhr 1 11 1; trocken; warte 12; am 2701 0 4 15 30 .2 7
hinten   | kirche-frei | uhr 1 11 1; trocken; warte 12; am 2701 0 -4 160 30 .25 6
seite    | kirche-frei | uhr 1 11 1; trocken; warte 12; am 2701 2 0 90 30 .2 6
spiel    | kirche-frei | uhr 1 11 1; trocken; warte 12; am 2701 0 0 25 48 .55 5
portal   | kirche-frei | uhr 1 11 1; trocken; warte 12; am 2701 0 11 12 9 .12 2.6
krone    | kirche-frei | uhr 1 11 1; trocken; warte 12; am 2701 0 7.6 30 14 .15 15
b0w      | kirche-frei | uhr 1 11 1; trocken; kirche 1; warte 12; am 2701 0 0 25 34 .55 1
b1       | kirche-frei | uhr 1 11 1; trocken; kirche 1 .3; warte 12; am 2701 0 -4 140 30 .4 3
b2e      | kirche-frei | uhr 1 11 1; trocken; kirche 2 .75; warte 12; am 2701 0 0 60 32 .4 3
b3w      | kirche-frei | uhr 1 11 1; trocken; kirche 3; warte 12; am 2701 0 0 25 34 .5 4
b3de     | kirche-frei | uhr 1 11 1; trocken; kirche 3 .7; warte 12; am 2701 0 0 60 32 .4 5
b4te     | kirche-frei | uhr 1 11 1; trocken; kirche 4 .82; warte 12; am 2701 0 3 40 36 .3 7
hoch     | kirche-frei | uhr 1 11 1; trocken; kirche 3 .5 hoch krumm vogt; warte 12; am 2701 0 3 40 38 .3 7
hoch6    | kirche-frei | uhr 1 11 1; trocken; kirche 6 hoch krumm meister; warte 12; am 2701 0 3 40 38 .3 7
krumm6   | kirche-frei | uhr 1 11 1; trocken; kirche 6 krumm meister; warte 12; am 2701 0 -3 130 34 .3 6
```
`kirche STUFE [ANTEIL] [hoch] [krumm] [vogt|meister] [geruest]` stellt jede Baustufe her. Die beiden Stände `kirche-frei` und `kirche-frei-turm` (Bäume weit fortgerückt) beschreibt `staende/LIES.md`.
Bei der Arbeit zusehen, Stand kirche-frei-turm ohne `uhr`: `bis Kneten @ -88 -14.9 2` (Kalk), nach gut einer Minute stehen drei an den Bänken (`am 2701 -5 9.5 20 8 .2 1.4`), nach knapp zwei klettern die ersten (`am 2701 0 12 35 8 .2 6.8`). Glocken: `uhr 1 11.9 1; trocken; warte 220`, dann `am 2701 0 9 10 7 -.1 12` und für das Glöckchen `am 2701 0 -3.2 90 6 .05 12.4`.

## Bewegung
- Das Rad dreht sich, solange einer darin tritt und die Last steigt. Abwärts läuft die Trommel leer. Je länger das Seil, desto langsamer und weiter pendelt der Haken.
- Drei an den Bänken behauen einen Block, ein Kapitell und eine Säulentrommel, einer rührt den Kalk. Auf dem Gerüst steht vor jedem ein Block auf einem Schemel. Hinauf geht es mit leeren Händen, die Steine bringt der Kran. Nur am Dach tragen sie Schindeln hoch.
- Das Tor geht mit zwei Flügeln auf, dahinter liegt der Mittelgang mit rotem Läufer. Solange der Turm fehlt, geht man durch die kleine Tür in der Bretterwand.
- Die großen Glocken schwingen gegeneinander, jeder Schlag klingt, wenn die Glocke unten durchgeht. Das Glöckchen läutet um 6, 12 und 18 Uhr sieben Sekunden, sobald das Dach steht.
- Wetterhahn und die beiden Fahnen am Turm folgen dem Wind.
- Still mit Absicht: Die Sonnenuhr am Turm hat kein Werk.

## Zusammenspiel
| | Antwort | Ansicht |
|---|---|---|
| Wetter | Schnee liegt auf Dächern, Wasserspeiern und Rad. Der Umgang und die Stufen vor dem Portal bleiben frei, das Turmdach ragt darüber. Regen macht den Stein dunkel | zustaende |
| Wind | Fahnen und Wetterhahn, die Last am Seil pendelt von selbst | zustaende |
| Jahreszeit | Gebaut wird das ganze Jahr. In den Kübeln am Portal blüht es im Sommer | zustaende |
| Uhrzeit | Nachts leuchten Fenster, Rosette und das Glas über der Tür, vor dem Portal liegt Licht. An der Hütte und am Portal brennen Laternen | zustaende |
| Nachbarn | Niemand geht durch Hütte, Rad und Kalkgrube. Das Glöckchen löst mittags und abends die Glocke der Burg ab und läutet auch dann, wenn am Glockenturm jemand zieht. Läuten die großen Glocken, bleibt der Glockenturm zu diesen Stunden still | b1, vorn |

## Offen
- Während der Turm wächst, verschwinden Besucher im offenen Bogen ohne Tür. Vorschlag: die Bretterwand mit ihrer Tür in den Turmbogen setzen.
- Ortgangbretter: In der Sonne wechselt die Maserung von Stück zu Stück (`ortgang` in `dach.rs`), das gilt für alle Häuser.
- In der Kalkgrube liegt ein fester Rechen, gerührt wird mit einem zweiten. Die Grube gehört auch den Steinmetzen der Burg (`baustelle::kalk`).
- Gerüst am runden Chor: Der Schemel streift dort die Leiter zwischen den Lagen, die Bretter sind nur zwei Meter lang.
- Steinmetze der Burg behauen weiter einen Balken. Vorschlag: `am_stein` in `geraete.rs` auch für `burgteil`.
- Der lange Stab eines Pilgers sticht kurz durch das Fenster über dem Tor, wenn er hindurchgeht (`jetzt/tuer-geht-auf.jpg`, Bild 6): Der Stab ist länger als das Tor hoch.
