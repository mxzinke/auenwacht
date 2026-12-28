# Baustelle

## Was es ist
Alles, was zwischen Schnur und fertigem Haus zu sehen ist, und der Weg zurück: Graben, Gerüst, Bauleute, Haufen mit Holz und Stein, Schutt beim Abriss, das Loch im verbrannten Dach.
Umfasst: `Zier::{Geruest, Torgeruest, Turmgeruest, Kran, Bretterstapel, Kalkgrube, Sandhaufen, Steinstapel}`, `Was::{Grube, Schutt}`, `Wirkung::{Bauen, Abtragen, Ausbessern}`, `Haltung::{Haemmern, Graben, Pflastern, Steigen, Decken, Absteigen}`. Die Form jedes Hauses und die Reihenfolge seiner Hölzer stehen im Blatt des Hauses, Breschen in der Stadtmauer in [mauer-eckturm.md](mauer-eckturm.md), die Flammen in [feuer-rauch.md](feuer-rauch.md).

## Wo im Code
- Formen: `zimmerei/src/baustelle.rs`: `geruest`, `grube`, `schutt`, `brandloch`, `flicken`, `kran`, `bretter`, `kalk`, `sand`, `steine`. Pflöcke und Schnur: `schnur` in `zimmerei/src/lib.rs`. Welches Haus einen Graben bekommt, sagt `abgesteckt` dort.
- Wo ein Gerüst steht, wie hoch seine Bohlen liegen und wo die Leiter ist: `regeln/src/bauen/geruest.rs`. Das Bild fragt dort, also passen Leiter, Bohlen und Mensch zusammen. Die Höhen `LAGEN` stehen zweimal, dort und in `baustelle.rs`.
- Aufgestellt wird alles in `soll()` in `bild/src/aufbau.rs`, Stück für Stück bis `bis`, und ebenso wieder abgetragen. Graben und Schutt folgen dem Hang (`stelle()`), sonst liegt nichts davon schief.
- Wer was tut: `baue()` in `regeln/src/leute/arbeit.rs`, wie schnell es geht: `Wirkung::Bauen` und `Abtragen` in `leute/wirkung.rs`. Klettern: `aufstieg()` und `aufs_geruest()` in `bild/src/leute/klettern.rs`, dieselben für die Kirche.
- Haufen neben der Tür: `bild/src/haeuser/waren.rs`. Loch und Bretter im Dach: `lege()` in `bild/src/brand.rs`. Staub und Splitter beim Abriss: »abbruch« in `wirkung.rs` und `ton.rs`.
- Wie weit ein Haus steht, sagt `Bau.fortschritt`. `haus.gdshader` zeigt nur, was bis dahin gebaut ist, und bis 0,55 regnet und schneit es hinein (`frei`), das gilt für jedes Haus und jeden Aufbau. Was an der Kirche aus einem früheren Abschnitt schon fertig ist (`kirche::FERTIG`), behält sein Dach: Unter der Bauhütte bleibt es trocken.

## Weitere Art hinzufügen
- Gerüst an einem weiteren Haus: eine Zeile in `GERUESTE` (Art, Abstand der Mitte vom Haus, schmal und hoch ja oder nein). Kleiner als 1,2 m hinter der weitesten Auskragung schneiden die Stangen Balken. Danach die Ansicht `geruest` mit diesem Haus.
- Etwas, das nur auf der Baustelle liegt: ein Name in `Zier` mit Maß und Form, eine Zeile `her(…)` in `soll()`.
- Graben: die Art in `abgesteckt`.

## Ansichten
```
graben     | wohnhaus | uhr 1 9 1; trocken; warte 12; rohbau 815 .05 leer; warte 500; am 815 0 0 35 15 .65
geruest    | wohnhaus | uhr 1 10 1; trocken; warte 12; rohbau 815 .4 leer; warte 500; am 815 0 -4 140 9 .35 2.5
turm       | hand | uhr 1 10 1; trocken; warte 12; rohbau wachturm .55 leer; warte 600; am 425 0 0 90 16 .3 5
abriss     | wohnhaus | uhr 1 9 1; trocken; warte 12; rohbau 815 .4 weg; warte 500; am 815 0 0 35 15 .65
schuttberg | wohnhaus | uhr 1 9 1; trocken; warte 12; rohbau 815 .07 weg; warte 500; am 815 0 0 35 15 .65
loch       | hand | uhr 1 9 1; trocken; warte 12; brand 3 0 .8; warte 60; am 3 0 0 240 9 .8 5
geflickt   | hand | uhr 1 9 1; trocken; warte 12; brand 3 0 .8; warte 60; brand 3 0 .35; warte 60; am 3 0 0 240 9 .8 5
schnee     | wohnhaus | uhr 1 11 1; schneefall; warte 12; rohbau 815 .4 leer; warte 500; am 815 0 -4 140 14 .5 2
nacht      | wohnhaus | uhr 1 23 1; trocken; warte 12; rohbau 815 .4 leer; warte 500; am 815 0 -4 140 14 .5 2
```
`rohbau HAUS ANTEIL [weg|leer]` baut ein Haus so weit und legt den Rest davor, dann kommen die Leute von selbst. `weg` reißt es ab, `leer` legt nichts hin, dann bleibt es, wie es ist. Mit `weg` springt nur das Haus, sein Hof steht noch: Im Spiel räumen ihn die Leute zuerst.
Arbeiten sehen: `rohbau 815 .3; warte 900; bis jemand Steigen 900; beobachte Steigen 12 .75 7 .3 /x/st 60`. Den Stand `wohnhaus` macht der Befehl in [wohnhaus.md](wohnhaus.md).

