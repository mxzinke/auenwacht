# Belagerung und Begräbnis

## Was es ist
Ein Überfall mit Gerät und was danach kommt: Vier Mann tragen einen Baumstamm vors Tor und schwingen ihn dagegen, einer stellt eine Leiter an die Mauer und schwingt sich über die Krone. Am Morgen liegen Trümmer da, die Gefallenen kommen auf die Bahre, einer hebt das Grab aus, und auf dem Hügel wächst mit den Tagen Gras.
Umfasst: `Haltung::{Ramme, Heben, Tot, Trauern}`, `Zier::Grabkreuz`, `Geraet::{bahre, spaten}`, `Wirkung::{Ramme, Leiter, Grab, Zuschuetten, Flicken, Zerlegen}`, die Leiter der Räuber (nicht `Zutat::Leiter`). Brandpfeile gibt es nicht: Feuer legen sie mit der Fackel, die Pfeile sind gewöhnliche.

## Wo im Code
- Ramme: `regeln/src/rammzug.rs` (wer trägt, Weg, Takt), Form `ramme` in `zimmerei/src/mauer/bruch.rs`, Bild `Belagerung::zeige` in `bild/src/wehr.rs`. Clips `rammen`, `ramme_heben`, `ramme_tragen`, je einmal links und mit `_2` rechts, in `bewegung/ramme.py`.
- Leiter: `regeln/src/sturmleiter.rs` (Tabelle `KRONEN`, Aufstellen, Schwung über die Krone), Bild `steigt` in `wehr.rs`, Höhe in `leute/klettern.rs`, Clips `leiter_stellen`, `mauersprung` in `ramme.py`.
- Trümmer und liegendes Gerät: `truemmer`, `torbruch`, `hiebe` in `bruch.rs`, `regeln/src/wrack.rs` räumt auf.
- Bahre und Träger: `regeln/src/trage.rs`, `leute/bahre.rs`, Bild `leute/gefecht.rs`.
- Gräber: `regeln/src/grab.rs` (Platz, Ausheben, Zuschütten, Umbetten alter Stände), Form `zimmerei/src/grab.rs`, Bild `bild/src/grab.rs`. `Welt::geweiht` hält Häuser, Zäune, Wege und Beete fern, `am_grab` auch die Obstbäume (`landschaft/src/obst.rs`).

## Weitere Art hinzufügen
- Grabzeichen: eine Funktion in der Tabelle `ZEICHEN` in `zimmerei/src/grab.rs`. Sie wechseln nach der Reihenfolge der Gräber. Danach `graeber`.
- Gabe auf dem Hügel: ein Zweig in `grabgabe`, je Jahreszeit.
- Mauerstufe: eine Zeile in `KRONEN` (Fuß, Anlehnpunkt, Höhe der Krone über dem Gang). Danach `stellen`, `krone` und `luke`.
- Trümmer: `truemmer` und `torbruch` nehmen eine Nummer, je Nummer eine Lage.

## Ansichten
```
zug         | bel-jung-stellt | licht 11; leise 1; warte 100; sicht -26.6 28.1 220 8 18
ramme       | bel-ring-ramme  | licht 11; leise 1; warte 420; sicht -18.2 -86 290 6 14
nacht       | bel-ring-ramme  | leise 1; warte 420; sicht -18.2 -86 110 7 14
stellen     | bel-jung-stellt | licht 11; leise 1; warte 155; sicht -29 8.4 217 7 10
krone       | bel-ring-stellt | licht 11; leise 1; warte 365; sicht -8.2 -88.5 325 7 24
luke        | bel-dach-stellt | licht 11; leise 1; warte 402; sicht 29.3 -58.6 205 5 .05 4.6
tote        | bel-tote-offen  | licht 11; leise 1; warte 2; sicht 25 -14.5 30 9 35
truemmer    | bel-flickt      | licht 11; leise 1; warte 2; sicht -22.7 41 340 9 30
bahre       | bel-zwei-bahre  | licht 11; leise 1; warte 200; sicht -11.4 -83.2 20 7 34
grab        | bel-fremd-grab  | licht 11; leise 1; warte 440; sicht 6.2 -79.6 200 8 32
graben      | bel-ring-graebt | licht 12; leise 1; warte 600; sicht -16.1 -74.4 20 6 .7
graeber     | hand            | uhr 1 11 1; trocken; warte 12; sicht -12.6 -62.6 20 8 26
graeberwinter | hand          | uhr 3 11 2; trocken; warte 12; sicht -12.6 -62.6 20 8 26
gewitter    | hand            | uhr 1 11 1; gewitter; warte 12; sicht -12.6 -62.6 20 8 26
```
Stände macht `cargo run --example kampfstand -- jung|STAND.json WAS AUS.json [VORHER]`: `zug`, `ramme`, `stellt`, `leiter`, `tote`, `bahre`, `umbetten`, `grab`, `trauert`, `wrack`, `flickt`, am Tag ohne Überfall `graebt`, `grabgang`, `zuschuettet`. Die überdachte Mauer (`bel-dach-stellt`) kommt aus `mauer-b2-2.json stellt … 4`. Der Überfall spielt nachts, `licht 11` zeigt ihn bei Tageslicht.

