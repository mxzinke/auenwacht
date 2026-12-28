# Gärten und Obstbäume

## Was es ist
Neben jedem Wohnhaus liegen fünf Reihen Kohl, Erbsen, Lauch, Blumen und Lavendel hinterm Zaun, bei jedem vierten steht eine Bank mit Bienenkörben darin. Rund um Höfe und Häuser stehen Obstbäume, die im April und Mai blühen und im Herbst tragen, im Burghof wachsen Kräuter in Kästen. Jedes hat seine Zeit im Jahr.
Umfasst: `Zier::Bienenkorb`, `Zeug::Bienenkorb`, `Spur::Apfelernte`, `kohl.gdshader`, `ranke.gdshader`, `biene.gdshader`.

## Wo im Code
| Datei | Was |
|---|---|
| `landschaft/src/beet.rs` | `SORTEN` (Form und Zeiten), `REIHEN` (was in welcher Reihe steht), `Pflanze` (Zeichenhilfe: `halm`, `kugel`, `laub`, `bluete`), `kohl`, `kohl_fern`, `soll` (wie weit das Beet ist), `puffer` (wer wo steht), `schwarm` (die Bienen) |
| `landschaft/src/obst.rs` | wo Obstbäume stehen. `grosse()` nennt die tragenden mit ihrem Haus |
| `landschaft/src/streuobst.rs` | Blütenblätter und Fallobst unter den Bäumen, nur bis 46 m |
| `godot/natur/ranke.gdshader` | alles neben dem Kohl: kommt, blüht, wird fahl, geht, Schnee, Wind |
| `godot/natur/kohl.gdshader` | Kohl und Pflanzhügel. `stand`: Größe, geerntet, gegraben, Alter |
| `godot/natur/biene.gdshader` | der ganze Flug im Vertex-Shader, ein Aufruf je Volk |
| `zimmerei/src/zier.rs` | `bienenbank` (drei Arten), `bienenkorb` |
| `zimmerei/src/spuren.rs` | `Apfelernte`: Leiter und zwei Körbe. Die Kräuterbündel unter der Traufe gehören zu `zierrat.md` |
| `zimmerei/src/innenhof.rs` | `beet`, `KRAEUTER`: die Kästen der Burg |
| `regeln/src/hof.rs` | `bienenbank`: wer Bienen hat und wo sie stehen. Bild und Regeln nehmen denselben Platz |
| `regeln/src/not.rs` | `garten_plan`: wer jätet und erntet, und auf welchem Weg zwischen den Reihen er kniet |
| `bild/src/spuren.rs` | `apfelernte()`: an welcher Seite welches Baums die Leiter steht |

Gemeinsam genutzt:
- `baum.gdshaderinc`: Obstbäume (`art` unter 0,25) färben spät und nach Gelb, die anderen wie bisher.
- `pflanze.gdshader`: drei runde Äpfel je Karte statt roter Scheiben, Blüten mit rosa Saum. Auch die Büsche nehmen diesen Shader, ihre Beeren sind unberührt.
- `luft.rs`, `luft.gdshader`: Fallende Blätter kommen auch aus Obstbäumen, in der Obstblüte sind es weiße Blütenblätter.
- `Netz::dreiecke` in den Tests von `beet.rs` hält die Grenzen, `klein_und_ganz` und `zier_und_fluegel` in `zimmerei` ebenso.

## Weitere Art hinzufügen
- Gemüse oder Blume im Garten: eine Zeile in `SORTEN` mit Form und bis zu vier Zeiten (kommt, voll, wird fahl, weg, in Sechzehnteln des Jahres ab 1. März: 4 ist Juni, 8 September, 12 Dezember), dann ihre Nummer in `REIHEN`. Jede Reihenfolge braucht zweimal Kohl und eine Blüte für die Bienen. Ansehen: `beet`, `maerz`, `herbst`, `winter`.
- Kraut in der Burg: eine Funktion in `KRAEUTER`. Was im Winter bleibt, in `jungholz(None, …)`, was vergeht, in `pflanze(nr, …)`.
- Bienenbank: ein Zweig in `bienenbank`, dazu die Zahl der Arten bei `Zier::Bienenkorb`. Das linke Flugloch bleibt, wo es ist (`FLUGLOCH` in `beet.rs`).

## Ansichten
```
beet      | garten-sommer    | trocken; warte 12; am 811 5.2 0 60 9 .5
spiel     | garten-sommer    | trocken; warte 12; am 811 3 0 60 36 .75
korb      | garten-sommer    | trocken; warte 60; am 816 6.4 -1.8 10 3.6 .5 .5
erbsen    | garten-sommer    | trocken; warte 12; am 831 4.2 0 60 4 .35 .5
baum      | garten-sommer    | trocken; warte 12; sicht -64 -11 40 15 .4 2
sturm     | garten-sommer    | gewitter; wind 2.2 90; warte 12; am 811 5.2 0 60 9 .5
nacht     | garten-sommer    | uhr 1 22.5 1; trocken; warte 12; am 811 5.2 0 60 9 .5
maerz     | garten-maerz     | trocken; warte 12; am 811 5.2 0 60 9 .5
fruehling | garten-fruehling | trocken; warte 12; am 811 5.2 0 60 9 .5
bluete    | garten-fruehling | trocken; warte 12; sicht -64 -11 40 15 .4 2
herbst    | garten-herbst    | trocken; warte 12; am 811 5.2 0 60 9 .5
frucht    | garten-herbst    | trocken; warte 12; sicht -64 -11 40 15 .4 2
leiter    | garten-herbst    | trocken; warte 30; sicht -55 -15 330 11 .5
winter    | garten-winter    | trocken; warte 12; am 811 5.2 0 60 9 .5
winterbaum | garten-winter   | trocken; warte 12; sicht -64 -11 40 15 .4 2
schnee    | garten-winter    | schnee 1 .5; warte 30; am 831 7.1 -2.2 60 5 .35 0
kraeuter  | garten-sommer    | burg 0; trocken; warte 12; am burg 6.9 2.8 90 4.5 .7 0
kraeuter-winter | garten-winter | burg 0; trocken; warte 20; am burg 6.9 2.8 90 4.5 .7 0
```

