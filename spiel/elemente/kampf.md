# Kampf

## Was es ist
Zwei stehen sich gegenüber, stechen, decken, weichen zurück und bluten. Schützen spannen den Bogen, Pfeile fliegen und bleiben stecken, Verwundete hinken heim, Gefallene liegen still.
Belagerung, Ramme und Leiter gehören zu Mauer und Tor, das Begräbnis zum Friedhof, die Waffen selbst zu den Geräten.
Umfasst: `Haltung::{Schlag, Abwehr, Getroffen, Schuss, Tot}`, `Wirkung::{Pfeil, Uebung}`, `Geraet::{pfeil, bogen, schwert, schild, schild_alt, fassdeckel, keule, spiess, mistgabel}`, `Stoff::{Blut, Tropfblut}`, `schweif.gdshader`, `sehne.gdshader`, `duell.rs`, `gefecht.rs`, `pfeile.rs`, `sehne.rs`.

## Wo im Code
- Regeln: `regeln/src/kampf.rs` (wer gegen wen, Hiebe, `schiessen`, `pfeil_steckt`, `kampfplatz` hält Paare aus Büschen heraus), `truppe.rs` (verwundet, Beute, Strohmann), `leute/bahre.rs::fall` (wo ein Gefallener liegt, daran hält sich alles andere).
- Wie die zwei zueinander stehen: `bild/src/leute/duell.rs`. Abstand, Ausfall, Zurückweichen, Kreisen, Finte. `Versatz::stelle` fängt Sprünge ab, wenn ein Hieb abbricht, `faellt()` bringt den Fallenden an seinen Platz, solange er fällt.
- Welche Bewegung zu welcher Zeit: `bild/src/leute/gefecht.rs`, welche Waffe in welcher Hand: `leute/haltung.rs`.
- Pfeile: `bild/src/pfeile.rs`. Flug, Streif, Boden, Leib, herausgezogen. Sehne: `sehne.rs`, der Pfeil auf der Sehne zieht sie.
- Blut: Spritzer und Tropfspur in `wirkung.rs`, Lachen in `fleck.rs`, Flecken auf dem Tuch in `leute.rs` (`Blutig`) und am Ende von `kleid.gdshader`.
- Waffen am Boden: `raubzeug.rs::faellt`. Geldbeutel: `truppe.rs` im Bild, Platz aus `hinterlaesst`.
- Klang: `spiel/ablauf.rs::schlaege` nennt den Schlag, `ton.rs` und `wirkung.rs` antworten.

## Weitere Art hinzufügen
- Waffe eines Räubers: ein Wort in `raubzeug.rs::traegt_waffe` und das Gerät in `bewegung/geraete.py`. Danach `nah` und `tot` ansehen: sie muss den Gegner erreichen und neben ihm liegen.
- Etwas, worauf ein Pfeil anders klingt: ein Zweig in `schlaege`, je eine Zeile in `ton.rs` und `wirkung.rs`.
- Flüssigkeit am Boden: eine Zeile in `STOFFE` in `fleck.rs`.
- Alles, was blutet, fragt den Schalter »Blut«. `live 'blut 0'` stellt ihn um.

## Ansichten
```
nah       | duelle2 | trocken; leise 1; warte 192; sicht -75.2 -3.6 0 3.6 .22; warte 2
spielhoehe | duelle2 | trocken; leise 1; warte 192; sicht -72 -6 0 40 .8; warte 2
bogen     | duelle2 | trocken; leise 1; warte 100; wer 35; sicht -78.5 2.7 60 4 .2; warte 2
tot       | duelle3 | trocken; leise 1; warte 480; sicht -75.2 -3.6 0 5 .8; warte 2
hang      | duelle-hang | trocken; leise 1; warte 465; sicht -34.5 85.3 0 5 .7; warte 2
verwundet | duelle-wund | trocken; leise 1; warte 290; zeichne 1; sicht -63.2 -11 20 6 .5; warte 45
nacht     | duelle3 | uhr 2 23.5 0; leise 1; warte 200; sicht -75.2 -3.6 0 6 .4; warte 2
schnee    | duelle3 | schneefall; leise 1; warte 200; sicht -75.2 -3.6 0 6 .5; warte 2
regen     | duelle3 | regen; leise 1; warte 200; sicht -75.2 -3.6 0 6 .5; warte 2
```
Die Stände macht `duelle` in `regeln/examples` aus `hand`, es nennt auch, was jedes Paar wann tut:
```
cargo run --profile schnell -p regeln --example duelle -- hand.json duelle2.json 2 5 -70 -4
… duelle3.json 3 5 -70 -4 | … duelle-hang.json 1 3 -35 85 | … duelle-wund.json 1 5 -70 -4 .45
```
Als Reihe: `stand duelle2; warte 190; sicht …; zeichne 1; zusehen 2.4 0.1 BILD`. Ohne `zeichne 1` steht das Blut in der Luft.

