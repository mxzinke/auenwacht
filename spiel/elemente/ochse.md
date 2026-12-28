# Ochse, Bulle, Kalb und Gespann

## Was es ist
Rinder mit breiter Stirn, tiefer Backe, stumpfem Maul und geschwungenen Hörnern: der Ochse im Stall und vor dem Wagen, der Zuchtbulle mit Ring in der Nase und seine Kälber auf der Weide, dazu Joch, Zugseile und der Pflug am Bauernhof. Eine Kuh gibt es als eigenes Tier nicht.
Umfasst: `Sorte::Ochse`, `Fuhre::Ochse`, `Haltung::Schirren`, `Geraet::joch`, `Spur::Pflug`. Von `Zier::{Ochsenkarren, Haendlerwagen}` nur die Deichsel, von `fell.gdshader` nur `scheck`.

## Wo im Code
- Körper: `ochse_leib(wer)` in `bewegung/tierwesen.py`, eines für Ochse, Stier und Kalb, Maße in der Tabelle `RINDER`. Fell: Klasse `Ochse` ebenda, Bogen `rind.png` und `rind_n.png`. Alpha sagt, in welcher Reihenfolge das Fell weiß wird.
- Farben: `RINDER_FELL` und `scheck()` in `bild/src/tiere/sorte.rs`, Schwelle `scheck` in `godot/shader/fell.gdshader`. So hat jedes Tier eigene Flecken aus einem Bild.
- Clips: `ochse_*` in `bewegung/tiere.py` (stehen, gehen, ziehen, grasen, fressen, liegen). Danach muss die Zeile in `bewegung/PRUEFUNG.md` stimmen.
- Im Stall: `bild/src/tiere/wesen.rs`, Fressen `am_haus()` in `futter.rs`. Vor dem Wagen: `gespann.rs`. Bulle und Kälber: `vieh.rs`.
- Regeln: `regeln/src/gespann.rs` (an- und ausspannen), `wendet()` und `zug()` in `platz.rs` (wo Ochse und Wagen fahren), `bulle.rs` (Weide, Ausflug, Kälber).
- Joch: Gerät `joch`, Lage `JOCH` in `gespann.rs`, abgestellt `JOCH` in `bild/src/karren.rs`. Zugseile: Gruppe `joch_NUMMER` in `godot/leute/seil.gd`. Deichsel mit Waage: `wagen()` in `zimmerei/src/zier.rs`.
- Auf dem Markt nimmt jeder Huf aus der Nähe die Höhe des sichtbaren Steinrings mit (`Tier::tritt`, `markttritt` in `zimmerei/src/platz.rs`).
- Pflug: `zimmerei/src/spuren.rs`, Platz in `bild/src/spuren.rs`.

## Weitere Art hinzufügen
Neue Fellfarbe: eine Zeile in `RINDER_FELL`, dann `weide`. Neue Gestalt (Kuh): eine Zeile in `RINDER`, in `ochse()` mit ausgeben, Wuchs in `sorte.rs` benennen. Dann:
```
bewegung/tierwesen.sh ochse; bewegung/tiere.sh; werkzeug/dran bau godot/einlesen.sh; werkzeug/bau
bewegung/tierblatt.sh OUT.jpg 3 640 420 ochse_stehen:0.1:90:5.6:.1:0:stier ochse_stehen:0.1:0:3.4:.1:0:kalb:1.3
```
`tiere.glb` gehört nicht in den Commit.

## Ansichten
Den Stand `rinder` macht `cargo run --release -p regeln --example rinder -- hand.json rinder.json`.
```
weide      | rinder | warte 300; sicht -56 6 200 10 .45
oben       | rinder | warte 900; sicht -58 5.6 0 14 .7
liegt      | rinder | uhr 1 23 1; trocken; warte 1200; sicht -58 5.6 0 14 .7
schnee     | rinder | uhr 3 8 2; schneefall; warte 1200; tier ochse 3.4 70 .2
stall      | ochse  | warte 30; hunger; warte 170; am ochsenstall 0 0.5 60 5 .35 1
stallnacht | ochse  | uhr 1 23 1; trocken; warte 1500; am ochsenstall 0 0.5 60 5 .35 1
spielhoehe | rinder | uhr 1 11 1; trocken; warte 120; sicht -58 5.6 0 36 .8
gespann    | wohnhaus | uhr 1 11 1; trocken; warte 60; sicht -30.75 47.5 -90 8 .3
gasse      | wohnhaus | licht 12; sicht -43 -4 190 11 1.53; warte 192
wenden     | winter | uhr heute 21.6; licht 12; lauf 11; sicht -31 45 180 19 1.26; warte 192
pflug      | rinder | uhr 2 11 2; trocken; warte 20; am bauernhof -2.6 6.4 20 3.5 .35 -.8
```