Die Stände macht das Beispiel `gaerten` aus `hand.json`, der Hof ist 810, die Häuser 811, 816, 821, 826 und 831, jedes mit Bienen und einer anderen Folge der Reihen:
`cargo run --profile schnell -p regeln --example gaerten -- hand.json garten-sommer.json 5 11`. Dahinter Tag im Jahr (0 bis 23 ab März, zwei je Monat), Stunde, geerntet (0 bis 1): maerz `1 11`, fruehling `3 11`, sommer `8 11`, herbst `13 11 .5`, winter `20 11`.
Einen beim Ernten sieht man mit `live 'stand garten-herbst; ohne; trocken; bis jemand Jaeten 400; sicht -14.2 -18.4 60 6 .7'`.

## Bewegung
- Kohl, Ranken, Blüten und Kräuter wiegen sich mit dem Wind aus der Wurzel heraus, je höher, desto mehr.
- Je Volk 26 Bienen. Ein Viertel tanzt vor dem Loch, die anderen fliegen im Bogen zu einer Blüte in ihrem Garten, versuchen dort fünf und kehren nach 11 bis 20 s heim. Zu sehen bis 30 m. Näher als 1,4 m vor der Kamera verblassen sie, sonst wären es schwarze Flecke.
- Im April und Mai fallen Blütenblätter, im Herbst gelbe Blätter aus den Obstbäumen.
- Still mit Absicht: Reiser der Erbsen, Leiter, Körbe, Fallobst.

Kosten: mit `passe` bei 2560x1664 vorher und jetzt, Spalte Chip in ms, vor den Beeten (9 m), Garten aus Spielhöhe (36 m), Hof mit Obst (15 m), Dorf (80 m). Sommer vorher 111, 116, 114, 127, jetzt 105, 110, 111, 126. Herbst vorher 120, 129, 124, 142, jetzt 118, 132, 126, 142. Das liegt in der Streuung. Auf dem zusammengeführten Stand vor dem Beet (`fort biene`, `fort ranke`): 110, ohne Bienen 111, ohne Bienen und Ranken 110. Die Kräuterkästen kosten die Burg nah rund 1500 Dreiecke (125000 statt 123500), fern nichts. Kein Durchgang, keine Lampe, kein Schatten mehr.

## Zusammenspiel
| | Antwort | Ansicht |
|---|---|---|
| Wetter | Im Regen, bei Kälte und Sturm bleiben die Bienen daheim. Schnee deckt Beet, Pflanzhügel und das, was stehen bleibt. An den Kräuterkästen weht er unter ein Dach nur ein Stück hinein | sturm, schnee, kraeuter-winter |
| Wind | Alles Grüne geht mit, Blütenblätter und Laub treiben mit ihm | sturm |
| Jahreszeit | März: leeres Beet, nur Reiser, Lavendel und Lauch vom Vorjahr. April: Setzlinge, Obstblüte. Mai: Akelei, die letzten Blütenblätter. Sommer: Erbsen, Lavendel, Ringelblumen. Herbst: Äpfel am Baum und im Gras, Leiter und Körbe, vom geernteten Kohl bleiben die gelben Hüllblätter. Winter: Lauch und Lavendel | maerz bis winterbaum |
| Uhrzeit | Nachts keine Bienen, das Mondlicht fällt auf alles gleich | nacht |
| Nachbarn | Wer jätet, kniet auf dem Weg zwischen zwei Reihen. Um die Bienenbank und um einen alten Baum im Garten bleibt der Boden frei. Die Leiter steht auf der flachsten Seite, nie im Garten, auf dem Weg oder vor einer Tür | korb, leiter |

## Offen
- Leiter: Niemand pflückt. Äpfel sind keine Ware, die Ernte im Herbst ist nur Bild. Vorschlag: eine Haltung am Baum für die Bauern, dazu ein eigener Clip.
- Obstbäume: Leute gehen durch den Stamm. `obst.rs` ist nur Bild, die Regeln kennen diese Bäume nicht.
- Waldbäume im Garten: Für ein Haus wird nur sein Grundriss gerodet (`im_weg_steht` in `bauen.rs`), im Garten dürfen Stämme stehen bleiben. Das Beet spart sie aus. Vorschlag: den Garten mitroden, das kostet beim Bauen Zeit und bringt Holz, ist also eine Frage der Regeln.
- Neues Beet im Winter: Lauch und Lavendel stehen sofort darin, gesät wurde nie. Vorschlag: das Alter des Beets in den Stand schreiben.
- Erde: Die Trockenrisse kommen vom Acker (`boden`), nach dem Gießen oder im Frühling wirken sie zu trocken.
- Bienen: Sie summen nicht.
