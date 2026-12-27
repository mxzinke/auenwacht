# Waldhütten

## Was es ist
Die Forsthütte mit dem Geweih über der Tür und ihre Anbauten: beim Holzfäller Hackklotz, Sägebock und Scheitgestell unterm Dach, beim Förster zwei Beete mit Jungbäumen und ein Pflanztisch.
Umfasst: `Art::Forsthuette`, `Art::Holzfaeller`, `Art::Foerster`, `Haltung::{Hacken, Faellen, Graben, Setzen}`. Gejätet wird auch im Garten und auf dem Acker, das Säge- und das Lagergeschäft haben ihre eigenen Häuser.

## Wo im Code
- Form: `zimmerei/src/wald.rs`. `holzfaeller()`, `saegebock()`, `foerster()`, `beet()`, `setzling()`, `pflanztisch()`, `ballen()`. Das Haus selbst ist `haus()` in `haus.rs`, das Geweih `geweih_an()`. Stapel und Stämme wachsen mit dem Lager, Stufen `klotz` und `stapel`.
- Stoff: Marken in `UV.x`, Namen in `werk.rs`: Hirnholz, Rinde, Jungholz. `haus.gdshader` malt daraus Jahresringe und Borke und lässt die Jungbäume wehen, gilben und kahl werden (`bluete`, `jahresgang`).
- Loses Werkzeug: `bild/src/hausrat.rs`, je Art drei Anordnungen. Alles lehnt an einem Pfosten.
- Der Jungbaum unterwegs: `bild/src/leute/setzling.rs`. Im Arm, neben dem Loch, im Loch. Der Baum kommt aus dem Wald (`Wald::setzlinge` in `landschaft/src/wald.rs`), der Ballen aus der Zimmerei.
- Regeln: `regeln/src/leute/arbeit.rs` (`Weise::Wald`, Förster), `land.rs` (`Baum::setzling_fuer`, `Baum::stumpf`), Plätze `BAUMSCHULE` in `werk.rs`, Hindernisse in `hof.rs`. Bis 1,2 m Hang wird der Hof aufgemauert, `boden_unter` in `bauen.rs`, ebenso an der Säge.
- Die Stufen davor: `STUFEN` in `zimmerei/src/platz.rs`. Auf ebenem Grund stecken sie im Boden, am Hang kommen so viele heraus, wie man braucht. Wie hoch jemand darauf steht, sagt `werkstufe()` für `bild/src/leute/klettern.rs`.
- Licht und Rauch der Forsthütte: `wirtschaft` in `bild/src/haeuser.rs`.
- Dieselbe Stelle zweimal: Beete und Tisch in `foerster()`, davor gekniet wird bei `BAUMSCHULE`, herumgegangen in `arbeit.rs`. Klotz in `holzfaeller()`, gestanden bei `Bau::werk()`. Zusammen ändern.

## Weitere Art hinzufügen
Eine Baumart im Beet: ein Name in `Baumart`, ein Zweig in `setzling()`, ein Beet in `foerster()`. Werkzeug: eine Zeile in `hausrat.rs`, Platz und Neigung so, dass der Stiel den Pfosten berührt. Danach `foerster`, `jaeten` und `winter` ansehen.
Ein Beet darf höchstens so hoch sein wie `BRETTHOCH`. Die Bewegung greift auf Bodenhöhe, in einen hohen Kasten greift sie nicht hinein.

## Ansichten
```
holzfaeller | waldhuetten-holz | uhr 1 10 1; trocken; warte 12; neu; ohne; am 810 0 0 330 12 28 0
hacken      | waldhuetten-spalten | trocken; uhr 1 9 1; warte 2; neu; ohne; tempo 4; bis jemand Hacken 900; tempo 1; am 810 0.9 -0.2 60 5 22 0
foerster    | waldhuetten | uhr 1 10 1; trocken; warte 12; neu; ohne; am 811 0 0 30 9 33 0
jaeten      | waldhuetten | trocken; uhr 1 9 1; warte 3; neu; ohne; bis jemand Jaeten 900; warte 2.6; nah 788 2.6 90 15
herbst      | waldhuetten | uhr 2 14 1; trocken; warte 12; neu; ohne; am 811 0 0 30 7 35 0
winter      | waldhuetten-holz | schneefall; warte 30; neu; ohne; am 811 0 0 30 7 33 0
abend       | hand | uhr 1 19.5 4; warte 12; neu; ohne; warte 6; am 37 0 0 0 16 25 0
hang        | hand | uhr 1 9 1; trocken; warte 12; neu; ohne; am 38 0 2 75 7 20 0
spiel       | waldhuetten | uhr 1 10 1; trocken; warte 12; neu; ohne; am 811 0 0 30 40 45 0
```
Die Stände, aus `spiel/`, mit S für den Ordner der Stände:
```
cargo run --profile schnell -p regeln --example werkstaetten -- S/hand.json S/waldhuetten.json Holzfaeller Foerster
```
Holzfäller 810 mit Hannes 792, Förster 811 mit Gertrud 788. `waldhuetten-holz`: dasselbe, `lager[1]` von 810 auf 3. `waldhuetten-spalten`: 4 Stämme und 2 Scheite in 810, sonst nirgends Brennholz, dann wird gleich gespalten. Ein Haus kann im neuen Stand dieselbe Nummer haben wie im alten, darum `neu`. Das holt die Oberfläche zurück, darum danach `ohne`.
Fällen und Entasten sieht man im Wald nur, wenn man um den Baum herum 17 m weit alle anderen aus dem Stand nimmt.

