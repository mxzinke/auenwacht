# Brücken und Furten

## Was es ist
Wo ein Weg den Bach oder die Flachstelle eines Flusses kreuzt: Trittsteine in der Furt, ein Bohlensteg unter dem Kiesweg, ein gemauerter Bogen unter dem Pflaster, ab 6,8 m mit zwei Bögen und einem Eisbrecher am Mittelpfeiler.
Umfasst: `Uebergang::{Furt, Steg, Bogen}`.

## Wo im Code
| Datei | Was |
|---|---|
| `zimmerei/src/bruecke.rs` | Die Form. `furt()` und `findling()`, `steg()`, `bogen()` mit `keil()`, `pflaster()`, `pfeiler()`, `eisbrecher()`. y = 0 ist die Mitte zwischen beiden Ufern. Die Höhe des Belags kommt als `bahn(t, x)` von außen, also immer aus `regeln`. Pfosten und Widerlager reichen `TIEF` in den Boden |
| `regeln/src/strasse.rs` | `Bruecke`: Ort, Uferhöhen, `quer` (wie schief das Ufer liegt), `bahn()`, `gelaender()`. `querungen()` sucht, wo ein Weg den Bach kreuzt, und zieht den Belag weiter, bis das Ufer trocken ist. `trittstein()` hebt jeden Stein eine Handbreit übers Wasser |
| `regeln/src/strasse.rs` | `tritt_hoehe()` ist der Boden für Fußgänger, mit Trittsteinen. `boden_hoehe()` ist der Boden für Hufe, Räder und Dinge: Sie waten neben den Steinen |
| `regeln/src/hof.rs`, `weg.rs` | `zaeune()` nimmt die Geländer mit, deshalb geht niemand hindurch. Wer unterwegs ist, wenn eine Brücke fertig wird, sucht neu (`wege_neu`). Für Wagen ist es daneben und gleich hinter den Pfeilern teurer (`Karte::pforten`, `fuer_wagen`), so fahren sie gerade auf und gerade ab |
| `bild/src/aufbau.rs` | `soll()` stellt sie auf, auch die im Bau. `gleiche_stelle()` tauscht ohne Wachsen, wenn der Weg nur länger wurde. Sand und Steinstapel der Baustelle liegen am Ufer, nicht im Bach |
| `bild/src/abdruck.rs`, `wirkung.rs` | `platscht` meldet jeden Tritt im Wasser und jedes Rad alle 9 cm, `watet()` wirft dort Tropfen. Staub gibt es dann keinen |

Geteilte Stellen, die auch andere treffen:
- `standfuss.rs`, `leute/klettern.rs`, `leute/standort.rs`: jeder Fuß fragt `tritt_hoehe()`.
- `tiere.rs`: Tiere unter 0,7 m Höhe nehmen die Steine, größere waten. `tiere/gespann.rs`, `tiere/vieh.rs`, `karren.rs`, `haeuser/waren.rs`, `requisiten.rs`, `leute/paare.rs`: `boden_hoehe()`. Wer hier `land.y()` nimmt, stellt sein Ding unter die Brücke in den Bach.
- Wasser, Schaum und Ufersteine gehören zum Bach (`landschaft`).

## Weitere Art hinzufügen
- Neuer Übergang: Zeile in `Uebergang`, Form in `uebergang()`, Zuordnung zum Belag in `aufbau.rs`, `uebergang(&Bruecke)`. Danach `auffahrt` und `ochse` ansehen: Der Belag muss an allen vier Ecken im Weg aufgehen.
- Anderer Schwung: nur `Bruecke::bahn()`. Bild, Füße und Räder folgen von selbst.
- Neuer Stein im Pflaster: Ton in `TON`, in `pflaster()`.

