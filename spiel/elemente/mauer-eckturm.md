# Mauer und Eckturm

## Was es ist

Der Ring ums Dorf: Palisade aus angespitzten Stämmen, dann Steinmauer mit Zinnen und Wehrgang, dann der Wehrgang unter Ziegeln, an den Ecken Türme. Er folgt jedem Hang und Knick, steht im Bach auf Bögen (die Palisade auf einem Rechen) und läuft an Fels und See in Stufen aus. Palisaden zeigen Axthiebe, Stümpfe und Trümmer, bis jemand sie flickt. Steinmauern gehen im Spiel nicht kaputt.
Die Tore gehören zum Blatt `tor`.
Umfasst: `Art::{Mauer, Eckturm}`

## Wo im Code

| Datei | Was |
|---|---|
| `zimmerei/src/mauer.rs` | `Wehrbau` beschreibt ein Stück, `mauer` baut Stein, `hurde` die überdachte Stufe, `steinturm` den Turm, `steinzunge` das Ende an Fels und Wasser, `Gewoelbe` die Bögen. Gebaut wird gerade, `biege` macht daraus Gefälle und Gehrung |
| `zimmerei/src/mauer/holz.rs` | `palisade`, `holzturm`, `holzzunge`, `bohlen` (Gang für alle Stufen), `wall` (Erde am Fuß), `wuchs` und `rinde` (wie Stamm Nummer i steht und wo seine Rinde liegt) |
| `zimmerei/src/mauer/bruch.rs` | `hiebe`: Kerben in vier Tiefen, auf die Rinde gelegt, und Stümpfe. An der Pforte und über dem Bach gibt es beides nicht, dort zählen die Stämme anders. `truemmer`: was danach herumliegt |
| `zimmerei/src/mauer/beiwerk.rs` | `kram`: Fässer, Heu, Bank, Speere an der Innenseite |
| `bild/src/wehr.rs` | `gestalt` misst Nachbarn und Boden, `auslauf` findet Fels und See, `schluessel` sagt, wann neu gebaut wird, `altes` zieht beim Umbau die Palisade, `Belagerung` stellt Leitern, Trümmer und Kerben |
| `bild/src/tuer.rs` | `im_turm`: Wachen öffnen die Türen vom Gang in den Turm |
| `regeln/src/ring.rs`, `ring/` | Preis, Stufen, wo der Ring dicht ist, Leitern |
| `regeln/src/streife.rs` | Runde der Wachen, Belagerung, Flicken |

Der ferne Bau wirft auch nah den Schatten. Was nah und fern verschieden steht, hat einen Schatten am falschen Ort. Darum Orte nie mit `w.los` bestimmen, sondern aus `saat`.

## Weitere Art hinzufügen

- Ding am Mauerfuß: Zeile in `dinge` (beiwerk.rs), einmal nah, einmal mit wenigen Ecken für fern, dazu `wahl % 7` anheben.
- Turmkopf: `Kopf` in `turm.rs` und die Auswahl `saat % 4` in `steinturm`.
- Stufe: `GANG` in mauer.rs, Preis in `ring.rs`, Zweig in `mauer`.

Danach `element mauer-eckturm` und die Tests von `zimmerei` (Normalen, Dreiecke, dichte Fugen).

## Ansichten

Die Stände macht `cargo run --profile schnell -p regeln --example mauerstand -- b2-tag42.json AUS.json STUFE [leidet]`: `mauer-b2-0`, `-1`, `-2` sind Palisade, Stein und überdacht, `mauer-leid-0` und `-1` haben acht Stücke in allen Schäden und Bauzuständen. Das Beispiel nennt auch die Stücke an Knick, Hang, Bach, Fels und See.

