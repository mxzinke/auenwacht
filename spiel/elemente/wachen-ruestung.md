# Wachen und ihre Rüstung

## Was es ist
Wer am Wachturm arbeitet, trägt Blau mit dem Wappen auf Brust und Rücken und eine Eisenkappe. Mit Rüstung kommen Eisenhut, Kettenhaube, Kettenärmel und ein Kettensaum unter dem Rock dazu, nach der Übung zwei gelbe Streifen am Arm. Jeder Zweite eines Turms ist Schütze. Spießträger haben den Schild auf dem Rücken, ohne Waffen aus der Schmiede eine Mistgabel und einen Fassdeckel.
Umfasst: wehrzeug.rs, laternen.rs, truppe.rs, streife.rs.

## Wo im Code
| Datei | Was |
|---|---|
| `bewegung/ruestung.py` | `helm` (Kappe, Eisenhut mit Haube, Verband), `KEHLE` (Kette unterm Kinn), `saum`, `streifen`, `kante` (schneidet den Kragen waagrecht) |
| `bewegung/tracht.py`, `glb.py` | `frau_/mann_wache` und `_ruestung`, welche Teile Kette sind (`gruppe` 19 und 20), `KRAGEN` |
| `bewegung/stoff.py` | `bahn(4)`: Steppstoff mit Wappen, schließt hinten nach 440 Punkten |
| `bewegung/kampf.py`, `helfen.py`, `alltag.py` | Stoß, Schuss, Wachgang, Stehen, bei Tag und mit Laterne |
| `bild/src/leute/wehrzeug.rs` | was auf dem Rücken hängt (`PLATZ`), sein Weg in die Hand und zurück. Die Bogensehne steht in `sehne.rs`, siehe [kampf.md](kampf.md) |
| `bild/src/leute/haltung.rs` | `Wacht`: Spieß, Bogen in der Hand oder umgehängt (`Locker`). `vorlagen.rs`: `MIT_WAFFE` |
| `bild/src/leute/laternen.rs` | Laterne in der Hand, am Gurt, Fackeln der Räuber |
| `bild/src/leute/kleidung.rs` | `stuecke`: welcher Kopf unter welchen Helm passt |
| `regeln/src/truppe.rs`, `streife.rs`, `kampf.rs` | Ausrüsten, Üben, Streife, Wehrgang, wer Schütze ist |

Gemeinsam genutzt: `tracht.py`, `stoff.py` und `glb.py` mit der Kleidung, `haltung.rs`, `geraete.rs` und `kampf.py` mit Kampf und Räubern, `innenfuss` in `streife.rs` mit den Räubern auf der Mauer.

## Weitere Art hinzufügen
- **Neues Stück am Leib:** Form in `geraete.py`, eine Zeile in `PLATZ` (Knochen, Ort, Drehung) und eine in `soll` darunter.
- **Neue Geste mit Waffe:** eine Zeile in `MIT_WAFFE`: Name, Leib, rechter Arm, linker Arm.
- **Neue Rüststufe:** ein Name neben `ruestung` in `tracht.py` für Leib und Hut, dazu der Zweig in `Leute::tracht`.

Danach `werkzeug/figuren`, `werkzeug/dran bau godot/einlesen.sh`, `werkzeug/bau`, dann `reihe-vorn` und `reihe-hinten` ansehen.