## Ansichten
```
bogen    | bruecke-hand  | uhr 1 11 1; trocken; warte 12; sicht -29.5 10.5 40 5.4 .45
auffahrt | bruecke-hand  | uhr 1 11 1; trocken; warte 12; sicht -29.5 10.5 150 8 .3
leute    | bruecke-hand  | sicht -29.5 10.5 40 6 .5; warte 96
ochse    | bruecke-ochse | sicht 28.8 23 126 13 .4; warte 160
furt     | furt-hand     | sicht -29.8 10.2 8 5 .35; warte 84
watet    | furt-ochse    | sicht 26.8 23 125 7 .3; warte 240; zeichne 1; warte 40
regen    | bruecke-hand  | uhr 2 11 3; regen; warte 30; sicht -29.5 10.5 40 5.4 .45
nacht    | bruecke-hand  | uhr 2 21 3; trocken; warte 12; sicht -29.5 10.5 40 7 .45
winter   | bruecke-hand  | uhr 3 11 2; schnee 1 1; warte 30; sicht -29.5 10.5 40 7 .45
```
Tropfen stehen in Bildern still in der Luft und werden immer mehr, wenn `zeichne 1` fehlt.
Die Stände macht das Beispiel `bruecke`. Es baut die Brücke, zeigt, was wo steht, und hält kurz vor einem Übergang an:
```
cargo run --release -p regeln --example bruecke -- raeuber-eingemauert.json rbogen.json 3 pflaster bei -29.8 10
… -- rbogen.json wer 48 Hand bruecke-hand.json Bogen 5
… -- raeuber-eingemauert.json wer 240 Hand furt-hand.json Furt 5
… -- 5013 fluss.json 4 0 pflaster            neues Tal zu dieser Saat, Brücke über den Fluss mit zwei Bögen
… -- fluss.json wer 480 Ochse bruecke-ochse.json Bogen 8
… -- 5013 wer 480 Ochse furt-ochse.json Furt 5
… -- 5008 bau.json 0.14 0 pflaster           halb gebaut: sicht -62.5 -46.5 0 7 .4, ohne »pflaster« der Steg
… -- STAND.json wer 96                       wer hinübergeht, und ob jemand durchs Geländer ging
```

## Bewegung
- Die Brücke steht still. Im Bau wächst sie mit der Arbeit: erst der Bogen, dann Gewölbe und Mauern von den Ufern zur Mitte, dann Belag und Brüstung. Beim Steg erst Pfosten und Balken, dann Bohlen, zuletzt der Handlauf.
- Fußgänger setzen in der Furt den Fuß auf die Steine. Hufe, Räder und wer einen Ochsen führt gehen durchs Bett und spritzen.
- Bildrate: kein Unterschied über das Rauschen hinaus. `passe` in 2560x1664 vor dem Bogen, Summe der Schritte vorher 110,2 und 113,9 ms, danach 111,2 und 112,9 ms.
- Absichtlich still: Bohlen federn nicht, Geländer wackeln nicht.

## Zusammenspiel
| | Antwort | Ansicht |
|---|---|---|
| Wetter | Nässe dunkelt Stein und Holz. Schnee liegt auf Belag und Brüstung, nicht unter dem Bogen | regen, winter |
| Wind | keine | |
| Jahreszeit | Nur über Schnee und Laub. | winter |
| Uhrzeit | Nur das Licht, eine eigene Lampe hat sie nicht | nacht |
| Nachbarn | Der Belag folgt der Böschung, auch schräg zum Hang, und endet bündig im Weg. Ein Weg, der am Bach endete, bekommt eine Brücke bis ans andere Ufer. Solange die alte Brücke trägt, sieht man die neue nicht. Laternen und Bänke halten 2,8 m Abstand (`zierde.rs`) | auffahrt, ochse |

## Offen
- Biegt der Weg gleich hinter der Brücke scharf ab, schneidet der Planwagen mit den Hinterrädern die Brüstung (Stand `rbogen` oben, -29.5 10.5, dort steht ein Gartenzaun 1,5 m vor der Abfahrt). Vorschlag: `Welt::vorschlag` verlangt an beiden Enden drei gerade Meter.
- Bei 34.3 -54.3 in `b2-tag42-bruecke` stehen zwei Pfosten des Wehrgangs im Steg darunter. Gehört zu [mauer-eckturm.md](mauer-eckturm.md).
- Bei -6.6 23.9 in `b2-tag42` stehen Haustreppe und Baum im Bach neben der Furt, Hühner laufen durchs Wasser.
- Am Pfeiler und an den Pfosten staut sich kein Schaum. Der Bachshader kennt nur Steine aus `landschaft`.
- In den alten Tälern mit gemaltem Bach (`ring`, `dorf2`) hat das Wasser keine Tiefe. Dort spritzt nichts.
