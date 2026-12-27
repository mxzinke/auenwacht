# Fremde und Händler

## Was es ist
Wer von draußen kommt: vier Händler mit Planwagen, der Fuhrmann der Nachbarn, Pilger, Spielleute, Bader, Boten, Soldaten, Herrschaften, Meister. Jeden erkennt man an Tracht und Gepäck, jeden Planwagen an der Plane und an dem, was darunter liegt.
Umfasst: `Gast::*`, `Zier::{Haendlerwagen, Ochsenkarren}`, `Haltung::{Musizieren, Verkaufen, Ablegen}`, `Geraet::{laute, badertasche, pilgerstab, pilgertasche, fiedel, fiedelbogen}`

## Wo im Code
- Wer was trägt: `bild/src/leute/fremde.rs`, erst nach dem Namen, dann nach dem Gesicht. Tafelbild und Kleid kommen aus derselben Zeile. Die Kleider macht `bewegung/tracht.py`.
- Umhang im Regen, Gepäck am Leib: `kleidung.rs` (`reist`, `anziehen`). Stab, Fiedel, Laterne in der Hand: `haltung.rs`.
- Wagen: `zimmerei/src/zier.rs`, `wagen`, `plane`, Tabelle `PLANEN`, `LATERNENARM`.
- Am Wagen im Bild: `bild/src/karren.rs`. `auslegen` (Ware unter der Plane), `Wagenlaterne`, `Heu`. Der Ochse: `rastet` in `tiere/gespann.rs`.
- Bewegung: `fiedeln` in `bewegung/alltag.py`, `gehen_stab` in `helfen.py`, Geräte in `geraete.py`.
- Regeln: `markt.rs` (Händler), `nachbarfuhre.rs` (Fuhrmann), `vorfall/besetzung.rs` (`fremder`), `herren.rs` (`Herr::wer`), `fehde.rs`.

## Weitere Art hinzufügen
- Fremder: eine Zeile in `NAMEN` oder `GESICHTER` (`fremde.rs`) mit Kleid und Bild. Danach `reihe1` bis `reihe3` und `regen` ansehen.
- Händler: Eintrag in `Gast`, eine Zeile in `PLANEN` in derselben Reihenfolge. Danach `markt` und `wagen`.
- Den Stand mit allen in einer Reihe macht `cargo run --profile schnell -p regeln --example fremde -- hand.json fremde-reihe.json`, einen erlebten Markttag `… --example fremde -- b4-tag60.json fremde-markt.json markt TAG STUNDE` (TAG 4, 8, 12 oder 16). `fremde-winter`, `fremde-abreise` und `fremde-nacht` sind dieselben mit anderem Tag oder späterer Stunde.

## Ansichten
```
reihe1  | fremde-reihe | uhr 1 11 1; trocken; warte 20; sicht -81.5 -4 0 6.5 .1
reihe2  | fremde-reihe | uhr 1 11 1; trocken; warte 20; sicht -75 -4 0 6.5 .1
reihe3  | fremde-reihe | uhr 1 11 1; trocken; warte 20; sicht -69 -4 0 6.5 .1
ruecken | fremde-reihe | uhr 1 11 1; trocken; warte 20; sicht -77 -4 180 6.5 .1
regen   | fremde-reihe | uhr 1 8 1; regen; warte 640; sicht -78 -4 0 9 .15
markt   | fremde-markt | warte 30; sicht -31 44 0 22 .5
wagen   | fremde-markt | warte 30; sicht -31 51 60 7 .2
innen   | fremde-markt | warte 30; sicht -31 51 15 6 .45
abreise | fremde-abreise | warte 30; sicht -31 53 100 11 .25
sturm   | fremde-markt | gewitter; wind 2.2 90; warte 40; sicht -31 51 15 5 .3
winter  | fremde-winter | warte 30; sicht -31 51 60 9 .3
nacht   | fremde-nacht | warte 30; nah 822 9 60 .35
```

## Bewegung
- Der Pilger setzt den Stab bei jedem zweiten Schritt auf, das Ende bleibt am Boden stehen, solange er daran vorbeigeht. Der Spielmann streicht die Fiedel, die Laute hängt dabei auf dem Rücken.
- Die Laterne am Wagen schaukelt, solange er rollt, stärker bei mehr Fahrt. Steht er, hängt sie still.
- Steht der Ochse, bekommt er Heu vorgeworfen und frisst es herunter (5 bis 22 Uhr). Nach der Abfahrt liegt der Rest noch kurz.
- Die gerafften Vorhänge hinten wehen unter dem Band (`Werk::lose`). Die Plane selbst ist festgezurrt und steht absichtlich still.

## Zusammenspiel
| | |
|---|---|
| Wetter | Bei Regen zieht jeder Reisende seinen Umhang aus dem Bündel, einer früher, einer später (4 bis 19 s). Sie warten nicht, bis sie im Haus sind (`regen`). Schnee liegt auf der Plane wie auf jedem Tuch |
| Wind | Die Vorhänge schlagen bei Sturm nach allen Seiten (`sturm`) |
| Jahreszeit | Markt ist alle vier Tage, wer kommt, sagt `Welt::gaeste`. Im Winter ist der Kornhändler immer dabei (`winter`) |
| Uhrzeit | Im Dunkeln brennt am Wagen eine Laterne, bis der Fahrer schläft. Wer zu Fuß kommt, trägt eine in der Hand (`nacht`) |
| Nachbarn | Die Plane hat die Farbe des Standes davor. Laternenarm und Laterne hat auch der Ochsenkarren des Dorfes. Wie die Ladung im offenen Karren liegt, steht in `geraete-waren.md` |

Kosten, `passe` in 2560x1664 neben sieben anderen Spielen, je zweimal im Wechsel gegen den Stand davor, »Chip«: Markt mit drei Wagen aus 22 m vorher 169,8 und 162,4, jetzt 169,7 und 167,2 ms. Fuhrmann mit Laterne bei Nacht vorher 159,1 und 148,2, jetzt 159,8 und 143,6. Kein Unterschied über dem Rauschen. Die Laternen werfen keinen eigenen Schatten.

## Offen
- Rückfahrt: Was nach dem Laden eines Standes unter der Plane eines heimfahrenden Händlers liegt, ist geschätzt (halbe Lieferung). Die Regeln merken es sich nicht.
- Fuhrmann im Stand `hand`: Er fährt gut 300 m um das Dorf herum, weil keine Gasse breit genug ist, und ist um 21 Uhr noch auf dem Weg. Er rechnet richtig, der Weg ist nur lang.
- Graf Kuno und Frau Walburga tragen die Köpfe von Händlern und gleichen ihrem Bild auf der Tafel nicht. Vorschlag: zwei eigene Köpfe in `bewegung/tracht.py`.
- Fiedel: Man hört sie nicht, `ton.rs` hat keinen Klang für ein einzelnes Instrument.
- Umhang: Er ist von einem Bild zum nächsten da, der Griff ins Bündel fehlt.
- Abfahrt vom Markt (`fremde-abreise`): Fahren zwei Wagen zugleich los, ruckt der hintere in den ersten drei Sekunden zwei-, dreimal an. Vorschlag: in `regeln` den zweiten erst losschicken, wenn der erste eine Wagenlänge fort ist.
- Ochse vor dem Planwagen: Beim Anziehen und in Kurven rutschen die Hufe bis 14 cm, das war auch vorher so. Ort: `tiere/gespann.rs`, `ochse_ziehen`.
- Frau Walburga in alten Spielständen, in denen sie gerade zu Besuch ist, bleibt bis zur Abreise ein Mann.
