# Glockenturm

## Was es ist
Ein runder Steinturm mit offener Glockenstube unter dem Spitzdach, an dem mittags und zum Feierabend einer unten am Seil zieht: Glocke, Läuterad und Seil schwingen mit, und die Tauben fliegen auf.

Er ist ein Vorhaben ab Marktflecken, für den Markt zählt nur, dass er steht. Dreiecke: nah 8209 mit Glocke und Seil, fern 762. Die Tauben sind ein MultiMesh aus elf Stück und ab 140 m weg.

Umfasst: `Art::Glockenturm`, `Haltung::Laeuten`, `Wirkung::Gelaeut`, `taube.gdshader`

## Wo im Code
- `zimmerei/src/glockenturm.rs`: die Form. `pforte` Tür und Stufen, `stuhl` was die Glocke trägt samt Rolle und Luke, `gelaeut` alles Bewegte. Es liegt in `Bau::dreht` in der Reihenfolge `GLOCKE_NR`, `KLOEPPEL_NR`, `SEIL_NR`.
- `bild/src/glockenturm.rs`: `Glockenturm::zeige` rechnet Schwung, Klöppel und Seil aus dem, der zieht, und meldet jeden Schlag an `ton.rs` (`"glocke"`).
- `bild/src/tauben.rs`, `godot/shader/taube.gdshader`: Sitzen, Auffliegen, Runden, Landen (`bahn`). Flügel, Kopf und Beine bewegt der Shader.
- `regeln/src/gelaeut.rs`: wer läutet, wann und wo er steht.
- `bewegung/arbeit.py`, Zweig `laeuten`: der Zug am Seil. `bild/src/leute/ablauf.rs` hält ihn im Takt der Regeln.
- `bild/src/haeuser.rs`: `platz` zündet die Laterne an, `schirm` hält Schnee und Regen von der Glocke fern.

Höhe und Hub des Griffs stehen an vier Stellen, siehe `GLOCKENSEIL` in `arbeit.py`. Wer sie ändert, sieht danach die Ansicht `laeuten` an.

## Weitere Art hinzufügen
- Taube in anderer Farbe: eine Zeile in `GEFIEDER`. Mehr Tauben: Winkel und Abstand in `SITZE`, nicht vor die Pfosten und nicht ans Seil.
- Andere Läutezeit: die Stunden in `Welt::gelaeut`. Die Probe `einer_zieht_am_seil` nennt sie auch.
- Anderer Turm mit Seil: Form mit den drei Teilen in `Bau::dreht`, dazu `SEIL` und `PLATZ` für seinen Bauplan.

## Ansichten
Den Stand macht `cd regeln && cargo run --release --example werkstaetten -- STAENDE/hand.json STAENDE/glockenturm.json Glockenturm`, der Turm ist darin Nummer 810.
```
ganz      | glockenturm | uhr 1 11 1; trocken; warte 12; am 810 0 0 45 19 .2 5.6
hinten    | glockenturm | uhr 1 11 1; trocken; warte 12; am 810 0 0 200 11 .2 6
stube     | glockenturm | uhr 1 11 1; trocken; warte 12; am 810 0 0 -30 8 .05 7.6
tuer      | glockenturm | uhr 1 11 1; trocken; warte 12; am 810 0 1.6 25 6 .2 1.2
dach      | glockenturm | uhr 1 11 1; trocken; warte 12; am 810 0 0 60 10 .15 11.5
laeuten   | glockenturm | uhr 1 11.5 1; trocken; warte 4; bis jemand Laeuten 200; warte 30; am 810 -1.65 1.5 40 4.6 .2 .55; warte 2
schwung   | glockenturm | uhr 1 11.5 1; trocken; warte 4; bis jemand Laeuten 200; warte 92; am 810 0 0 45 11 .15 7.6; warte 2
spiel     | glockenturm | uhr 1 11 1; trocken; warte 12; am 810 0 0 -40 42 .6
abends    | glockenturm | uhr 1 20 1; trocken; warte 12; am 810 0 0 40 12 .2 3.4
```
Alle Wetter und Zeiten: `werkzeug/element zustaende glockenturm glockenturm "am 810 0 0 45 15 .2 5"`.

## Bewegung
- Knapp eine Stunde vorher geht jemand hin, der in 60 m Umkreis Zeit hat, wartet am Seil und zieht zur vollen Stunde siebenmal, alle 2,2 s. Kommt niemand, hängt die Glocke still.
- Die Glocke schaukelt sich in den ersten zwei Zügen auf und braucht nach dem letzten eine Viertelminute, bis man nichts mehr sieht. Der Klöppel hinkt nach, und es klingt, wenn er am Rand liegt.
- Das Seil geht mit den Fäusten auf und ab. Es läuft über die Rolle unter der Traufe auf das Rad neben der Glocke.
- Beim ersten Schlag fliegen die Tauben auf, jede ein wenig später als die andere, kreisen und landen nach rund 25 Sekunden wieder auf ihrem Platz. Alle ein bis drei Minuten tun sie das auch ohne Grund, außer nachts und im Regen.
- Der Wetterhahn dreht sich in den Wind.

## Zusammenspiel
| | Antwort | Ansicht |
|---|---|---|
| Wetter | Dach wird nass und weiß, Eiszapfen an der Traufe. Glocke, Rad und Boden der Stube bleiben trocken | `zustaende` |
| Wind | Das freie Seil schwankt ein wenig, unten höchstens eine Handbreit, der Hahn dreht sich. Die Glocke ist zu schwer | `zustaende`, sturm |
| Jahreszeit | Nichts Eigenes | `zustaende` |
| Uhrzeit | Geläut um 12 und 18 Uhr, am Markttag um 8, 12 und 17. Laterne vom Abend, bis die Letzten heimgehen. Tauben schlafen von 20.30 bis 5.12 Uhr | `laeuten`, `abends` |
| Nachbarn | Hat die Kirche Glocken, gehören ihr Mittag und Feierabend, und der Turm läutet nur noch den Markt ein und aus. Läutet er, schweigt die Burg. Kommt am Markttag niemand ans Seil, schlägt die Kirche einmal, ohne sie bleibt es still | |

Laterne und Regel dahinter gelten auch für Brunnenhaus und Marktkreuz: Dort brannte sie vorher nie.

## Offen
- Sockel, Stufen und Türsturz: bleiben auch bei hohem Schnee frei, weil das Dach neun Meter darüber weiter hinausragt (`zimmerei::gedeckt`). Richtig wäre, dass Schnee unter hohen Dächern schräg hereinweht, das betrifft alle Häuser.
- Traufe von unten: Man sieht nur die Spitzen der Ziegel, weil `turm::haut` keine Unterseiten baut. Die Kamera des Spielers kommt nicht so tief.
- Marktglocke auf dem Platz (`fest::glocke`): Sie steht dort nur, solange es weder Glockenturm noch Kirche gibt, und bewegt sich beim Läuten nicht. Gehört zum Marktplatz.
- Hände am Seil im Sturm: Das Seil schwankt auch, während einer zieht, gerechnet bis fünf Zentimeter neben die Fäuste. Abhilfe: dem Seil beim Ziehen den Wind nehmen, dafür fehlt `haus.gdshader` ein Schalter.
- Klang: nur nach Code geprüft, angehört hat ihn noch niemand.
- Sturmglocke: Beim Überfall läutet der Wachturm, der Glockenturm bleibt still.
