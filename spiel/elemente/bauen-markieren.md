# Bauen und Markieren

## Was es ist
Was die Maus in der Welt zeigt: das Haus in der Hand, Bauplätze, Kreise, Wege, Reichweiten, die Grenze mit ihren Steinen, der Umriss von Verdecktem und der Wimpel, wo eine Wache hin soll.
Umfasst: `Modus::*`, `Wahl::*`, `zeichen.gdshader`, `vorschau.gdshader`, `vorschau_tiefe.gdshader`, `vorschau.gdshaderinc`, `umriss.gdshader`, `umriss_linie.gdshader`, `umriss_sicht.gdshader`, `wimpel.gdshader`.

## Wo im Code
- Farben: `ton` in `bild/src/zeichen.rs`, die einzige Tabelle.
- Formen am Boden: `Zeichen` in `bild/src/zeichen.rs`. `band` und `neben` sind Linien, `matte` ein Streifen, `ring` und `fussring` Kreise, `umriss` ein Haus, `platz` ein guter Platz, `sperre` ein verbotener, `vorhang` und `trommel` stehen auf. `hoch()` sagt, wie hoch das alles liegt: Boden, Brücke, Bach oder See.
- Aussehen: `zeichen.gdshader` kennt fünf Sorten (Linie, Fleck, Sperre, Schleier, Hof). Dort stehen Mindestbreite, dunkler Saum und Helligkeit.
- Wer was zeichnet: `zeichne()` und Nachbarn in `bild/src/spiel/zeichnen.rs`, der Straßenzug in `strecke.rs`, die Mauer in `zug.rs`.
- Grenze: `vermessen()` und `grenze()` in `zeichen.rs`, gerechnet nebenher und nur neu, wenn Land dazukommt. Wessen Land wo liegt, sagt `Land::im_gebiet()` in `regeln/src/land.rs`.
- Haus in der Hand: `Haeuser::halte()` in `bild/src/haeuser.rs`. Erst schreibt `vorschau_tiefe` nur die Tiefe, dann malt `vorschau` darauf. So sieht man vom ganzen Gebälk nur das Vorderste.
- Umriss: `strich()` in `bild/src/leute/umriss.rs`. Er gilt für Leute und für das Haus in der Hand. `sohle` lässt weg, was im Boden steckt, bei Leuten steht sie aus.
- Wimpel: `faehnchen()` und `wimpel()` in `bild/src/truppe.rs`, der Wind kommt aus `fahne.gdshaderinc` wie bei allen Fahnen. Die Fahne einer Rotte steht in `bild/src/wappen.rs` (`rottenfahne`), aus demselben Stoff und mit gemaltem Tuch.

## Weitere Art hinzufügen
Eine neue Farbe ist eine Zeile in `ton`. Eine neue Bedeutung ist ein Zweig in `zeichnen.rs`, der eine der Formen oben mit dieser Farbe ruft. Ein neues Muster (etwa gepunktet) bekommt eine Nummer in `zeichen.rs` und einen Zweig in `zeichen.gdshader`. Danach `nah`, `nacht` und `schnee` ansehen: Was dort lesbar ist, ist es überall.
Farben liegen dunkler in der Tabelle, als sie aussehen, der Shader hebt sie am Tag auf das 1,9-Fache.

