# Regen und Gewitter

## Was es ist
Regenfäden mit Spritzern auf allem Festen, Pfützen mit Ringen, dunkle nasse Flächen und Kleider, Tropfen vom Dachrand, Blitz mit Donner und danach manchmal ein Regenbogen. Unter Dächern bleibt es trocken.
Umfasst: `luft.gdshader` (art 0), `tropfen.gdshaderinc`, `regenbogen.gdshader`, `gewitter.rs`, `Staub::Tropfen`, `Staub::Spritzer`, `Trieft`.

## Wo im Code
- Wann: `regeln/src/wetter.rs`, `front` (Schauer), `nass` (trocknet vier Stunden nach), `gewitter`. `Licht` in `landschaft/src/licht.rs` gibt es als `regen` und `nass` an alle Shader.
- Fäden und Spritzer: `natur/luft.gdshader`. Jede siebte Karte ist ein Spritzer. Sie sucht im Vertex-Teil in der Tiefe, wo ihre Säule auf etwas trifft: Boden, Dach, Mauer, Fass. Die Karte `ufer` (`landschaft/src/boden.rs`) sagt, was unter einem Dach liegt.
- Burg und Kirche in dieser Karte: `Haeuser::hochbauten()` in `bild/src/haeuser.rs`, mit den wirklichen Höhen je Meter. Nur so regnet es in den Burghof.
- Pfützen, dunkle Erde, nasses Pflaster: `natur/boden.gdshaderinc`, die Pfützen hinter `#ifndef TROCKEN`. In Bachbett und See liegen keine.
- Ringe auf See, Bach und Pfützen: `ringe()` in `natur/tropfen.gdshaderinc`.
- Kleider: `Trieft` in `bild/src/leute.rs` und `trieft` in `shader/kleid.gdshader`. Nach 25 Sekunden im Freien durchnässt, unter Dach nach 70 trocken.
- Dachrand: `traufen()` in `bild/src/haeuser/form.rs` findet die Kanten aus dem Netz, `wirkung.rs` lässt sie tropfen.
- Blitz und Donner: `bild/src/gewitter.rs`. Regenbogen: `regenbogen()` und `bogenkraft()` in `licht.rs`.

Die Dateien treffen auch andere: `boden` (Wege, Höfe), `wasser` und `bach`, `kleid` (alle Leute), `form.rs` (alle Häuser). Nach einer Änderung dort auch deren Blätter nachstellen.

## Weitere Art hinzufügen
- Ein Stoff, der nass wird: im Shader die Farbe mit `1.-.36*nass` malnehmen, wie in `bruchholz.gdshader`. `nass` und `regen` sind überall da.
- Eine Wasserfläche mit Ringen: `tropfen.gdshaderinc` einbinden und `ringe(ort, TIME, regen)` zur Neigung geben.
- Ein hohes Bauwerk mit offenem Hof: in `hochbauten()` in den Filter aufnehmen, dann `burghof` ansehen.
- Eine Dachform braucht nichts, `traufen()` findet ihre Kanten.

## Ansichten
```
spiel      | strasse | regen; warte 40; sicht 6 6 200 40 .5
hof        | strasse | regen; warte 40; sicht 6 6 200 22 .5
pfuetzen   | strasse | regen; warte 40; am lager -1 5 20 5 .6
vordach    | strasse | regen; warte 40; am lager 0 3 20 9 .4
leute      | strasse | regen; warte 900; nah gehen 5 30 .3
burghof    | b1-tag26 | regen; warte 40; am burg 0 4 20 17 .8
bach       | b2-tag42-bruecke | regen; warte 40; sicht 27 -64 300 16 .6
nacht      | strasse | regen abend; uhr heute 19.3; warte 14; sicht 24.5 -48 265 9 .4
blitz      | strasse | gewitter; warte 30; sicht 0 0 60 60 .2; blitz 120 30
danach     | strasse | regen; uhr heute 16.7; warte 40; sicht 6 6 200 22 .5
bogen      | strasse | regenbogen; warte 30; sicht 0 0 60 60 .2
```

