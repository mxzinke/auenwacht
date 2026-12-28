# Kinder

## Was es ist
Sechs Kinder mit runden Gesichtern, Sommersprossen und zerzaustem Haar, zwei davon mit Zöpfen, zwei mit Gugel: Sie rennen, fangen einander, treiben Reifen, staunen am Markt, schlittern auf dem Eis und laufen bei Regen heim.
Umfasst: `Wer::Kind`, `Haltung::{Spielen, Abschlagen, Schlittern, Hinfallen, Aufrappeln, Weinen}`, `reif.rs`.

## Wo im Code
- Körper: `Figur` in `bewegung/glb.py` rechnet das Kind aus demselben Grundnetz wie den Mann, mit kürzeren Beinen und größerem Kopf (`mass`).
- Alles, was ein Kind vom kleinen Erwachsenen unterscheidet: `bewegung/kinder.py`. Gesicht `gesicht()`, Haar `straehnen()` und `zoepfe()`, Gugel `gugel()`, Umhang `kragen()`, Haar aus der Ferne `kappe()`. Ärmel, Nähte und Gürtel: [kleidung.md](kleidung.md).
- Kleider: Zeile `kind` in `LEUTE` und `ankleiden()` in `bewegung/tracht.py`. Gemalte Gesichter: `gesicht()` in `bewegung/stoff.py`, `jung` sind Kinder.
- Was ein Kind gerade trägt: `stuecke()` in `bild/src/leute/kleidung.rs`. Teile: `kind0` Leib, `kind_k0` Kopf, `kind_b0` ohne Hut, `kind_o0` unter der Kapuze, `kind_hut_winter0`, `kind_umhang0`. Endung `_0` bis 15 m, `_1` bis 46 m, `_2` dahinter.
- Bewegung: `AUCH_KIND` in `bewegung/folgen.py` nennt die Clips, die es auch für Kinder gibt. Haltung zu Clip: `bewegung()` in `bild/src/leute/haltung.rs`. Reifen: `bild/src/reif.rs` (jedes dritte Kind).
- Regeln: `kinderplan()` und `pfuetzen()` in `regeln/src/leute/feierabend.rs`, Spielplatz und Rufweite in `musse.rs`, Eisbahn `schlittern()` in `eis.rs`, laufen lernen und groß werden in `leben.rs`, kleine Geschichten (Schneemann, Münze im Brunnen) in `klein.rs`.
- Name und Kopf: `kindskoepfe()` in `leben.rs`. Köpfe 2 und 5 haben Zöpfe und gehören zu Mädchennamen.

## Weitere Art hinzufügen
Neue Frisur: eine Zeile in `HAAR` (`kinder.py`): wie viele Büschel, wie lang, wie weit sie abstehen, Zöpfe ja oder nein. Neuer Clip für Kinder: Name in `AUCH_KIND`, dazu die Zeile in `bewegung/PRUEFUNG.md`. Dann:
```
werkzeug/figuren; werkzeug/dran bau godot/einlesen.sh; werkzeug/bau
```
Danach `kopf` und `winter` ansehen. `leute.glb` gehört nicht in den Commit.

## Ansichten
```
kopf    | hand   | uhr 1 11 1; trocken; warte 12; tu 127 Stehen 900 -70.8 -4 20; tu 21 Stehen 900 -69.2 -4 20; warte 30; nah 127 1.6 20 .05
gugel   | hand   | uhr 1 11 1; trocken; warte 12; tu 21 Stehen 900 -69.2 -4 20; warte 30; nah 21 3 150 .1
spiel   | hand   | uhr 1 11 1; trocken; warte 60; nah kind 9 25 .4
regen   | hand   | regen; lauf 45; sicht -31 40 200 24 .5
winter  | hand   | uhr 3 11 2; schneefall; warte 30; nah kind 3 20 .2
eis     | winter | uhr 3 9.5 3; trocken; warte 12; bis jemand Schlittern 900; warte 1; nah Schlittern 4 -30 .15
abend   | hand   | uhr 1 19.4 1; trocken; warte 60; sicht 6 6 200 40 .5
```

## Bewegung
- Laufen 2,1 m/s mal Eile, der Fuß bleibt am Boden stehen. Der Rock geht mit den Schenkeln, der Umhang mit Schultern und Armen.
- Allein zwei, drei Runden im Kreis, zu zweit hüpfen (`spielen`, `huepfen` je nach Nummer). Wer hüpft, wird gefangen (`fangen`, `abschlagen`).
- Der Reifen rollt beim Rennen neben dem Kind, hängt beim Gehen an der Hand und lehnt beim Sitzen.
- Eis: Anlauf, gleiten mit ausgebreiteten Armen (`schlittern`), jedes vierte Mal hinfallen und weinen, sonst manchmal jubeln.
- Kleines nimmt ein Kind mit `aufheben` vom Boden, nicht mit dem Griff der Großen für Kisten.

## Zusammenspiel
| | Antwort | Ansicht |
|---|---|---|
| Wetter | Regen: drei von vier rennen heim und bleiben drin, eines spielt weiter in den Pfützen. Bei Gewitter (ab 0,3) gehen alle. Kapuze und Umhang hat, wer draußen ist | regen |
| Wind | keine | |
| Jahreszeit | Im Winter Umhang und Kapuze in drei Farben, Atem vor dem Mund, Eisbahn, sobald das Eis trägt | winter, eis |
| Uhrzeit | 18.9 bis 20 Uhr Abendbrot. Danach noch einmal hinaus, solange es hell ist. Ab 20.6 Uhr im Bett | abend |
| Nachbarn | Folgen anderen Kindern, Baustellen, Händlern und Buden. Nicht weiter als Rufweite von Tür oder Brunnen, nie aufs Wasser, nie durch eine Mauer | spiel |

Gemeinsames, das auch andere trifft: `schlittern` tragen auch die Großen (vorher eine angehaltene Laufhaltung). In `glb.py`, `tracht.py` und `stoff.py` gilt alles Neue nur für Kinder. `schneiden()`, `gesicht()` und `gugel()` gingen auch für Erwachsene, deren Kapuzen und Schulternähte ebenso ausgefranst sind.

## Offen
- Alle Kinder sind gleich groß, auch wer eben laufen gelernt hat. Vorschlag: Größe nach `laeuft`, dann aber Griffe, Bank und Hand der Eltern mitrechnen (`standfuss.rs`).
- Es gibt nur zwei Mädchenköpfe. Vorschlag: zwei weitere Bildnisse mit Zöpfen, `koepfe()` in `leute.rs` auf 8.
- Alte Spielstände behalten ihre Zuordnung: Dort heißt ein Kind mit Jungenkopf noch Katharina, bis es groß ist.
- Einen Schneemann bauen Kinder nur in der Geschichte 24 (`klein.rs`), er steht dann schon da. Von selbst baut keines einen.
- Unter der Kapuze bleibt an der Schläfe ein winziger heller Punkt, zu sehen erst unter einem Meter (`einziehen()`).
- Männer haben aus der Ferne (`_2`) noch die spitze helle Stirn, die Kinder nicht mehr. `kappe()` ließe sich übernehmen, gehört zu Körper und Gesichter.
- Die Bildrate ist nicht mit `passe` gemessen, nur gezählt: Ein Kopf hat nah rund 1700 Dreiecke mehr als vorher (4500 statt 2700), auf 15 bis 46 m 250 bis 550 mehr, der Leib gleich viele. Neun Kinder am Markt sind damit höchstens 15 000 von 1,7 Millionen im Bild (`ecken`), also unter einem Hundertstel.
