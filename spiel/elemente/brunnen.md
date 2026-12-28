# Brunnen

## Was es ist
Ziehbrunnen mit Dach, Haspel, Seil und Eimer im Dorf, auf dem Markt und in der Burg, dazu das Brunnenhaus mit vier Rohren und Bänken. Am Dorf- und am Marktbrunnen dreht jemand die Kurbel: Der leere Eimer geht hinunter, taucht ein und kommt voll und tropfend herauf. Nach zwei Runden sind beide Trageimer voll und gehen nach Hause.
Umfasst: `Art::Brunnenhaus`, `Zeug::Brunnen`, `Haltung::{Kurbeln, Schoepfen}`, `Geraet::eimer`, `brunnen.gdshader`. Der Hof um den Burgbrunnen steht im Blatt burg-kern, das Pflaster um den Marktbrunnen gehört zum Marktplatz.

## Wo im Code
- Form: `becken()`, `winde()`, `seil()`, `eimer()`, `dorfbrunnen()`, `marktbrunnen()` in `zimmerei/src/brunnen.rs`, Burgbrunnen in `innenhof.rs`, `brunnenhaus()` in `vorhaben.rs`. Die Maße aller vier stehen als `Masse` oben in `brunnen.rs`.
- Was sich bewegt: `Brunnenwerk` in `bild/src/brunnen.rs`. Haspel, Seil, Eimer, Wasser.
- Wasser, Eis, Zapfen, Strahlen, Tropfen: `brunnen.gdshader`. Wasser in getragenen Eimern: `eimerwasser()` in `bild/src/leute/geraete.rs`.
- Wo man an der Kurbel steht und wie tief der Eimer wann hängt: `Kurbel` und `tief()` in `regeln/src/brunnen.rs`. Wer geht: `wasser_holen()` in `musse.rs`.
- Bewegung: »kurbeln« in `bewegung/arbeit.py`, stehende Eimer in `helfen.py`, Seil von Hand in `godot/leute/seil.gd`.
- Dieselbe Zahl an drei Stellen: Achse 1,28, Kurbelarm 0,2 und Abstand 0,41 stehen in `zimmerei`, `regeln` und `arbeit.py`. `pruefen.py` und die Probe `an_der_kurbel` in `bild/tests/werk.rs` melden, wenn eine davon abweicht.

## Weitere Art hinzufügen
- Noch ein Brunnen an einem Haus: eine `Masse` in `zimmerei/src/brunnen.rs`, `becken()` und `bau.platz("brunnen", …)` im Bauplan, eine Zeile in `ARTEN` in `bild/src/brunnen.rs`. Mit `pfosten` über 0 bekommt er Haspel und Eimer, mit 0 die vier Strahlen.
- Soll dort jemand kurbeln: eine Zeile in `kurbeln()` in `regeln/src/brunnen.rs`.
Danach »blick«, »kurbel« und »eis« ansehen.

## Ansichten
Den Stand macht `cargo run --profile schnell -p regeln --example werkstaetten -- hand.json brunnen.json Brunnenhaus`.
```
dorf     | hand    | uhr 1 11 1; trocken; warte 12; sicht -1 -5 330 5 .5 1
blick    | hand    | uhr 1 11 1; trocken; warte 12; sicht -1 -5 330 1.95 .78 .1
kurbel   | hand    | uhr 1 11 1; trocken; bis Kurbeln @ .4 -6 1; sicht 0 -5.6 75 3.8 .35 1; warte 3
eis      | hand    | uhr 3 11 2; trocken; warte 12; sicht -1 -5 330 1.95 .78 .1
markt    | hand    | uhr 1 11 1; trocken; warte 12; sicht -30.8 39.6 170 6 .45 1
spiel    | hand    | uhr 1 11 1; trocken; warte 12; sicht -1 -5 20 40 .75
burg     | stufe4  | uhr 1 11 1; trocken; warte 12; am burg 2.9 5.6 20 5 .4 1
haus     | brunnen | uhr 1 11 1; trocken; lauf 20; sicht -44 -4 300 5 .2 .8
hausfrost | brunnen | uhr 3 11 2; trocken; lauf 20; sicht -44 -4 300 5 .2 .8
```
Das Kurbeln von Anfang bis Ende: `bis jemand Kurbeln 1500; beobachte Kurbeln 5.75 .24 4.4 .3 PFAD 50`. Am Marktbrunnen kurbelt etwa jeder Fünfte.

