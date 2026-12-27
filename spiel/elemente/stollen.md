# Stollen

## Was es ist
Ein gezimmertes Mundloch im Fels mit Schienen ins Dunkle, einer Lore, einem Haspelrad über dem Schacht daneben und einem Haufen Erz oder Kohle davor.
Umfasst: `Art::Stollen`. Das Brechen und das Haspeln gehören zum Steinbruch. Schlacke gibt es nicht, niemand verhüttet Erz.

## Wo im Code
- Form: `zimmerei/src/stollen.rs`. Was fest steht: `portal()`, `gang()`, `gleis()`, `haspel()`. Was sich bewegt oder vergeht, ist ein eigenes Stück: `lore()`, `radsatz()`, `ladung()`, `erz()`, `schachtrad()`, `gehaenge()`, `grubenlicht()`. Der Fels ist `berg()` in `gewerbe.rs`, das Zeichen `schlaegel_und_eisen()` in `haus.rs`, beides auch vom Steinbruch benutzt.
- Bewegung der Dinge: `bild/src/grube.rs`. `fahre()` hält die Lore vor dem, der schiebt, `haspele()` führt Seil, Korb und Rad.
- Leute: `schicht()` in `regeln/src/werk.rs` ist die ganze Runde beider Hauer, Griff für Griff, `aus_dem_berg()` der Weg hinaus zwischen Lore und Haufen, wenn einer mittendrin gerufen wird (Probe `aus_dem_berg_nur_durchs_mundloch`). Die Haltung beim Schieben wählt `bild/src/leute/haltung.rs`, den Korb in den Händen `handgriffe.rs`, den Korb am Boden `gewerk.rs`.
- Dieselbe Stelle zweimal: `LORE`, `LORENWEG`, `SCHACHT`, `SCHACHTKORB`, `HALDE` in `werk.rs` gegen `SCHUB`, `NABE`, `SCHACHT` und den Haufen in `erz()`. Zusammen ändern, `bild/tests/werk.rs` prüft Haufen und Vorrat.

## Weitere Art hinzufügen
Ein anderes Erz: eine Zeile in `erzart()` (drei Farben der Brocken, eine der Ader), sie gilt für Haufen, Ader im Gang und Ladung. Dazu ein Name in den Listen von `Formen` in `grube.rs`. Danach `eisen` und `kohle` ansehen, in der Sonne und im Schatten.

## Ansichten
```
eisen    | stollen | neu; ohne; uhr 1 10 1; trocken; warte 12; am 810 0 1.6 25 11 .42
kohle    | strasse | neu; ohne; uhr 1 13 1; trocken; warte 12; am 843 0 1 -60 8 .3
schieben | stollen-lore | neu; ohne; warte 4; am 810 0 1 30 9 .4
licht    | stollen-drin | neu; ohne; warte 2; am 810 0 -.2 12 7 .15 1.3
haspeln  | stollen-haspel | neu; ohne; warte 1; bis 793 Haspeln 60; warte 2; am 810 1.6 1.4 20 7 .4
nacht    | stollen-drin | neu; ohne; uhr 1 23.5 1; warte 2; am 810 0 0 5 9 .22 1.4
regen    | stollen-haspel | neu; ohne; regen; warte 3; am 810 0 .5 5 5 .3 .8
winter   | stollen | neu; ohne; uhr 3 11 2; trocken; warte 12; am 810 1.4 .7 40 7 .6
leer     | b4-tag60 | neu; ohne; warte 6; am 978 0 1 25 11 .42
spiel    | stollen | neu; ohne; uhr 1 10 1; trocken; warte 12; am 810 1 .5 25 40 .5
```
Eine Reihe statt eines Bildes: hinter `am …` noch `zusehen 10 .5 PFAD`.
Die Stände, aus `spiel/`, mit S für den Ordner der Stände:
```
cargo run --profile schnell -p regeln --example werkstaetten -- S/hand.json S/stollen.json Stollen
cargo run --profile schnell -p regeln --example stollenlauf -- S/stollen.json 810 293 S/stollen-lore.json
```
Ebenso `stollen-drin` nach 320 s und `stollen-haspel` nach 434 s. Der Stollen ist 810 mit Hannes 792 und Luitgard 793. `stollenlauf` sagt auch, wer wann was tut und wie viel gefördert ist.