## Bewegung
- Fäden fallen 13 m/s und treiben mit dem Wind. Ein Spritzer lebt eine halbe Sekunde: Der Ring wächst, vier Tropfen springen heraus.
- Vom Dachrand fällt es bei Regen in Schnüren, danach einzeln, bis alles trocken ist.
- Ein Blitz flackert höchstens dreimal in 0,62 Sekunden, der Donner kommt mit 340 m/s nach. Vier von fünf schlagen weit weg ein. Der Strich steht höchstens 190 m vor dem Auge, denn dahinter verdeckt ihn der Hang.
- Der Regenbogen steht still, gegenüber der Sonne.

## Zusammenspiel
| | Antwort | Ansicht |
|---|---|---|
| Wetter | Schneit es, gibt es Flocken statt Fäden und keine Spritzer. Nach dem Schauer bleiben Pfützen mit Himmel | danach, bogen |
| Wind | Fäden stehen schräg | spiel |
| Jahreszeit | Im Winter schneit es. Einen Regenbogen gibt es dann nicht mit `regenbogen`, im Spiel hängt er nur an Regen, Nässe und Sonne | bogen |
| Uhrzeit | Tropfen, Pfützen und nasses Pflaster leuchten nachts an Laternen. Der Regenbogen braucht eine Sonne unter 40 Grad | nacht, bogen |
| Nachbarn | Leute werden nass, unter Dach trocknen sie. Fell wird mit `nass` dunkler, auch im Stall. Offene Schmiede und Vordach bleiben trocken, im Burghof regnet es | leute, vordach, burghof |

## Kosten
Gemessen am 27.12. im Regen in `strasse`, 2560x1664, Blick aus 60 m, alte und neue Shader (`boden`, `luft`, `wasser`, `kleid`) in wechselnder Folge, vier bis sieben andere Spiele nebenher. Ganzes Bild in ms, die zwei schnellsten von drei:

| | alt | neu |
|---|---|---|
| alle Schritte | 155,5 und 156,9 | 156,0 und 157,2 |
| davon »Dicht« | 63,4 und 63,5 | 64,3 und 64,7 |

Der neue Regen kostet also rund 1 ms mehr, weil der Boden Himmel, Ringe und Lampen nur dort rechnet, wo wirklich eine Pfütze steht. Vor diesem Umbau stand der Chip in einem Lauf bei 162 statt 157 ms. Hof (22 m) und nah (9 m) lagen schon damals im Mittel rund 1 ms auseinander. Nachts an der Laterne (16 m) brauchte »Dicht« alt 68,5 bis 69,0 und neu 68,2 bis 69,9 ms. Trockene Tage nehmen `boden_trocken`, darin fehlen die Pfützen ganz.
Die Traufkanten zu suchen kostet beim Laden der größten Stadt (`kirche-fertig`, 173 Formen) zusammen 0,6 s, verteilt auf die Kerne, eine Form höchstens 71 ms. Nicht gemessen sind die fallenden Trauftropfen, höchstens sieben je Haus alle Zehntelsekunde.

## Offen
- Bäume, Gras und Wasser stehen nicht in der Tiefe des ersten Durchgangs. Spritzer unter einer Krone landen deshalb auf dem Boden, auf den Blättern selbst gibt es keine.
- Ein ferner Blitz ist nur bei flacher Kamera zu sehen, sonst liegt er über dem Bildrand. Dann bleiben der Lichtschein und der Donner.
- Zu Beginn eines Schauers bleiben Gruppen noch eine Weile im Regen stehen (`vordach`). Nach einer halben Minute sind sie fort. Vorschlag: In `musse.rs` ein laufendes Schwätzchen abbrechen, sobald `regen` steigt.
