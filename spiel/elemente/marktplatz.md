# Marktplatz

## Was es ist
Ein runder gepflasterter Platz mit Ziehbrunnen, Linde, Waage, Heiligensäule, Glocke, Fähnchen und Bänken. An Markttagen schlagen eigene Leute und fremde Händler darauf Stände mit gestreifter Plane auf, abends packen sie ein. Dazu das große Marktkreuz, das man für sich baut.
Umfasst: `Art::{Marktplatz, Marktkreuz}`, `Zier::{Marktglocke, Marktfaehnchen, Marktstand, Standlaterne, Blumenzuber, Asternzuber, Tannenzuber}`, `Was::Stand`, `Auslage::*`

## Wo im Code
- Platz: `markt()` in `zimmerei/src/platz.rs`, daraus `pflaster`, `rinne`, `waage`, `linde`, `ruhebank`, die Säule `marktkreuz`. Das gebaute Marktkreuz: `marktkreuz` in `vorhaben.rs`. Beide stehen auf `platz::stufe` (Achteck aus Blöcken um einen Kern).
- Stand: `stand()` in `zimmerei/src/markt.rs`, die Plane `markise` in `dorf.rs`. Tuch, das sich bauscht und aufrollt, malt `Werk::gespannt`. Marke 880 im Mesh, 440 bis 442 im Shader, weil der die Hälfte liest.
- Glocke: `glocke` in `fest.rs`. Zuber: `zuber`, Orte in `zuberplaetze` (am Marktkreuz auf dem Boden, keine Stufe ist breit genug). Standlaterne: `zier.rs`.
- Shader: Zweig `plane` in `godot/shader/haus.gdshader`. Hängendes ist 1900 bis 1950.
- Hinstellen: `soll()` in `bild/src/aufbau.rs` (Stand, Laterne, Zuber, Glocke). Tropfen von der Plane: `traufen()` dort und `tropfe` in `wirkung.rs`.
- Regeln: `regeln/src/markt.rs`. `stand_auf`, `stand_nieder`, `STANDBAU`, `haendler_plan`, `standort`. Der Bock sperrt das Wegenetz in `gestelle_pruefen` (`wunsch.rs`), das Feld des Verkäufers hält `waende_haeuser` (`bauen/setzen.rs`) frei.

## Weitere Art hinzufügen
Neue Ware auf der Theke: ein Zweig in `stand()` nach `sorte` und die Zeile in `soll()`, die Ware und Farbe wählt. Danach `parade` ansehen. Neue Bepflanzung: `Kuebel` in `platz.rs`, eine `Zier` dazu und die Jahreszeit in `aufbau.rs`, danach `herbst`.

## Ansichten
`marktparade` hat alle zehn Theken in zwei Reihen auf der Wiese. Wie sie entsteht, steht in `briefe/staende/LIES.md`. `kirche-fertig` hat ein Marktkreuz.
```
stand      | hand          | uhr 1 11 1; trocken; warte 120; sicht -35.8 36.7 150 6 .25 1.2
platz      | hand          | uhr 1 11 1; trocken; warte 120; sicht -30.8 39.6 60 16 .5 1
spiel      | hand          | uhr 1 11 1; trocken; warte 120; sicht -30.8 39.6 20 40 .8
parade     | marktparade   | warte 30; sicht -70 0 0 13 .25 1.2
aufbau     | fremde-an     | bis Klopfen @ -35.8 42.5 2.5; warte 285; sicht -35.8 42.5 40 6.5 .35 1.2
sturm      | hand          | gewitter; wind 2.4 60; warte 120; sicht -35.8 36.7 150 5.5 .25 1.3
schnee     | hand          | schneefall; warte 90; sicht -30.8 39.6 60 16 .5 1
herbst     | hand          | uhr 2 11 1; trocken; warte 60; sicht -40.1 38.35 176 5 .5 .4
laterne    | fremde-winter | warte 90; sicht -30.8 39.6 200 15 .4 1
kreuz      | kirche-fertig | uhr 1 11 1; trocken; warte 90; sicht -32.9 -31.3 20 7 .4 1.6
```

## Bewegung
- Aufbau 13,5 Sekunden: erst schlägt einer die Pfosten ein, dann streckt er sich und die Plane rollt von der hohen Stange nach vorn ab, dann legt er aus. Einpacken 9,6 Sekunden in umgekehrter Folge, bei Eigenen und Fremden gleich.
- Die Plane hebt und senkt sich im Wind, am stärksten in der Mitte. An den Stangen liegt sie fest. Vordere Zacken flattern.
- Glocke, Klöppel, Seil und Waagschalen schwingen im Sturm. Fähnchen und Marktkreuz wehen immer.
- Bretter, Ware und Preisschild stehen still.

## Zusammenspiel
| | Antwort | Ansicht |
|---|---|---|
| Wetter | Nasse Plane wird dunkler und tropft an der Vorderkante. Schnee liegt auf Plane, Stufen und in den Fugen, unter der Plane nicht | sturm, schnee |
| Wind | Plane, Zacken, Glocke, Schalen, Fahnen | sturm |
| Jahreszeit | Im Zuber Tulpen, im Herbst Astern, im Winter eine kleine Tanne, vom Schnee bedeckt bis auf die Spitzen der Zweige. Zu Weihnachten Girlanden (Blatt `fest-winter`), im Herbst Garben auf der Korntheke | herbst, schnee |
| Uhrzeit | Ab halb vier hängt an jedem offenen Stand eine Laterne, sie brennt ab der Dämmerung | laterne |
| Nachbarn | Verkäufer steht unter der Plane hinter der Theke, auch wenn sein eigener Bock das Feld sperrt (Test `wer_seinen_stand_aufbaut_bleibt_dahinter`). Ochse und Wagen dahinter | aufbau, stand |

Gemeinsames, das sich mit ändert: die Plane am Handwerkerhaus und am `Zier::Marktstand` (`markise`), das Holz- und Metallbild an allem, was hängt (`haus.gdshader`), Zuber an den Straßen, Traufen der Häuser (`tropfe`).
Bildrate: `passe` auf dem Markt in »hand«, 2560x1664, Shader vorher und nachher je zweimal: Chip 158 und 161 ms gegen 151 und 158 ms, also kein Unterschied.

## Offen
- Beim Auf- und Abbau erscheinen Pfosten und Bretter nacheinander von selbst, während der Verkäufer daneben hämmert. Vorschlag: Teile vom Wagen holen und einzeln setzen, wie beim Fest.
- Die Marktglocke läutet nie. Vorschlag: um neun und um fünf zieht einer am Seil.
- Die Ware auf der Theke wird nicht weniger, wenn verkauft ist. Vorschlag: `Stand` nach Vorrat in drei Stufen.
- Kinder und Vorbeigehende dürfen dicht an der Seitenstange vorbei und durch den Rücken des Standes. Das Wegenetz kennt nur den Bock.
- Tropfen an der Plane sind nur in Standbildern geprüft, dort stehen Teilchen still.