## Ansichten
```
weide     | dorf1 | uhr 0 6.5 1; trocken; warte 12; modus bau weide; warte 60; sicht -30 40 200 26 .5; hand weide; warte 5
nah       | hand | uhr 1 11 1; trocken; warte 12; wahl haus 193; sicht 17 -35 30 32 .6; warte 3
abriss    | winter | uhr 3 13 2; trocken; warte 12; modus abriss; warte 5; sicht 17 -35 30 40 .6; ueber 17 -35; warte 5
verboten  | hand | uhr 1 11 1; trocken; warte 12; modus bau wohnhaus; warte 60; sicht 0 0 20 45 .7; ueber 0 0; warte 10
muehle    | b2-tag42 | uhr 1 11 1; trocken; warte 12; modus bau muehle; warte 60; sicht 67 7 60 34 .5; hand muehle; warte 5
nacht     | b2-tag42 | uhr 1 23.5 1; trocken; warte 12; modus bau wohnhaus; warte 60; sicht -2 -73 200 34 .5; hand wohnhaus; warte 5
regen     | b2-tag42 | gewitter; warte 12; modus bau wohnhaus; warte 60; sicht -2 -73 200 34 .5; hand wohnhaus; warte 5
schnee    | winter | schneefall; warte 12; modus bau wohnhaus; warte 60; sicht -52 -37 20 45 .6; hand wohnhaus; warte 5
steg      | b2-tag42 | uhr 1 11 1; trocken; warte 12; nah 18 9 40 .5; wahl mensch 18; warte 20
wimpel    | b2-tag42 | uhr 1 11 1; trocken; warte 12; raub 54 0 4; tempo 0; warte 60; sicht 48.3 4.4 60 8 .4; wind 1.4 90; warte 30
```
Die Mauer in Grün: `stand b2-tag42; sicht -2 -73 200 40 .8; modus mauer; warte 60; klick 500 440; warte 5; klick 900 440; warte 5; zeiger 900 560`.

## Bewegung
- Ringe, gute Plätze und das Haus in der Hand atmen langsam, ein Atemzug in knapp zwei Sekunden. Der Auswahlrahmen und die Grenze stehen still.
- Mit der Axt bekommt das Haus unter der Maus einen ruhigen roten Rahmen, nach dem ersten Klick atmet er (`abriss`).
- Der Wimpel dreht sich in den Wind, hängt bei Flaute am Stock und wächst in einer Sechstelsekunde aus dem Boden.
- Mühlenflügel, Rad und Torflügel des Hauses in der Hand stehen absichtlich still.
- Nichts weicht aus: Bäume, Büsche und Häuser bleiben, wie sie sind. Was dahinter liegt, bekommt einen Umriss.

## Zusammenspiel
| | Antwort | Ansicht |
|---|---|---|
| Wetter | Linien sind im Regen etwas matter, bleiben aber über dem nassen Boden hell. Grenzsteine werden nass und tragen Schnee | regen, schnee |
| Wind | nur der Wimpel, am selben Wind wie Fahnen und Gras | wimpel |
| Jahreszeit | auf Schnee trägt der dunkle Saum die Linie. Auf Eis und Wasser liegt sie auf der Oberfläche | schnee, steg |
| Uhrzeit | Nachts leuchten Linien auf 0,6 gedämpft weiter, das Haus in der Hand auch. Es ist keine Lampe und wirft kein Licht | nacht |
| Nachbarn | Hinter Dach und Krone läuft ein grüner Umriss, hinter allem Übrigen der der Leute. Der Kreis liegt auf Steg und Wehrgang unter den Füßen, nicht im Wasser darunter | muehle, steg |

Aufwand: Das Haus in der Hand kostet den Chip 0,4 ms (`b2-tag42`, 1440x900, 57,8 gegen 57,4), alle Zeichen samt Grenze gehen im Messrauschen unter (72,5 und 74,2 mit, 72,0 ohne). Auf dem Prozessor bleibt jedes davon im Mittel unter 1 ms je Bild. Keine Lampe, kein Schatten. In 2560x1664 neben neun anderen Spielen: Bauplätze und Grenze 135 bis 139, ohne sie 133 bis 149, also nicht messbar. Das Haus in der Hand dort: 137,5 und 131,9 mit, 134,1 ohne es, 131,1 mit leerer Hand, auch das im Rauschen.

## Offen
- Haus in der Hand über Bäumen: Man sieht nicht, welche gefällt werden. Vorschlag: ihre Stämme in `ton::GLUT` umringeln.
- Haus in der Hand auf einer Baustelle mit Acker oder Weide: ohne Umriss hinter Bäumen, weil der Zaun dem Hang erst im Shader folgt und der Umriss das nicht kann. Das Gatter der Weide fehlt aus demselben Grund. Vorschlag: `am_hang()` auch in `umriss_linie.gdshader`.
- Gewähltes fremdes Gebiet: Die goldene Linie innen am Grenzseil verschwindet im Wald unter den Kronen. Vorschlag: Grenzsteine auch dort, wo die Linie frei liegt.
