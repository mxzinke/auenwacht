# Handwerkerhaus

## Was es ist
Das Haus, in dem Weber, Schneider, Schuster und Küfer zusammen sitzen. Gearbeitet wird davor: Eine am Webstuhl, zwei auf der Bank, links mit der Nadel, rechts mit dem Hammer. Unter der Markise liegt auf dem Tisch, was dabei herauskommt. Einen festen Arbeiter und eine Ware hat es nicht, es kommt, wer in der Nähe wohnt und gerade nichts zu tun hat.
Ist ein Teppich fertig, rollt ihn die Weberin zusammen und trägt ihn ins Haus. Danach hängt er an der Stange neben der Tür, und auf dem Webstuhl beginnt der nächste mit einem anderen Muster.
Eine Töpferei gibt es im Spiel nicht, nur den Krug auf dem Tisch.
Umfasst: `Art::Handwerkerhaus`, `Haltung::{Weben, Naehen, Schustern}`, `Festlast::Teppich`, `Geraet::{schiffchen, nadel, flickzeug, schusterhammer, leistenschuh, teppich}`, `Spur::{Teppich, Eimer, Garnkorb}`, `Stube`, `Kunst`, `webstueck`, `webbahn`, `webrolle`, die Zunftschere am Ausleger.

## Wo im Code
- Haus: `langhaus()` in `zimmerei/src/dorf.rs`, dort auch Markise und Tisch. Webstuhl, Garn, Teppiche und was auf dem Tisch liegt (`auslage()`): `zimmerei/src/weberei.rs`.
- Zunftschild: Zeile in `anbringen()` und Bild in `malen()`, `zimmerei/src/zunft.rs`.
- Ablauf: `regeln/src/stube.rs`. `stubentag()` schickt Leute hin, `an_der_arbeit()` läuft, während sie arbeiten, `stubenwerk()` am Ende jedes Griffs. `Stube` merkt sich, wie weit der Teppich ist (`bahnen` und `angefangen`) und wie viele schon fertig sind (`fertig`). Daraus macht `Bau::teppich()` die Nummer des Musters.
- Tuch am Stuhl: `Webstuhl` in `bild/src/gewerk.rs`, bis 70 m. Teppich an der Stange, Eimer und Garnkorb (stehen auf dem Gelände, nicht auf Höhe des Hausbodens): Zweig `Handwerkerhaus` in `bild/src/spuren.rs`.
- Bewegung: »weben«, »naehen«, »schustern« in `spiel/bewegung`.
- Dieselbe Stelle zweimal: `WEBSTUHL` und `WEBBLICK` in `stube.rs` gegen `weberei()`; die Stange für den Teppich (3,17 / 2,3 / Wand + 0,17) in `weberei()` gegen `spuren.rs`. Zusammen ändern.

## Weitere Art hinzufügen
- Noch ein Teppich: eine Zeile in `MUSTER` in `weberei.rs` (Farben, Schritt von Bahn zu Bahn, welche Bahnen Zähne haben). Er kommt von selbst an die Reihe.
- Noch ein Gewerk auf der Bank: Wert in `Kunst`, Zeile in `stubentag()`, dazu Haltung, Clip und Gerät.
- Noch ein Ding auf dem Tisch: eine Zeile in `auslage()`. Der Tisch ist 1,35 m breit, frei ist nur noch vorn in der Mitte.

## Ansichten
Den Stand »handwerkerhaus« macht `cargo run --profile schnell -p regeln --example werkstaetten -- hand.json handwerkerhaus.json Handwerkerhaus`. In »hand« steht eines als Haus 217, dort ist der Nachbar im Weg.
```
vorn      | handwerkerhaus | uhr 1 10 1; trocken; warte 12; lauf 30; bis jemand Weben 1500; lauf 8; am handwerkerhaus -.5 5 0 9 .25
webstuhl  | handwerkerhaus | uhr 1 10 1; trocken; warte 12; lauf 30; bis jemand Weben 1500; lauf 60; warte 60; am handwerkerhaus .5 6 345 2.3 .1 .6
tisch     | handwerkerhaus | uhr 1 10 1; trocken; warte 12; am handwerkerhaus -2.8 5 0 5 .25
bank      | handwerkerhaus | uhr 1 10 1; trocken; warte 12; lauf 30; tu 125 Schustern 60 -42.66 1.37 20; tu 30 Naehen 60 -43.54 1.70 20; warte 90; am handwerkerhaus -1 5.6 0 2.6 .2 -.2
sturm     | handwerkerhaus | uhr 1 10 1; trocken; wind 2.4 90; warte 60; am handwerkerhaus 1.2 5.2 5 5.2 .12 .7
winter    | handwerkerhaus | uhr 3 10 2; trocken; warte 12; lauf 200; am handwerkerhaus -.2 5.6 15 6.5 .3 1.2
hoch      | handwerkerhaus | uhr 1 10 1; trocken; warte 12; am handwerkerhaus 0 0 20 45 .7
```
Die siebte Zahl zählt hier rund einen Meter tiefer als der Boden des Hauses. Einen Teppich von Anfang bis Ende zeigen Bilder im Abstand `lauf 6; warte 4` am zweiten Tag (`lauf 180; uhr 1 8 2`).