## Bewegung
- Gehen und Ziehen: der Fuß bleibt stehen, der Takt kommt aus dem Weg. Vor dem Wagen (`ziehen`) senkt er den Kopf und legt sich ins Joch.
- Stehen und Liegen: er kaut wieder, Ohren zucken, der Schwanz schlägt nach Fliegen. Grasen dauert gut 15 s, der Kopf bleibt unten.
- Nachts liegen Bulle, Kälber und Ochse. Wer liegt, steht erst auf und geht dann (`steif`, 1,7 s). Kommt der Fuhrmann in den Stall, steht der Ochse auf.
- Vom Heu tritt er rückwärts auf seinen Platz (`gehen`, Takt rückwärts), zwischen Krippe und Trog ist kein Raum zum Wenden.
- Beim Zurücksetzen in der Gasse richtet sich der Ochse entlang der Deichsel aus. Sobald er seitwärts tritt, kann er sich wieder zum Fuhrmann drehen.
- Wendet der Fuhrmann auf freiem Platz, tritt der Ochse um die Deichsel herum (1,7 m/s) und der Wagen dreht um seine Mitte.

## Zusammenspiel
| | Antwort | Ansicht |
|---|---|---|
| Wetter | Nasses Fell und Schnee wie bei allen Tieren (`fell.gdshader`). Auf Schnee grast keines | schnee |
| Wind | keine | |
| Jahreszeit | Im Winter steht Atem vor dem Maul, bei großen Tieren mehr und langsamer (`nasen()`, alle Vierbeiner). Grasen nur, solange Weidegras wächst | schnee |
| Uhrzeit | Nachts liegen sie | liegt, stallnacht |
| Nachbarn | Kälber weichen einander und dem Bullen aus. Schafe und Hühner machen Platz. Der Ochse frisst seitlich am Heuhaufen. Derselbe Ochse geht vom Stall ins Joch und zurück | oben, stall |

Gemeinsames, das auch andere trifft: Atem im Winter (Schaf, Hund, Katze, Schwein, Reh, Fuchs), Bogen `hof` (nur noch Schaf), `seil.gd` (alle Seile), Deichsel (auch Händlerwagen), `_einzeln()` in `bewegung/tierkern.py` (schließt Risse am Ende flacher Kegel; die übrigen Tiere sind damit noch nicht neu gerechnet).

## Offen
- Bei weniger als 4 m Platz neben dem Wagen führt der Weg weiterhin rückwärts aus der Gasse. Der Fuhrmann gerät dabei in den Wagen, denn `am_wagen()` nimmt das eigene Gespann aus (`wohnhaus`, Backstube, -43 -4). Für ein anderes Manöver müsste die Wegsuche den Wendekreis berücksichtigen.
- Ecken: Ochse und Wagen streifen Backstube, Burg und Lager um 0,2 bis 0,6 m, in drei Tagen einige Sekunden (`--example gespann`). Vorschlag: breitere Wege für Gespanne in `weg.rs`.
- Zieht der Ochse durch eine Kurve, rutscht ab und zu ein Huf bis 18 cm (`suche 90`: 3 von 6 Tritten beim Drehen im Zug, geradeaus 3 von 22 bis 3,4 cm). Vorschlag: im Takt auch die Drehung mitzählen, `gespann.rs`.
- Dunkle Tiere wirken nachts heller als am Tag, das Himmelslicht am Rand des Fells ist stark. Betrifft alle Tiere, `fell.gdshader`.
- In der fernsten Stufe (300 Dreiecke) reißt der Schwanz ab. Vorschlag: ihn dort weglassen oder als Streifen anhängen.
- Zugseile und Strick liegen auf dem Stand des vorigen gezeichneten Bildes (`frame_pre_draw` in `seil.gd`). Im Spiel sieht man das nicht, in Bildreihen von `live` hängen sie in Bewegung daneben. Beim Wenden deshalb nicht nach den Seilen urteilen, und `warte` nehmen, nicht `lauf`.
- Die Bildrate ist nicht mit `passe` gemessen.
- Der Pflug lehnt nur am Haus, niemand pflügt damit.