## Bewegung
- Bis 0,085 wird gegraben, dann liegen die Grundsteine. Der Graben wächst an der Schnur entlang, die Erde liegt innen.
- Das Gerüst wächst in 14 s, Stange, Riegel, Bohlen, Leiter, Geschoss nach Geschoss. Am Turm kommt je ein Geschoss dazu, sobald die Mauer so hoch ist.
- Jeder zweite steigt hinauf, wenn oben Platz ist, arbeitet 30 bis 38 s und steigt wieder ab. Er schafft dort das 1,4-Fache, damit der Weg auf der Leiter nichts kostet. Das Gerüst bleibt stehen, solange einer oben ist oder hinauf will. Danach macht es dem Dachdecker Platz, wo dessen Leiter hinter dem Haus steht.
- Eimer und Seil am Ausleger schwingen im Wind. Stangen und Bohlen stehen absichtlich still.
- Abriss: mit der Spitzhacke gegen die Wand, Putz und Staub rieseln von oben. Unter 0,085 wird geschaufelt, dann schrumpft auch der Schutt. Der Berg wächst in vier Lagen (`LAGEN` in `schutt`), jede bringt ihre eigenen Steine und Bretter mit und begräbt die alten.
- Im Dach wächst das Loch mit dem Schaden. Beim Flicken liegt je Brett aus den Regeln ein gutes Viertel der neuen Bretter darüber, von der Traufe zum First.

## Zusammenspiel
| | Antwort | Ansicht |
|---|---|---|
| Wetter | Auf Boden, Balken, oberen Bohlen, Erde und Schutt liegt Schnee, unter der oberen Lage nicht. Regen macht alles dunkler, um die Baustelle stehen Pfützen. Ins Loch im Dach fällt der Schnee hinein | schnee |
| Wind | nur Eimer und Seil | geruest |
| Jahreszeit | keine eigene, gebaut wird das ganze Jahr | schnee |
| Uhrzeit | nachts ruht die Arbeit, kein Licht am Gerüst | nacht |
| Garten | Die Wiese ist vom ersten Spatenstich bis zum letzten Stein so kurz getreten wie am fertigen Haus (`haeuser` in `landschaft/src/boden.rs`). Obstbaum und Birke bleiben stehen, wenn das Haus geht, und weichen nur, wo etwas gebaut wird (`landschaft/src/obst.rs`) | abriss |
| Nachbarn | Kein Gerüst, wo ein Haus dahinter keinen Platz lässt. Der Haufen liegt neben der Tür, vor einem Eckturm einen Meter weiter draußen, und niemand arbeitet darin | geruest |

## Offen
- Das verbrannte Dach wird vom Boden aus geflickt. Einen Platz auf der Leiter gibt es nur für den Dachdecker beim Bau (`Bau.dach`). Vorschlag: `Wirkung::Ausbessern` geht denselben Weg wie `Wirkung::Decken`.
- Ein Loch gibt es nur, wo ein ebenes Stück Dach groß genug ist. Kegel, Strohdach und kleine Gauben werden nur schwarz.
- Am Gerüst der Burg, der Mauer und des Tors klettert niemand, dort wird vom Boden aus gebaut (`geruest_ruft` lässt `wehr` aus).
- An einer Mauerecke stehen zwei Gerüste durcheinander, wenn beide Stücke zugleich gebaut werden.
- In einem engen Dorf haben viele Häuser hinten keine 3 m Platz. Dort gibt es kein Gerüst, und alle arbeiten vom Boden.
- Muss ein Obstbaum einem neuen Haus weichen, kippt er von selbst um, ohne dass jemand ihn fällt, und der Stamm der Birke bricht dabei in schwebende Stücke. Das gehört zum Fall der Bäume (`landschaft/src/wald.rs`).
- Ist das abgerissene Haus ganz fort, wächst die Wiese dort in einem Bild auf volle Höhe. Vorschlag: die Karte `garten` in `boden.rs` über einige Sekunden überblenden.
- Nach jeder Änderung an `haus.gdshader` müssen die vorgebackenen Shader neu gebacken werden, sonst lädt das Spiel beim ersten Mal nach.
