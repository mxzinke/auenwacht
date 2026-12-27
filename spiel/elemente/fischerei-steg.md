# Fischerei und Steg

## Was es ist
Ein Bohlensteg auf Pfählen mit Netz, Bank für die Fischkörbe, Aalreuse und Stufen ins Wasser, daran vertäut ein Ruderboot, das sich mit dem Wind wiegt. Am Uferhaus lehnen Riemen, eine zweite Reuse und ein Netz an der Wand. Im Winter liegt das Boot kieloben auf Böcken an Land, und die Fischer hacken sich Löcher ins Eis.
Umfasst: `Art::{Fischer, Uferhaus}`, `Zier::Ruderboot`, `Haltung::{Angeln, Fang, Eishacken}`, `Geraet::{angel, korb_fisch}`, `Natur::Bootswetter`.

## Wo im Code
- Form: alles in `zimmerei/src/fischerei.rs`. `steg()`, `netz()`, `reuse()`, `boot()`, `boecke()` (Winter), `tau()`, `schwimmer()`, `am_haus()` (was am Uferhaus lehnt). `hof.rs` und `haus.rs` rufen sie nur auf. Schild und Wirtsarm: `zunft.rs`.
- Boot im Tal: `bild/src/boote.rs`. `liegeplatz()` sucht je Steg die Seite mit Tiefe und ohne Nachbarn, `wiegt()` bewegt, `Tau` zieht die Leinen nach.
- Angel, Schnur und Schwimmer: `godot/leute/seil.gd`. Der Schwimmer ist in der Gruppe `schwimmer`, dort spritzt `wirkung.rs`. Über einem Loch (Gruppe `eisloch`) rutscht er in dessen Mitte.
- Eisloch: Bild in `bild/src/eisloch.rs`, wann es offen ist in `Welt::eisloecher()`, `regeln/src/eis.rs`.
- Wege: `FISCHBANK`, `STEGWEG`, `STIEGE` und `um_die_bank()` in `regeln/src/werk.rs`. Bank und Stufen stehen als `BANK` und `STIEGE` noch einmal in `fischerei.rs`, beide zusammen ändern. Wie hoch der Fuß auf den Stufen steht, sagt `fischerei::stiege()`, gefragt von `leute/klettern.rs`.
- Handgriffe: `Weise::Angeln` in `regeln/src/leute/arbeit.rs`. Der Hieb ins Eis ist der Clip `eishacken` in `bewegung/arbeit.py`.

Geteilte Stellen, die auch andere treffen: `platz.rs` (`neben_der_bank` hält jeden Gehenden aus der Bank), `feierabend.rs` (niemand isst neben der Bank zu Mittag), `kraut.rs` (Schilf lässt Steg und Liegeplatz frei, Steine das Boot an Land), `wirkung.rs`, `eis.rs`, `haltung.rs`.

## Weitere Art hinzufügen
- Noch eine Bootsfarbe: eine Zeile mehr in `ANSTRICH`, `fischerei.rs`. Die Nummer des Stegs wählt aus. Danach `nachbarn` ansehen.
- Gerät auf dem Steg: in `steg()` aufrufen, wie `reuse()`. Frei bleiben muss die Mitte von x −0,5 bis 0,3, dort geht man. Danach `proben zwei_angler`.
- Noch ein Boot am selben Steg: `liegeplatz()` gibt heute eine Seite zurück, `poller(seite)` kennt beide.

## Ansichten
```
nah        | strasse | uhr 1 10 1; trocken; warte 14; am 58 0 3.6 30 5 .4
spiel      | strasse | uhr 1 10 1; trocken; warte 14; am 58 0 1 40 30 .6
boot       | strasse | uhr 1 10 1; trocken; warte 14; am 58 2 2.2 70 6 .4
sturm      | strasse | uhr 1 8 1; gewitter; wind 2.2 90; warte 25; am 58 2 2.2 70 6 .4
nacht      | strasse | uhr 1 22 1; trocken; warte 12; am 58 0.3 0.6 40 11 .5
winter     | strasse | uhr 3 7.5 1; trocken; warte 5; bis jemand Eishacken 1200; warte 9; am 58 0 3.9 40 7 .45
nachbarn   | stadt   | uhr 1 10 1; warte 14; am 169 0 1 30 14 .5
uferhaus   | strasse | uhr 1 10 1; trocken; warte 12; am uferhaus -2.5 4.5 340 6 .3
```

## Bewegung
- Boot: rollt, nickt, giert und hebt sich langsam, mit dem Wind mehr. Die Leinen gehen mit. Auf dem Ufer, auf Böcken und im Eis steht es still.
- Netz am Steg: bauscht sich im Wind (`w.haengt`), oben und an den Seiten fest.
- Schwimmer: folgt der Rutenspitze träge, wippt, ab und zu zupft etwas. Rund alle neun Sekunden ein kleiner Spritzer genau dort.
- Eisloch: wächst mit jedem Hieb, Splitter fliegen an der Spitze der Hacke.
- Bildrate: am Steg 169 in `stadt` gleich geblieben (`passe` in 2560x1664, Chip nah 132 ms vorher, 127 und 128 danach, aus der Höhe 166 vorher, 156 und 163 danach).
- Absichtlich still: Reuse, Riemen, das Netz am Uferhaus unter der Traufe.

## Zusammenspiel
| | Antwort | Ansicht |
|---|---|---|
| Wetter | Regen macht Holz und Netz dunkler. Schnee liegt auf Bohlen, Bank, Pfahlköpfen, Stufen und Kiel, nicht unter der Bank | sturm, zustaende |
| Wind | Boot, Leinen und Netz, siehe oben | sturm |
| Jahreszeit | Im Winter Boot an Land, sobald `Natur::Bootswetter` endet. Es wechselt nachts oder wenn niemand hinsieht. Wo es liegt, weichen Schilf und Steine (`Kraut::am_boot`), Bäumen und Pfaden geht es selbst aus dem Weg. Trägt das Eis, steigt der Fischer morgens die Stufen hinab und hackt sein Loch auf. Offen bleibt es, solange dort jemand angelt | winter |
| Uhrzeit | Nur das Licht. Der Steg hat keine eigene Lampe | nacht |
| Nachbarn | Zwei Stege nebeneinander: Boote suchen die freie Seite. Das Schilf bleibt weg. Volle Körbe holt die Salzerei | nachbarn |

## Offen
- Findet sich am Ufer kein Platz zwischen Pfad, Zaun, Haus und Bäumen, liegt im Winter gar kein Boot da (Stand `hand`, Haus 58). Vorschlag: es dann an die Hüttenwand lehnen.
- Die Regeln kennen das Boot an Land nicht. In `b2-tag42` steht nach einem Uhrsprung in den Winter ein Kind mitten darin (Haus 68), und wer quer über die Wiese abkürzt, ginge hindurch. Vorschlag: der Platz kommt aus `regeln` und sperrt dort im Winter die Karte.
- Auf dem Eis links vor dem Steg liegt ein kleiner weißer Zackenstrich ohne erkennbaren Sinn (Ansicht winter). Vermutlich kommt er aus dem Eisshader und gehört dann zum Blatt der Seen.
- Wer mit der Uhr springt, sieht die Angler auch nachts noch stehen, bis ihr Handgriff zu Ende ist.
- Zwei auf einmal auf den Stufen gehen dicht aneinander vorbei, sie warten nicht. Vorschlag: `eisschritt` wartet wie an der Schlitterbahn.
- Das Schild ist im Verhältnis zum Steg groß und verdeckt aus manchen Richtungen den linken Angler. Das gilt für alle Zunftschilder, `zunft.rs`.