## Bewegung
| Was | Wie | Dauer |
|---|---|---|
| Kurbel, Trommel, Seil, Eimer | Folgen den Händen. Hinunter anderthalb Umdrehungen leer und schnell, herauf langsamer und voll. Bricht jemand ab, läuft der Eimer von selbst zurück | 5,75 s je Runde, zwei Runden |
| Wasser | Ruhig mit Spiegelung von Schacht, Dach und Himmel. Ringe und ein Platschen beim Eintauchen, danach fallen Tropfen vom Eimer | bis 8 s |
| Trageimer | Der linke ist nach der ersten Runde voll, der rechte nach der zweiten. Auf dem Heimweg sind beide voll | |
| Seil und Eimer in Ruhe | Schwingen ein wenig, im Sturm mehr | immer |
| Brunnenhaus | Vier Strahlen, Spritzer und Ringe. Niemand muss etwas drehen | immer |

In manchen Geschichten und beim Löschen zieht jemand von Hand am Seil (»schoepfen«). Es läuft dann über den Balken unter dem Dach, und der Eimer an der Haspel ist so lange weg.
Absichtlich still: die Haspel in der Burg, dort holt niemand Wasser.

## Zusammenspiel
| | Antwort | Ansicht |
|---|---|---|
| Wetter | Das Dach hält Rand und Wasser trocken, die Schindeln werden nass oder weiß | zustaende |
| Wind | Seil und Eimer pendeln stärker | zustaende |
| Jahreszeit | Das Eis wächst mit dem auf dem See. Unter dem Eimer bleibt ein Loch offen, an den Rohren hängen Zapfen, die Strahlen werden dünn | eis, hausfrost |
| Uhrzeit | Nachts spiegelt das Wasser den dunklen Himmel und nimmt nur wenig vom Schein der Laternen, neben dem Dorfbrunnen, am Markt und am Brunnenhaus brennt eine Laterne | zustaende |
| Nachbarn | An einer Kurbel steht immer nur einer. Ist sie besetzt, geht der Nächste zum anderen Brunnen oder macht etwas anderes | kurbel, markt |

Aufwand: je Brunnen vier bis fünf kleine Netze, kein Durchgang und keine Lampe mehr. Haspel und Eimer verschwinden ab 160 und 70 m, das Wasser ab 120 m. Mit `passe` aus 6 m Nähe gemessen: ohne das Wasser kostet das Bild gleich viel, der Unterschied liegt unter dem Rauschen.

Was hier geändert wurde und andere mit trifft:
- `haut()` in `turm.rs`: Die Bretter unter runden Dächern sind jetzt so dunkel wie der Schatten zwischen den Schindeln, vorher leuchteten sie orange durch die Ritzen. Gilt für alle runden Dächer.
- Wer Eimer trägt und sich im Stehen umdreht, setzt sie nicht mehr ein zweites Mal ab (`leute.rs` in `bild`). Gilt für alle mit Eimern.
- Sechs Proben in `regeln/tests` hingen am Zufall und messen jetzt breiter oder genauer: `vom_ersten_stamm_zum_ersten_brot`, `ein_dorf_lebt_nach_dem_kalender`, `auf_dem_turm_steht_einer`, `am_feuer_sitzen_leute_und_schlafen_dann_aus`, `ein_reisender_schlaeft_oben_und_zahlt`, `das_dorf_lebt_im_ring_weiter`.

## Offen
- An der Kurbel wird nicht umgegossen: Das Wasser ist im Trageimer, sobald der Brunneneimer oben ist. Vorschlag: ein eigener Griff zwischen den Runden, der kostet aber je Gang ein paar Sekunden.
- Brunnenhaus: Niemand holt dort Wasser oder sitzt auf den Bänken. Vorschlag: Plätze an den Rohren in `kurbeln()` aufnehmen, dazu eine Bewegung »Eimer unterhalten«.
- Burgbrunnen: Niemand arbeitet daran, siehe burg-kern.
- Wer beim Löschen oder in einer Geschichte einen Eimer schwingt, trägt ihn ohne sichtbares Wasser.