```
holz    | mauer-b2-0   | uhr 1 11 1; trocken; warte 12; am 464 0 0 180 9 .5
hang    | mauer-b2-0   | uhr 1 11 1; trocken; warte 12; am 499 0 0 20 12 .3
kerben  | mauer-leid-0 | uhr 1 11 1; trocken; warte 12; am 447 0 0 0 8 .3
bruch   | mauer-leid-0 | uhr 1 11 1; trocken; warte 12; am 448 0 0 180 9 .5
stein   | mauer-b2-1   | uhr 1 11 1; trocken; warte 12; am 464 0 0 180 10 .3
see     | mauer-b2-1   | uhr 1 11 1; trocken; warte 12; am 451 0 0 180 14 .4
fels    | mauer-b2-2   | uhr 1 11 1; trocken; warte 12; am 499 0 0 200 14 .5
umbau   | mauer-leid-1 | uhr 1 11 1; trocken; warte 12; am 452 0 0 180 9 .7
schnee  | mauer-b2-2   | uhr 3 8 1; schneefall; warte 12; am 471 2.5 0 180 12 .9
nacht   | mauer-b2-1   | uhr 1 23.5 1; warte 20; am 464 0 0 180 10 .5
wind    | ring         | uhr 0 10 1; trocken; wind 2.4 30; warte 12; sicht 50.96 -40.34 -67 45 .5
weit    | mauer-b2-1   | uhr 1 11 1; trocken; warte 12; am 464 0 0 180 60 .5
```

## Bewegung

- Wachen steigen über die Leiter auf den Gang und gehen ihre Runde (19:30 bis 5:30 und 14 bis 17 Uhr). Die Turmtür geht auf, sobald eine auf 1,15 m heran ist, und fällt hinter ihr zu. Der Nächste steigt erst auf die Leiter, wenn der Vordere zwei Drittel hinauf ist (nicht bei Alarm, nicht die Räuber). Ansehen: `live 'stand ring; uhr 3 13.5 1; warte 2; bis jemand Steigen 900; beobachte nochmal 26 .5 7 .7 PFAD 180'`.
- Räuber hauen in die Palisade: vier Tiefen nach Schaden, bei Bruch fallen Stämme um die Mitte aus. Beim Flicken und Bauen schließt sich die Mitte zuletzt.
- Die untere Tür im Steinturm bleibt zu, niemand benutzt sie. Der Holzturm hat keine Türen.

## Zusammenspiel

| | Antwort | Ansicht |
|---|---|---|
| Wetter | Regen dunkelt Stein und Holz, Schnee liegt auf Zinnen, Gang, Geländer und Dach. Unter dem Dach bleibt der Gang frei | schnee |
| Wind | Wimpel und Banner wehen, hängen bei Flaute (Form und Bewegung: Blatt `burg-tuerme`). Sonst bewegt sich nichts | wind |
| Jahreszeit | Efeu bleibt grün, der Bach im Bogen friert zu, Grasbüschel verschneien | schnee |
| Uhrzeit | Laternen auf dem Gang und an der Turmtür brennen ab der Dämmerung, Wachen tragen eigene | nacht |
| Nachbarn | Fels, See und Bach (`auslauf`, `durchlass`), Tore ohne Gehrung, Stufe am Turm bei Gefälle. Liegt ein Stamm dort, wo die Mauer fertig wird, rollt er an ihren Fuß (`karte_pruefen`), sonst liefe der Träger in die Wand | see, fels, stein |

Geteilt mit anderen: Die Schneekante in `schnee.rs` gilt jetzt auch für fast flache Traufen, bei allen Dächern. Alle Mauerstücke haben denselben Ziegelbrand (`haeuser.rs`). `tuer.rs` dient auch Häusern und Gasthof.

Kosten: gegenüber dem Stand vor dem 27.12. je Mauerstück nah höchstens 44 und fern 26 bis 51 Dreiecke mehr, kein neuer Durchgang. Mit `passe` nicht gemessen.

## Offen

- Heu und Fässer unter dem Gang der Palisade bekommen Schnee, obwohl Bretter darüber liegen. Der Shader kennt kein Dach aus Brettern. Vorschlag: `kram` dort als überdacht kennzeichnen.
- Bauleute am Bach stehen bis zu den Knien im Wasser, die Böcke auch. Vorschlag: dort von außen oder von der Rüstung arbeiten lassen.
- Wo ein Räuber an Pforte oder Bach in die Palisade haut, sieht man nur den fertigen Bruch, keine Kerben davor. Vorschlag: `reihe` gibt Ort und Nummer ihrer Stämme heraus, `hiebe` baut darauf.
