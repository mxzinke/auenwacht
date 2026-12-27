# Maibaum und Frühling

## Was es ist
Am 3. und 4. Frühlingstag steht ein sieben Meter hoher, geschälter Maibaum mit grünem Wipfel, blau-weißem Band, Zunftzeichen und einem Kranz an vier Seilen auf dem Platz. Acht Leute nehmen je ein Seidenband in die Hand und tanzen im Kreis. Auf den Tischen stehen Blumen, die Bühne trägt Grün und zwei junge Birken.
Umfasst: `Zier::{Maibaum, Maikranz, Girlande, Buehne}`, `Festding::{Maibaum, Buehne}`, `Festlast::{Mast, Kranz}`, `Festzeit::Mai`, `Wirkung::Reigen`, `maiband.gdshader`, `maibaum.rs`, `greifen.rs`, `reigen.rs`.

## Wo im Code
- Form: `zimmerei/src/fest.rs`: `maibaum` (Stamm, Band, Zunftzeichen, Keilsteine), `maikranz`, `maststueck` (was man trägt), `girlande`, `buehne`, `maistrauss` und `maibuehne`. Maße als `MAIKRANZ`, `MAIRUND`, `MAIGRUEN`, Farben `SEIDE`, `BLUEHT`, `BIRKE`.
- Bild: `bild/src/maibaum.rs`. Kranz, Wipfel und die acht langen Bänder (ein Zeichenaufruf, `maiband.gdshader`) hängen am Stamm. `gruene` stellt Strauß und Bühnengrün dazu. Alles andere am Fest zeichnet `aufbau.rs`, wie weit es ist, sagt `teil` in `festplatz.rs`.
- Tanz: `regeln/src/reigen.rs`. Zahlen oben in der Datei: Bänder, Kreis, Runden, Schritt, Geduld, Pause. `zum_reigen` vergibt ein Band, `reigen` führt, `tanzboden` und `maiplatz` suchen den Platz dafür.
- Aufbau: `regeln/src/festbau.rs`: `lasten`, `baumlage` (wohin er liegt), `hebeplatz` und `festheben` (aufrichten, umlegen).
- Hände am Stamm: `Greifer` in `bild/src/greifen.rs` legt beide Hände an, wo der Stamm gerade ist. `packt_an` in `leute/standort.rs` sagt, wer greift. Gilt auch für die Weihnachtstanne.
- Tanzschritt: `reigen` und `reigen_steht` in `bewegung/folgen.py`, für Große und Kinder.

## Weitere Art hinzufügen
- Zunftzeichen: ein Zweig in `zunftzeichen`, die Nummer in die Liste bei `maibaum`. Danach `zeichen` ansehen.
- Blume: eine Farbe in `BLUEHT`, sie kommt in Kranz, Strauß und Girlande vor.
- Schmuck für noch ein Festding im Mai: eine Form in `fest.rs` und eine Zeile in `gruene`.
- Mehr Tänzer: `BAENDER` und dazu `KREIS`, sonst wird es eng (`tests/fest.rs` verlangt 1,2 m).

## Ansichten
Stände mit `F=target/schnell/examples/festbild` (Regeln vom 27.12.): `$F b1-tag6.json 3 14.5 mai-bau.json`, ebenso 15.5 (`mai-hebt`), 17.9 (`mai-tanz`), 22.6 (`mai-abbau`), und aus `dorf1.json` 17.8 (`mai-markt`) und 21 (`mai-markt-nacht`).
```
bau      | mai-bau    | warte 260; sicht 4.6 -7 250 9 .4 .6
hebt     | mai-hebt   | warte 96; sicht 4.7 -7.2 250 8 .3 1.2
tanz     | mai-tanz   | warte 560; sicht 5.9 -10.2 250 7 .3 1.4
spiel    | mai-tanz   | warte 560; sicht 3 -13 20 24 .55
kranz    | mai-tanz   | warte 12; sicht 5.9 -10.2 20 5 .1 4.8
zeichen  | mai-tanz   | warte 12; sicht 5.9 -10.2 250 4.5 .02 3.8
tisch    | mai-tanz   | warte 12; sicht 7.1 -14.6 200 3 .45 1.2
buehne   | mai-markt  | warte 20; sicht -48 -30.6 20 8 .3 2.2
nacht    | mai-markt-nacht | warte 20; sicht -51 -28 60 14 .4 2
sturm    | mai-markt-nacht | trocken; wind 2.4 60; warte 60; sicht -54.3 -28.2 200 9 .3 3
abbau    | mai-abbau  | warte 150; sicht 4.9 -7.8 250 9 .35 1.8
```

## Bewegung
- Drei Leute tragen die Stangen heran, zwei setzen sie zusammen: am Stamm kniend, am Kranz stehend. Dann richten ihn bis zu vier mit den Händen auf. Erst wenn er steht, fallen die Bänder und kommen die Keilsteine. Beim Abbau geht alles rückwärts.
- Vier bis acht Leute warten am Band, bis alle da sind, höchstens 20 s auf die Nachzügler. Dann zwei Runden mit 0,95 m/s, Jubel, 18 s Pause. Drei bis vier Tänze je Abend. Die Bänder laufen vom Kranz in die Faust, der Kranz dreht sich mit. Kein Band zeigt der Kamera je nur seine Kante (`zeigt` in `maiband.gdshader`), sonst hinge es in zwei Stücken.
- Im Wind wehen Bänder und Wimpel, Kranz und Wipfel geben etwas nach, der Vorhang der Bühne bauscht sich nach vorn, Girlande, Birken und Blumen wiegen sich.
- Still stehen Stamm, Zunftzeichen und Bühne.

## Zusammenspiel
| | Antwort | Ansicht |
|---|---|---|
| Wetter | Regen macht alles nass, getanzt wird trotzdem | buehne |
| Wind | Bänder fliegen in Windrichtung, gehaltene hängen nur durch | sturm |
| Jahreszeit | nur am 3. und 4. Frühlingstag, gleich welches Fest (`tests/fest.rs`) | |
| Uhrzeit | Er selbst leuchtet nicht. Abends kommt Licht von Bühne, Laternen und Feuer | nacht |
| Nachbarn | Tisch, Bank, Laterne und Bühne lassen den Kreis frei, wer sonst tanzt, bleibt draußen. Auf engem Platz steht der Baum trotzdem, dann ohne Reigen | spiel |

Gemeinsames, das sich mit ändert: der Vorhang der Bühne und die Girlande in der Hand bei allen Festen, die Hände beim Aufrichten der Weihnachtstanne.

Kosten: mit und ohne Kranz, Wipfel, Bänder und Blumen je zweimal mit `passe` gemessen (2560x1664, nah 9 m und Spielhöhe 24 m, 27.12.). Die Summe der Schritte ist bis auf 1 ms von 115 gleich, die Spalte »Chip« lag nah um 11 von 122 ms höher, schwankte aber zwischen gleichen Läufen ebenso stark. Dreiecke aus der Nähe: rund 45000 (Kranz 19000, Bühnengrün 18000), keine Lampe, kein weiterer Durchgang.

## Offen
- Nachts um neun ist der Kreis auf dem Markt nur vom Bühnenlicht beleuchtet, die Gesichter der Tänzer sind dunkel (`nacht`). Vorschlag: eine Laterne an jeden Zunftarm, leuchtend gemalt statt als Lampe.
- Die Zuschauer klatschen nicht im Takt des Reigens, sie essen, reden und tanzen für sich.
- Beim Abbau verschwinden Strauß und Bühnengrün in einer Sekunde, niemand trägt sie weg.
