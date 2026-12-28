# Wege und Pflaster

## Was es ist
Wo Leute gehen, wird aus Wiese ein Trampelpfad. Dazu gebaute Straßen aus Kies oder Pflaster mit Randsteinen, die Höfe um die Häuser und das runde Pflaster des Marktplatzes.
Umfasst: `strasse.rs`, `pfade.rs`, `boden.gdshader`, `boden_trocken.gdshader`, `boden_heiter.gdshader`, `randstein.gdshader`, `Art::Weg`, `Decke::{Kies, Pflaster}`, `Belag::{Hof, Gasse, Saum, Markt}`.

## Wo im Code
| Datei | Was |
|---|---|
| `landschaft/src/pfade.rs` | Malt aus den Tritten der Regeln die Karte `wege`: r getretenes Band, b Wald, a Fels |
| `landschaft/src/strasse.rs` | Malt die Karte `strassen` (`karte`): r Pflaster, g Kies, b Arbeitsbett, jeweils Meter bis zum Rand als `(v-.5)*5`. `randsteine` setzt Stücke in Reihen mit Lücken und keine auf den Markt, `schneide` lässt das Pflaster hinter ihnen aufhören, `schneewall` legt den gekehrten Schnee daneben, offen an Türen, Pfaden, Gärten und Brücken |
| `godot/natur/boden.gdshaderinc` | Alles Gemalte: Erde, Rinnen (`gleis`), Kies, Steine und Fugen, Pfützen (`mulde`), gekehrter Schnee (`strasse`, `rest`). `pfad` aus dem Vertex-Teil sagt, wohin der Pfad läuft und ob er schmal genug für Rinnen ist |
| `landschaft/pinsel.py pflaster` | Malt `pflaster.png` und `pflasterlage.png`: rg der Weg zur Mitte des Steins, b seine Nummer, a wie hoch er ist |
| `zimmerei/src/platz.rs` | `pflaster` und `bordstein`: Marktplatz als Ringe aus einzelnen Steinen mit einem Bord außen. `Boden` malt die Höfe |
| `godot/shader/haus.gdshader` | `getreten`: zertretener Schnee auf Flächen aus `Werk::zertreten` |
| `regeln/src/strasse.rs` | Verlauf, Kosten, Bau |

Sohlen und Furchen stehen in [spuren.md](spuren.md), Tropfen und Ringe auf den Pfützen in [regen-gewitter.md](regen-gewitter.md).

## Weitere Art hinzufügen
Neuer Straßenbelag: Zeile in `Decke` (`regeln/src/strasse.rs`), Kosten daneben, ein Kanal in `karte()` und ein Zweig bei `if (max(bau.r,…` im Shader. Alle vier Kanäle sind vergeben, es braucht also eine zweite Karte. Danach `kies`, `regen` und `schnee` ansehen. Andere Steine: nur `pinsel.py pflaster` ändern, die Kanäle müssen bleiben. Neuer Hof: Zeile in `Boden::von`.

## Ansichten
```
strasse    | strasse  | uhr 1 9.5 1; trocken; warte 12; sicht 5 -36 100 7 .5
tuer       | strasse  | uhr 1 9.5 1; trocken; warte 12; sicht 14 -60 60 8 .35
markt      | strasse  | uhr 1 9.5 1; trocken; warte 12; sicht -35 -49 30 8 .4
marktweit  | strasse  | uhr 1 9.5 1; trocken; warte 12; sicht -43 -49 30 24 .7
regen      | strasse  | uhr 1 8 1; regen; warte 40; sicht 5 -36 100 7 .5
herbst     | strasse  | uhr 2 11 1; trocken; warte 60; sicht 5 -36 100 9 .5
schnee     | strasse  | uhr 3 11 2; trocken; warte 60; sicht 5 -36 100 9 .5
anschnee   | strasse  | uhr 3 8 1; warte 12; schnee .4; sicht 14 -60 60 9 .5
schneeweit | strasse  | uhr 3 11 2; trocken; warte 60; sicht 10 -40 20 45 .8
nacht      | stadt    | uhr 1 22 1; regen; warte 40; uhr heute 22; warte 5; sicht -8 -8 20 16 .8
kies       | stadt    | uhr 1 11 1; trocken; warte 12; sicht -8 -8 20 16 .8
pfad       | b1-tag26 | uhr 1 9.5 1; trocken; warte 12; sicht 2 18 20 16 .7
pfadregen  | b1-tag26 | uhr 1 8 1; regen; warte 60; sicht 2 18 20 16 .7
pfadweit   | hand     | uhr 1 11 1; trocken; warte 12; sicht 0 -5 200 55 .8
baustelle  | wege-bau | warte 12; sicht -15 21 40 9 1.2
bruecke    | wege-bruecke | uhr 1 11 1; trocken; warte 12; sicht 31 -62 20 14 .6
```
Die zwei eigenen Stände (IN und OUT liegen in `briefe/staende/`):
`cargo run --profile schnell -p regeln --example wegbau -- hand.json wege-bau.json -24 32 -6 10 pflaster .5` und `--example bruecke -- b2-tag42.json wege-bruecke.json 4`.