## Bewegung
- Ein Hieb dauert 1,5 s, nach 0,6 s sitzt er. Dazwischen lauern beide, kreisen, täuschen an. Gestochen wird mit einem Schritt nach vorn, der andere deckt, weicht oder wankt.
- Der Bogen: Die Sehne geht mit dem Pfeil zurück, schnellt vor und zittert nach. Der Pfeil fliegt im Bogen, wackelt im Holz kurz nach und geht mit der Brust mit, in der er steckt.
- Wer fällt, ist nach 0,85 s an seinem Platz und schließt die Augen. Danach rutscht nichts mehr. Waffe und Schild fallen daneben und hüpfen einmal.
- Räuber behalten den Pfeil. Eigene ziehen ihn drei Sekunden nach dem Kampf heraus, er liegt dann vor ihnen. Pfeile bleiben vier Minuten, höchstens 96.
- Der Fleck auf dem Tuch geht nach dem Kampf langsam weg, im Regen schneller.
- Still steht mit Absicht der Bogen selbst: Nur die Sehne biegt sich, die Wurfarme nicht.

## Zusammenspiel
| | Antwort | Ansicht |
|---|---|---|
| Wetter | Regen wäscht Lachen und Kittel aus. Auf nassem Boden staubt es nicht. Ein Pfeil im Wasser geht mit einem Spritzer unter | regen, schnee |
| Wind | nichts. Pfeile treffen, wie die Regeln es sagen | |
| Jahreszeit | Auf Schnee ist das Blut heller und wird zugeschneit, die Schritte der Kämpfer drücken sich ein | schnee |
| Uhrzeit | Nachts trägt ein Teil der Bande Fackeln, in ihrem Schein sieht man den Kampf. Blut leuchtet nicht | nacht |
| Nachbarn | Kein Paar steht in einem Busch oder Baum, kein Kopf fällt in einen. Am Hang liegen Leib, Schild und Spieß schräg wie die Wiese | hang |

Aufwand: im Rauschen. Fünf Paare aus 12 m in 2560x1664, angehalten, dreimal gemessen: Summe 110 bis 112 ms gegen 107 bis 112 davor, Chip im Mittel 125 gegen 123 bei 6 bis 9 ms Streuung. Aus 40 m 159 bis 161 gegen 159. Alle Pfeile sind ein Knoten statt 24, Sehnen gibt es nur bis 45 m, Flecken auf dem Tuch rechnet der Shader nur bei denen, die bluten. Keine Lampe, kein Schatten dazu.
Mitbetroffen: `kleid.gdshader` schließt jetzt allen Liegenden die Augen, also auch Schläfern und Kranken (Körper und Gesichter). Der Spritzer im Wasser klingt auch, wenn ein Fisch springt.

## Offen
- Fällt der Gegner, tauscht ein Schütze Schwert und Schild in einem Zehntel gegen den Bogen und spannt schon, während der andere noch stürzt (`duelle2`, erstes Paar nach 11,6 s). Vorschlag: `welt.schuetze` erst eine halbe Sekunde nach dem Kampf gelten lassen und das Schwert einstecken.
- Steckt der Pfeil vorn in der Brust, ragt er beim Decken durch den eigenen Schild. Vorschlag: im Kampf bricht er kurz über dem Leib ab.
- Alle fallen nach hinten. Nach vorn hieße: neue Bewegung, und die Träger der Bahre müssten ihn umdrehen.
- Die Wurfarme des Bogens biegen sich nicht. Vorschlag: zwei Formen oder ein Bogen im Shader wie bei der Sehne.
- Verwundete rennen so schnell heim wie Gesunde, das Hinken sieht man kaum. Langsamer wäre eine Regel und damit Spielgewicht.
- Kommt einer aus dem Lauf in ein Paar, rückt er im Bild bis zu 0,27 m in einem Dreißigstel, `zusehen` meldet es ein- bis zweimal je Minute (`duelle2` nach 22 s bei [-66,-4]). In der Reihe sieht man es nicht.