## Ansichten
```
reihe-vorn   | wachen  | uhr 1 11 1; trocken; tu 18 Stehen 600 -72 -4 0; tu 24 Stehen 600 -70.9 -4 0; tu 25 Stehen 600 -69.8 -4 0; tu 30 Stehen 600 -68.7 -4 0; tu 33 Stehen 600 -67.6 -4 0; warte 30; sicht -69.8 -4 0 6 .15 .1
reihe-hinten | wachen  | uhr 1 11 1; trocken; tu 18 Stehen 600 -72 -4 0; tu 24 Stehen 600 -70.9 -4 0; tu 25 Stehen 600 -69.8 -4 0; tu 30 Stehen 600 -68.7 -4 0; tu 33 Stehen 600 -67.6 -4 0; warte 30; sicht -69.8 -4 180 6 .15 .1
spiel        | wachen  | uhr 1 11 1; trocken; tu 18 Stehen 600 -72 -4 0; tu 24 Stehen 600 -70.9 -4 0; tu 25 Stehen 600 -69.8 -4 0; warte 30; sicht -70.9 -4 20 40 .7
winter       | wachen  | uhr 3 11 2; trocken; warte 3000; tu 18 Stehen 600 -72 -4 0; tu 24 Stehen 600 -70.9 -4 0; tu 25 Stehen 600 -69.8 -4 0; warte 40; sicht -70.9 -4 160 5 .15
regen        | wachen  | uhr 1 11 1; regen; tu 18 Stehen 600 -72 -4 0; tu 24 Stehen 600 -70.9 -4 0; tu 25 Stehen 600 -69.8 -4 0; warte 60; sicht -70.9 -4 20 5 .15
nacht        | wachen  | uhr 1 23 1; trocken; tu 18 Stehen 600 -72 -4 0; tu 24 Stehen 600 -70.9 -4 0; tu 25 Reden 600 -69.8 -4 0; warte 60; sicht -70.9 -4 20 5 .15
```
Den Stand `wachen` macht das Beispiel `wachstand` aus `hand`. Darin sind 18, 25, 33 und 120 Spießträger, 24, 30, 35 und 126 Schützen, 173 und 174 ohne Waffe. Gerüstet sind 18, 24, 25 und 30, geübt 25, 30, 120 und 126.
Reihen: Übung `stand uebt; ohne; warte 1; beobachte Schlag 6 .33 4.2 .12 PFAD 80`, Schuss `stand duelle; ohne; warte 1; beobachte Schuss 3 .25 5 .12 PFAD 80`, Schild vom Rücken `stand wachen; tu 18 Stehen 60 -70 -4 0; warte 3; tu 18 Abwehr 1.5 -70 -4 0; beobachte 18 .33 .03 4 .12 PFAD 120`, Streife `stand ring-wache; ohne; warte 2; beobachte 14 20 .5 7 .4 PFAD`.

## Bewegung
- Wache stehen: Gewicht von einem Bein aufs andere, Blick in die Runde, Daumen im Gurt. Der Schütze ebenso, mit freien Händen.
- Droht Gefahr oder beginnt die Übung, schwingt der Schild außen am linken Arm vorbei in die Hand, danach zurück. Der Bogen ebenso.
- Auf dem Rücken liegt die Bogensehne am Holz (`AM_HOLZ` in `sehne.rs`), gespannt ginge sie durch Schulter und Hüfte.
- Am Strohmann stoßen alle mit dem Spieß, sieben Mal, dazwischen federn sie in den Knien.
- Auf dem Feld, im Bett und auf der Bahre hat niemand Schild oder Bogen an sich. Wer fällt, dem liegt er daneben.
- Mit Absicht: Vor dem Tor und auf dem Wehrgang ist bei Alarm der Pfeil auf der Sehne, sonst nie.

## Zusammenspiel
| | Antwort | Ansicht |
|---|---|---|
| Wetter | Stoff wird nass und dunkel. Einen Regenumhang tragen Wachen nicht | regen |
| Wind | keiner, Rock und Fransen folgen nur dem Schritt | |
| Jahreszeit | Im Winter liegt ein Umhang über der Rüstung, Schild und Bogen darüber. Er deckt die gelben Streifen zu | winter |
| Uhrzeit | Nachts hat jeder seine Laterne in der Linken. Redet oder zeigt er, hängt sie am Gurt und leuchtet weiter | nacht |
| Nachbarn | Turm, Glocke und Strohmann: [wachturm-vorposten.md](wachturm-vorposten.md). Hiebe, Pfeile, Sehne und Blut: [kampf.md](kampf.md). Bei einem Überfall hat jede Wache am Tor ihren eigenen Platz. Wachen der Herren tragen deren Farben auf demselben Rock | |

## Offen
- Schild, Bogen und Köcher haben keinen Riemen vor der Brust. Vorschlag: ein Band wie `streifen` schräg um den Rumpf, je einmal für Mann und Frau, in `ruestung.py`.
- Abends geht im Stand `ring` eine Wache durch den Bach. Das tun dort alle: 88 Leute an einem Tag, weil Häuser auf beiden Seiten stehen und Brücken fehlen. Gehört zu Bach und Fluss, die Wachen haben daran keinen Anteil.
- Schützen ohne Waffe aus der Schmiede haben trotzdem einen Bogen. `schuetze` fragt nicht nach `bewaffnet`. Es zu ändern verschiebt das Gleichgewicht im Kampf.
- Der Umhang im Winter deckt die Streifen der Geübten zu. Vorschlag: `rang` auch auf dem Umhang, das gehört zur Kleidung.
- An Schulter und Achsel des einfachen Rocks ist die Grenze zwischen Steppstoff und Ärmel gezackt, wie bei allen Leuten. Gehört zur Kleidung.