## Bewegung
- Spalten: Scheit vom Haufen, auf den Klotz, Axt hoch, die Hälften fliegen. Was gespalten ist, liegt danach als Scheit im Gestell.
- Fällen, dann die Krone Ast für Ast, dann der Stamm auf die Schulter. Der Stumpf bleibt.
- Pflanzen: Wer an der Baumschule vorbeikommt, jätet 7 s, nimmt einen Jungbaum mit Ballen in die Arme, stellt ihn neben das Loch, gräbt und setzt ihn. Er steht neben dem alten Stumpf, nie darin.
- Der Stumpf sinkt ein und ist fort, wenn der Neue halb groß ist. Ohne Förster wächst dort irgendwann von selbst einer.
- Die Jungbäume wiegen sich, Werkzeug und Stapel stehen still.

## Zusammenspiel
| | Antwort | Ansicht |
|---|---|---|
| Wetter | Schnee liegt auf Dach, Stämmen und Beeten bis zur Dachkante, darunter bleibt es trocken. Im Regen wird das Holz dunkler | winter |
| Wind | Die Jungbäume wehen mit dem Gras | foerster |
| Jahreszeit | Laubbäumchen gilben im Herbst und stehen im Winter kahl, die Tännchen bleiben grün. Gepflanzt wird das ganze Jahr | herbst, winter |
| Uhrzeit | In der Forsthütte brennt Licht, und sie raucht, solange in einem ihrer Anbauten jemand arbeitet. Ohne besetzten Anbau bleibt sie dunkel | abend |
| Nachbarn | Gestelle, Sägebock und Pflanztisch sind Hindernisse (`gestelle()` in `hof.rs`), die Beete nicht. Um sie herum führen den Förster zwei Wegpunkte in `arbeit.rs` | spiel |

Kosten in Dreiecken, nah und fern: Förster 23 000 und 1 200, Holzfäller 10 800 und 850, Forsthütte 17 600 und 2 100, zum Vergleich Wohnhaus 25 400 und 2 400. Ein Jungbaum unterwegs kostet einen Knoten je Pflanzendem.
Gemessen mit `passe` in 2560x1664, alter und neuer `haus.gdshader` je dreimal im Wechsel, Mittel der Spalte Chip: Dorf 205 und 205 ms, nah vor der Forsthütte 206 und 208 ms. Der Unterschied liegt in der Streuung.

## Offen
- Pflanzt der Förster gleich den nächsten, ohne an der Baumschule vorbeizukommen, hebt er den Jungbaum neben sich vom Boden auf. Vorschlag: Vorrat in einer Kiepe auf dem Rücken.
- Beim Entasten steht der Holzfäller zu Anfang bis zur Brust in der liegenden Krone, erst nach dem ersten Ast wird er frei. Vorschlag: am Rand der Krone anfangen, `arbeit.rs`.
- Der Förster gräbt auch bei Schnee und Frost. Ob er im Winter ruht, ist eine Frage der Spielregeln, darum hier nicht geändert.
- Ein Karren, der zum Beladen vor den Hof fährt, steckt beim Wenden am Hang in Stufen und Mauer. Vorschlag: `Bau::tuer()` dieser drei Höfe weiter hinaus.
- Die gespaltenen Hälften fliegen zur Seite und sind weg, ins Gestell trägt sie niemand. Vorschlag: nach dem letzten Scheit einen Arm voll hinübertragen.