## Bewegung
- Der erste schiebt die leere Lore ins Dunkle und bringt sie voll zurück, die Räder drehen sich nach dem Weg. Er nimmt einen Korb heraus, stellt ihn neben den Haufen und bricht das Erz.
- Der zweite geht neben der Lore hinein. Kommt er heraus, dreht er mit zwei Umdrehungen des Rades seinen Korb aus dem Schacht. Das Seil läuft wieder ab, wenn er unten ist.
- Beide gehen bis hinter die letzte Zimmerung und verschwinden erst dort. Solange einer drin ist, brennt das Grubenlicht.
- Der Korb am Seil pendelt im Wind. Ohne Leute steht alles still, das Rad auch.

## Zusammenspiel
| | Antwort | Ansicht |
|---|---|---|
| Wetter | Schnee liegt auf Dach, Fels, Schwellen und Haufen, nicht auf Lore, Ladung, Rad und nicht im Schacht. Im Regen werden Holz und Fels dunkler, im Gang fällt und spritzt nichts: `hochbauten()` in `haeuser.rs` kennt sein Dach | winter, regen |
| Wind | Der Korb am Seil pendelt. Laterne, Schild und Rad stehen fest | haspeln mit `wind 2.2 90` |
| Jahreszeit | Außer dem Schnee keine, gegraben wird das ganze Jahr | winter |
| Uhrzeit | Abends brennt die Laterne am Pfosten. Das Grubenlicht richtet sich nach den Leuten, nicht nach der Stunde | nacht |
| Nachbarn | Vorrat steht links vom Gleis, der Haufen rechts. Wer hinter dem Berg vorbeigeht, geht um ihn herum. Ist die Ader leer, sind Haufen und Ladung fort | eisen, leer |

Kosten in Dreiecken, nah und fern: 8 300 und 1 450, davon die Hälfte bewegte Stücke, dazu 17 Knoten und ein Licht ohne Schatten, das nur brennt, solange jemand drin ist.
Gemessen mit `passe` in 2560x1664 gegen den Stand davor, Stand `stollen`, je zweimal im Wechsel, Spalte Chip, vorher | jetzt: nah 111 und 115 | 113 und 121, aus 38 m 160 und 165 | 157 und 159, nachts nah 119 und 122 | 115 und 119 ms. Der Unterschied liegt in der Streuung.
Über 60 Saaten wächst ein Dorf bis Tag 20 gleich schnell, mit 131 statt 130 Häusern und 67 statt 66 Leuten. Ertrag über vier Tage in vier Ständen, alte gegen neue Regeln: zusammen 64 und 65 Körbe. Die Wege gehen vom Graben ab.

Was auch andere betrifft: `netz_trocken()` in `formen.rs` hält Schnee und Regen von allem ab, was ständig bewegt wird. Eine Arbeitspause (`arbeitspause()` in `not.rs`) liegt jetzt vor dem Weg in den Berg und nicht darin. `berg()` nimmt für obenauf liegende Felsköpfe von weitem eine Lage statt zwei, auch im Steinbruch.

## Offen
- Auf dem Haufen liegt Schnee, auch während er zerschlagen wird. Vorschlag: `erz` als `netz_trocken`, solange einer davor steht.
- Der Korb in den Händen (`erzkorb`) sieht für Eisen und Kohle gleich aus. Vorschlag: ein zweites Gerät in `bewegung/`.
- Die Ladung sinkt auf einen Rest, sobald der Korb herausgehoben ist, statt nach und nach.
- Die Wege im Berg und am Schacht sind gerade Strecken (`Tun::Gang`). Steht dort gerade ein Träger, geht der Hauer durch ihn hindurch.
- Lore, Rad und Haufen erscheinen erst mit dem fertigen Haus, die Zimmerleute bauen sie nicht.
- Im alten Teststand `dorf2` läuft ein Bach durch den Hof von 729. Er stammt aus der Zeit vor den neuen Bachläufen, heute lässt `pruefen.rs` dort keinen Stollen zu.