## Bewegung
- Ramme: aufheben 0,9 s, tragen 1,15 m/s, die letzten 3,2 m gerade aufs Tor, dann ein Stoß alle 2 s ohne Pause. Der Stamm neigt sich mit dem Boden unter den vieren.
- Leiter: 3 s von der Schulter an die Mauer, der Fuß bleibt stehen, der Mann geht unter ihr nach vorn. Klettern `KLETTERT`, über die Krone 1,6 s, dann den Gang entlang und die Leiter der Wache hinab.
- Grab: 22 s graben, Grube und Haufen wachsen mit, 9 s zuschütten. Grube und Haufen biegen sich mit dem Hang (`gruben` in `bild/src/grab.rs`), sonst schaut die Wiese hindurch. Wer fertig gegraben hat, geht zur Seite. Kommt die Bahre früher, gräbt ein Dritter. Der Hügel sinkt und ergrünt in drei Schritten.
- Still stehen: Trümmer, Grabzeichen, liegendes Gerät, die Leiter an der Mauer, wenn keiner darauf ist.

## Zusammenspiel
| | Antwort | Ansicht |
|---|---|---|
| Wetter | Regen macht Stein und Erde dunkel. Schnee deckt Hügel, Kreuzdach und Feldsteine, frisch gegrabene Erde nicht | gewitter, graeberwinter |
| Wind | nur Fackel und Kleider | nacht |
| Jahreszeit | Rasen auf dem Hügel (`RASEN`) und Gabe wechseln | graeber, graeberwinter |
| Uhrzeit | Nachts trägt einer die Fackel, nie einer an Ramme oder Leiter | nacht |
| Nachbarn | Zinnenlücke, Fensterluke oder Pfahlspitzen je nach Mauer. Gräber weichen Haus, Beet, Weg, Fels und Baum, alte Stände betten beim Laden um. Die Bahre meidet andere Tote | krone, luke, bahre |

Bildrate: Alle Gräber sind ein Netz, je offene Grube kommen drei Knoten dazu, die Leiter ist einer. Nah hat ein altes Grab 2400 Dreiecke, ein frisches 330, ab 65 m unter 100, dazu das Zeichen mit 90 bis 660. Zehn Gräber vor der Kamera sind damit rund 5 % der Dreiecke im Bild. Mit `passe` nicht gemessen.

## Offen
- Tote haben offene Augen, ihr Gesicht ist gemalt. Vorschlag: geschlossene Lider als zweite Stelle im Gesichtsbild (`bewegung/oberflaeche.py`), auch für Schlafende. Ansicht `tote`.
- Im Beet liegt die Bahre halb unter den Furchen, `gefecht.rs` kennt nur `Land::y`. Vorschlag: `im_garten` hebt sie um 0,12. Ansicht `bahre`.
- An der Mauer liegt der Schnee als Wehe über einem Toten, der dicht daran liegt. Ort: Stand `bel-wrack`, −6,9 | −85,1 mit `schnee 1 1`.
- Vor einem Tor im Bach treiben die Splitter auf der Stelle. Ansicht `truemmer`.
- Fällt einer auf der Leiter, steht er sofort unten (`absprung` in `streife.rs`) und fällt dort. Vorschlag: ein Sturz mit eigenem Clip.
- Ein Stand von früher, in dem ein Räuber gerade begraben wird, zeigt keine Grube für ihn.
