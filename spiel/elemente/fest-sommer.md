# Johannisfeuer

## Was es ist
Der große Holzstoß beim Sommerfest: Man baut ihn auf, jemand zündet ihn in der Dämmerung mit der Fackel an, er brennt die Nacht herunter, und am Morgen trägt man die Asche im Korb weg. Dazu zwei Pfähle mit Blumenkränzen.
Umfasst: `Festzeit::Johanni`, `Zier::{Grossfeuer, Grossasche, Kranzpfahl}`, `Festding::{Grossfeuer, Kranzpfahl}`, `Wirkung::Zuenden`. Flammen, Glut und Rauch selbst stehen in [feuer-rauch.md](feuer-rauch.md), Bühne und Lichterkette nicht hier.

## Wo im Code
- Ablauf: `regeln/src/johanni.rs`. `feuerplatz()` sucht die freieste Stelle auf dem Markt, `johannisfeuer()` schickt den mit der Fackel los, `gasse()` macht ihm Platz, `entzuendet()` lässt alle hinsehen. `Feier.feuer` merkt sich, bis wann Holz nachgelegt wird (steht im Spielstand, alte laden).
- Zeiten: `DAEMMERT`, `LODERT` und `GLIMMT` ebenda. Aufbau und Abbau wie bei jedem Fest in `festbau.rs`, gesperrt durch `Feier::kalt()`, was getragen wird sagt `Feier::last()`.
- Form: `grossfeuer()`, `grossasche()`, `feldstein()` und `kranzpfahl()` in `zimmerei/src/festzeit.rs`. Die erste Zahl jedes Teils sagt, wann es beim Aufbau kommt und beim Abbrennen fällt.
- Bild: `verkohle()` und die Zeilen mit `gross` in `bild/src/aufbau.rs`. Ruß und Glutrand am Holz malt `haus.gdshader` (`russ`).
- Korb mit Asche: `korbasche()` ebenda, `aschekorb` in `bild/src/festplatz.rs`. Wo Holz und Körbe liegen, sagt `Welt::ablage()`.
- Fackel in der Hand: `Fackeln.fest` in `bild/src/raubzeug.rs`, die Arme dazu `festfackel_…` in `leute/vorlagen.rs`.

## Weitere Art hinzufügen
Blumen im Kranz: eine Zeile in `JOHANNIBLUMEN`. Ein anderes Feuer, das man anzündet: ein `Festding`, das `holzstoss()` mit findet, und eine Zeile in `was_brennt()`. Danach die Folge `anzuenden` und den Morgen ansehen.

## Ansichten
```
stoss     | johanni-fackel | sicht -36.7 39.6 250 6 .3 1.2; warte 20
anzuenden | johanni-fackel | lauf 28; nah 125 3.6 60 .3; warte 20
nah       | johanni        | sicht -36.7 39.6 270 6 .3 1.2; zeichne 1; warte 60
spiel     | johanni        | sicht -36.7 39.6 200 35 .85; zeichne 1; warte 60
sturm     | johanni        | wind 2.2 90; sicht -36.7 39.6 0 7 .3 1.2; zeichne 1; warte 60
glut      | johanni        | lauf 290; sicht -36.7 39.6 0 6 .45 .6; warte 30
asche     | johanni        | lauf 430; sicht -36.7 39.6 0 6 .45 .6; warte 30
wiese     | johanni-regen  | lauf 40; sicht 1.94 -20.38 210 7 .3 1.2; zeichne 1; warte 60
```
Stände, alle mit `festbild` aus `regeln/examples`: `hand.json 5 20.2 johanni-fackel.json`, `hand.json 5 21.4 johanni.json`, `b1-tag6.json 5 21.2 johanni-wiese.json`, `johanni-wiese.json 7 20.6 johanni-regen.json`. `lauf 45` ist eine Stunde. Denselben Stand zweimal nacheinander laden behält verkohltes Holz: dazwischen einen anderen nehmen.

## Bewegung
- Ab halb acht holt einer die Fackel am nächsten Haus. Wer im Weg steht, tritt zur Seite. Er hält sie ans Holz, geht zurück und jubelt. Wer zu nah steht, tritt aus der Hitze (2,8 m), alle anderen schauen hin.
- Erst glimmt es unten, nach einer Viertelminute lodert es. Die Stangen werden von innen schwarz und fallen einzeln, die letzten drei zusammen. Um 3 Uhr ist die letzte Flamme aus, um 6 die Glut. Danach liegt helle Asche mit kalter Kohle da, bis jemand sie in vier Körbe füllt und wegträgt.
- Kränze hängen fest, nur ihre Bänder wehen. Das ist Absicht: Sie sind am Pfahl festgebunden.

## Zusammenspiel
| | Antwort | Ansicht |
|---|---|---|
| Wetter | Regen macht die Flammen kleiner, löscht aber nicht. Die Leute feiern weiter | wiese |
| Wind | Flammen, Funken, Rauch und Bänder folgen ihm | sturm |
| Jahreszeit | Nur im Sommer (`festzeit.rs`) | |
| Uhrzeit | Vor halb acht brennt es nie. Bei Tag liegt nur Holz oder Asche da | stoss, asche |
| Nachbarn | Abstand zu Bühne, Kette, Tischen, Linde, Waage und Häusern. Auf der Wiese am Rand. Bei einem Überfall zündet es keiner an | spiel, wiese |

Aufwand, `passe` in 2560x1664 auf dem Entwicklungsrechner, Spalte »Chip«: 186,4 ms aus Spielhöhe, ohne Flammen und Rauch 182,9.

## Offen
- Findet sich bis 20:48 niemand für die Fackel, fängt der Stoß von selbst an zu brennen. Kommt einer nicht durch, wartet das Holz bis 21:48 auf ihn.
- Nach dem Anzünden ist die Fackel weg. Schöner wäre, man sähe ihn sie hineinwerfen.
- Die Lagerfeuer der anderen Feste (`Festding::Feuer`) brennen ohne Anzünden und bis zum Abbau. Vorschlag: denselben Ablauf nehmen.
- Auf der Wiese stehen Grashalme im brennenden Feuer (Ansicht `wiese`). Vorschlag: `kraut.rs` lässt den Kreis unter `Festding::Grossfeuer` aus.