## Bewegung
Der Boden selbst steht still. Pfade wachsen und verwachsen mit den Tritten, die Karte wird alle paar Sekunden weich nachgemalt. Eine Straße wächst in Baurichtung, vorn liegt das geharkte Sandbett. Pfützen füllen sich von der tiefsten Stelle her und trocknen vom Rand, auf Pflaster zuerst und zuletzt in den Fugen. Schneewälle wachsen mit der Schneehöhe.

## Zusammenspiel
| | Antwort | Ansicht |
|---|---|---|
| Wetter | Regen: Wasser in Rinnen, Fugen und Senken, ringsum Schlamm, Steine glänzen. Schnee: Straßenmitte gekehrt, weiß bleiben Ränder, Fugen und Flecken, daneben liegt ein niedriger Wall. Markt und Höfe fleckig zertreten. Dünner Schnee liegt auf Wegen zuerst in Fugen und Sand, nicht in Halmen wie auf der Wiese (`sitz`) | regen, pfadregen, schnee, anschnee |
| Wind | keine Antwort | |
| Jahreszeit | Moos in den Fugen nimmt den Ton der Wiese an. Laub liegt nur unter Bäumen, nicht auf Wegen | herbst |
| Uhrzeit | Jeder Stein ist zur Sonne hin hell und dahinter dunkel, nachts hin zum Mond. Laternen spiegeln sich in nassen Steinen | strasse, nacht |
| Nachbarn | Randsteine lassen Platz an Türen, Pfaden, Gärten, Brücken und am Markt. Am Bach enden Kies und Pflaster, die Brücke übernimmt | tuer, bruecke, kies |

Gemeinsames, das sich mit ändert: `getreten` in `haus.gdshader` gilt für jeden begangenen Boden, auch Burghof und Werkstätten. `pflaster` in `platz.rs` gehört auch zu [marktplatz.md](marktplatz.md).

Kosten (28.12., `passe`, `strasse`, 2560x1664 auf der HD P530, alter und neuer Boden abwechselnd im selben Lauf, je drei- bis viermal): der dichte Durchgang braucht im Sommer nah und aus 60 m rund 0,5 ms mehr, im Schnee aus 60 m ebenfalls 0,5 ms, von rund 110 bis 125 ms je Bild. Der ganze Boden zahlt mit, sobald im Zweig des Pflasters ein weiterer Blick in eine Karte steht: Die Höhe zur Sonne hin nachzuschlagen kostete aus 60 m 2 ms auch auf der Wiese. Deshalb nimmt der Stein seine Lichtseite aus dem Weg zu seiner Mitte.

## Offen
- Am runden Ende eines Kieswegs läuft im Schnee innen am Rand eine schwache zweite Linie mit (`wege-bruecke`, 40/-62). Der Schatten der Grasnarbe und die Rinnen im Schnee sind es nicht, beides ohne sie geprüft. Vermutung: die Radspur im Kies, sie folgt dem Abstand zum Rand (`(bau.g-.5)*5.-.62`) und damit auch dem Bogen am Ende.
- Pflaster und Randsteine stoßen hart an Gartenbeete (`strasse`, 12/-24). Vorschlag: `randsteine` zieht dort eine geschlossene Reihe.
- Auf dem Marktplatz stehen keine Pfützen, er wird nur dunkel und glänzt. Er ist gebaut und nicht gemalt. Vorschlag: `mulde` aus dem Boden in `haus.gdshader` für `zertreten`.
- Die Schneewälle fallen aus Spielhöhe kaum auf. Höher ragten sie über die Randsteine.
- Halme neben dem Pflaster richten sich nach der groben Karte `wege` und stehen deshalb einen halben Schritt vom Stein weg oder darauf (`halm.gdshader`). Vorschlag: dort auch `strassen` fragen.
- Wer kehrt, sieht man nicht: Die Straße ist im Schnee von selbst frei.
