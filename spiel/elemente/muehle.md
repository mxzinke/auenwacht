# Mühle

## Was es ist
Ein runder Turm aus Bruchstein mit Umgang, darüber eine Haube mit vier Flügeln, die der Müller am Stert in den Wind dreht. Rechts unten kommt das Mehl aus der Luke in den Sack. Eine Wassermühle gibt es im Spiel nicht.
Umfasst: `Art::Muehle`, `Spur::Muehlstein`, `Staub::Mehl`, `Stueck::Muehle`, `haeuser/muehle.rs`.

## Wo im Code
- Form: `zimmerei/src/muehle.rs`. `kappe` ist die Haube, `fluegel` die Flügel mit Welle und Tuch, `stert` der Balken zum Drehen samt Winde, `rutsche` Luke und Brett. Alles über `KAPPE_AB` dreht mit der Haube, `VOR` ist der Abstand der Flügel von der Mitte. Der Test `zier_und_fluegel` meldet, was darüber hinausragt.
- Bewegung: `bild/src/haeuser/muehle.rs`. `treibe` stellt Haube, Flügel und Tuch, `umkreis` und `spielraum` rechnen aus Dächern, Kronen und Gelände, wie weit die Haube nach jeder Seite kann.
- Shader: `haus.gdshader` und der Schattenshader in `formen.rs` drehen alles über `kappe.x` um `kappe.y`, der Wetterhahn bleibt beim Wind. Tuch markiert `Werk::segel`, `bluete` sagt je Haus, wie viel davon draußen ist.
- Mehl: `umfeld` in `wirkung.rs`, der Sack in `gewerk.rs`. Arbeitsweg und Zeiten: `regeln/src/werk.rs`. Wie nah man bauen darf: `im_fluegel` und `fluegel_tief` in `regeln/src/bauen.rs`. Mühlstein am Haus: `spuren.rs`.

## Weitere Art hinzufügen
Ein anderes Flügelkreuz: in `fluegel` bauen, Stoff mit `rad.segel(quer, …)`, dann rollt und flattert er von selbst. Ein weiteres Teil an der Haube: in `kappe`, höher als `KAPPE_AB`. Hängt es tiefer, in `stert`. Ein anderes Haus mit drehender Haube braucht ein eigenes `Triebwerk` (heute nur in `muehlen` nach Art ausgewählt). Danach `nah`, `hinten` und `sturm` ansehen.

## Ansichten
```
nah        | saege | uhr 1 11 1; trocken; warte 12; bis jemand Abfuellen 300; wind 1 230; warte 30; am muehle 0 0 25 25 .15 5
hinten     | saege | uhr 1 11 1; trocken; warte 12; bis jemand Abfuellen 300; wind 1 230; warte 30; am muehle 0 0 115 24 .25 5
spiel      | saege | uhr 1 11 1; trocken; warte 12; bis jemand Abfuellen 300; wind 1 330; warte 30; am muehle 0 0 25 45 .6
sturm      | saege | uhr 1 8 1; gewitter; wind 2.2 230; warte 60; am muehle 0 0 25 25 .15 5
feierabend | saege | uhr 1 23.5 1; trocken; wind .6 230; warte 60; am muehle 0 0 25 25 .15 5
schnee     | saege | uhr 3 11 2; schneefall; wind 1 230; warte 60; am muehle 0 0 25 25 .2 5
fuellen    | saege | uhr 1 11 1; trocken; warte 12; bis jemand Abfuellen 300; warte 30; sicht -63.4 -10.8 95 5.5 .25 1
eng        | dorf0 | uhr 1 11 1; trocken; warte 12; wind 1 187; warte 30; am muehle 0 0 45 26 1.2 3
```

## Bewegung
- Haube: dreht nur, während gemahlen wird, mit 0,06 rad in der Sekunde (halbe Runde in 52 s), und erst, wenn der Wind 11 Grad danebenliegt. Beim Laden steht sie schon richtig, eine frisch gebaute schaut über ihre Tür, bis sie zum ersten Mal mahlt. Kommt ein Dach, eine Krone oder der Hang in den Weg, bleibt sie davor stehen und nimmt nie den Weg hindurch.
- Flügel: von vorn gesehen gegen den Uhrzeiger, das Tuch hinter der Rute. 0,75 rad in der Sekunde bei gutem Wind, 0,6- bis 1,7-mal so schnell nach `brise`, langsamer bei schrägem Wind. 20 s nach dem letzten Korn laufen sie aus.
- Tuch: ganz ausgerollt bis Wind 1,35, ab 1,9 mahlt sie mit dem blanken Gitter. 60 s nach dem letzten Korn rollt es ein. Es flattert.
- Mehl: hängt in der Luke, solange gemahlen wird, und rieselt beim Abfüllen in den Sack.
- Absichtlich still: das Haus in der Hand und im Bau. Bei Bildreihen mit `foto` steht auch der Staub, das macht nur die Aufnahme (siehe `WERKZEUGE.md`).

## Zusammenspiel
| | Antwort | Ansicht |
|---|---|---|
| Wetter | Schnee liegt auf Haube und offenem Umgang und dreht mit. Laufende Flügel schütteln ihn ab | schnee |
| Wind | Haube, Hahn und Stert stehen im Wind, Tempo und Tuch folgen der Stärke. Bei Flaute läuft sie langsam weiter, weil die Regeln weiter mahlen | nah, hinten, sturm |
| Jahreszeit | Nur über Schnee und Wind | schnee |
| Uhrzeit | Wird abends noch gemahlen, sind die Fenster hell. Danach stehen die Flügel und das Tuch ist eingerollt | feierabend |
| Nachbarn | Die Haube weicht Dächern und Bäumen aus. Im dichten Dorf bleibt ihr wenig Bogen | eng |

Gemeinsames, das hierfür geändert ist: `haus.gdshader` und `formen.rs` (alle Häuser), `werk.rs` (`segel`), `landschaft` (`kronen`, Baummaße als `HOCH` und `BREIT`).

Bildrate (27.12., `passe`, Stand `stadt`, 2560x1664, drei Runden im Wechsel): Haus-Shader ohne Mühle 151 bis 156 ms Chip, mit 153 bis 161 ms, kein Unterschied über dem Rauschen. `umkreis` rechnet unter 2 ms und nur, wenn sich ringsum etwas ändert. Zum Ladenschild bleibt den Flügeln auch bei Sturm gut eine Handbreit.

## Offen
- Enge Dörfer: `im_fluegel` hält nur den Platz vor der Tür frei. In `b4-tag60` bleiben der Haube deshalb 0 Grad links und 10 rechts, in `dorf2` 10 und 5, dort mahlt sie oft schräg zum Wind. Vorschlag: neue Mühlen mit einem freien Kreis oder mit der Tür zum Wind setzen. Das ändert die Regeln.
- Niemand steht am Stert oder rollt das Tuch: Haube und Tuch bewegen sich von allein. Vorschlag: ein Handgriff des Müllers auf dem Umgang.
- Titelbild: Die Mühle in `titel.json` dreht jetzt mit dem Wind und kann vom gemalten Bild abweichen. Im Sammelschritt `werkzeug/titelbild` laufen lassen, dazu `godot/vorrat.sh`, denn die Form ist neu.