## Bewegung
| Was | Wie | Dauer |
|---|---|---|
| Weben | Das Schiffchen geht achtmal hin und her. Unten wächst eine Bahn, ist sie fertig, rückt das Tuch hoch und die Rolle dreht mit | eine Bahn 5,5 s, das Hochrücken 0,8 s |
| Teppich | 32 Bahnen. Sichtbar sind die letzten zehn, davor das helle Vortuch | fünfmal 35 s, meist von mehreren Leuten |
| Fertig | Abnehmen, unterm Arm ins Haus. An der Stange wechselt er, während sie drinnen ist | rund 10 s |
| Nähen, Schustern | Hinsetzen, zweimal arbeiten, aufstehen | 52 und 48 s |
| Garn, Teppich, Tuchende am Tisch, Schild, Markise | schaukeln im Wind, jeder Strang für sich, der Teppich schwerer und nie durch die Wand | nach der Uhr des Windes |

Still stehen Kettfäden, Webgewichte und alles auf dem Tisch.

## Zusammenspiel
| | Antwort | Ansicht |
|---|---|---|
| Wetter | Fängt es an zu regnen oder zu schneien, packen alle ein und gehen, wer sitzt, steht erst auf. Der Teppich bleibt, wie er ist, und wird dort weitergewebt. Tisch und Waren unter der Markise bleiben trocken und schneefrei, Bank und Webstuhl nicht | winter |
| Wind | siehe Bewegung | sturm |
| Jahreszeit | Der Blumenkasten blüht und ist im Winter leer. An trockenen Wintertagen wird auch draußen gearbeitet, mit Gugel | winter |
| Uhrzeit | Nur in der Arbeitszeit, nicht am Markttag. Nachts ist das Haus dunkel, dort wohnt niemand | |
| Nachbarn | Kommt, wer im Umkreis von 48 m wohnt. Vor der Front wächst kein Obstbaum | vorn, hoch |

Aufwand: 28482 Dreiecke nah, 3199 fern (vor dem Umbau 28283 und 2913), in Millisekunden nicht gemessen. Für den Webstuhl drei kleine Netze statt zwei, sie werden nur neu gebaut, wenn eine Bahn dazukommt. Keine Lampe, kein Durchgang dazu.

Was hier geändert wurde und andere mit trifft:
- `gedeckt()` in `zimmerei/src/lib.rs`: Eine Markise hält Schnee und Regen auch dann ab, wenn vor ihr ein Blumenkasten gebaut wurde. Vorher galt sie dann als Pflanze. Trifft alle Häuser mit Markise. Runde Dinge in der Ferne zählen als Ganzes.
- `vorrat.rs`: `FASSUNG` 4, `godot/vorrat.sh` muss neu gerechnet werden.
- `Werk::haengend()` in `werk.rs`: wie `pendel()`, nur schwerer.
- `bild/src/leute/standort.rs`, `standfuss.rs`: Frauen sitzen auf jeder Bank 11 cm höher und 10 cm weiter vorn als Männer, ihre Füße bleiben am Boden. Vorher steckten Schoß und Rock im Brett. Kinder heben sich jetzt auch beim Essen auf die Bank (nicht angesehen, folgt aus derselben Zeile).
- `landschaft/src/obst.rs`: kein Obstbaum vor einem Handwerkerhaus.
- `Wirkung::dauert()` in `regeln/src/leute.rs`: Arbeit am Webstuhl und auf der Bank wird jetzt in jedem Schritt gefragt, sonst merkt niemand den Regen.

## Offen
- Teppich unterm Arm: Er ist immer rot-weiß-blau gestreift, egal welches Muster auf dem Stuhl war. Vorschlag: `Geraet::teppich` je Muster färben.
- Webstuhl: Der Litzenstab steht still, während das Schiffchen läuft. Vorschlag: im Takt der Würfe 6 cm vor und zurück, `Webstuhl` kennt den Takt.
- Teppich an der Stange: Er hängt auch nachts und im Regen draußen. Vorschlag: bei Regen hereinholen, dafür braucht jemand den Weg zur Stange.
- Blumenkasten (gehört zu `fachwerk.rs`, trifft alle Häuser): Einige Blüten schweben über den Blättern, sie haben keinen Stiel.
- Webstuhl ab 70 m: Nur Rahmen und Kette, das Tuch fehlt. In Spielhöhe (45 m) ist es da.
