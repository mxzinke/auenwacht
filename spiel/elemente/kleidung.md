# Kleidung

## Was es ist
Was die Leute anhaben: Rock oder Weste mit Hose, Kleid mit Schürze, Gürtel oder Schärpe, Haube, Gugel und Hut, 16 Trachten der Berufe und 16 der Fremden. Bei Regen kommt ein Umhang darüber, im Winter dazu Gugel oder Schleier und Handschuhe. Nasses Tuch wird dunkel, im Schneefall bleibt es auf Schultern und Hüten weiß.
Umfasst: kleidung.rs, fremde.rs, naht.rs, kleid.gdshader

## Wo im Code
| Datei | Was |
|---|---|
| `bewegung/tracht.py` | Tabellen `LEUTE`, `BERUFE`, `HOSEN`, `FREMDE`, `UMHAENGE`, `HANDSCHUHE`. `stuecke` zählt alle Teile auf, `kleiden` legt Farbe und Bild darauf, `zuschneiden` setzt Ärmel ein, macht Paspel und Gürtel |
| `bewegung/gewand.py` | gerechnetes Tuch: `mantel` (Umhang, Kragen der Gugel), `guertel` (Gürtel mit Zunge, Schärpe mit Knoten und zwei Enden), `beine` (langer Rock geht mit Schenkel und Schienbein), `schneiden` (Schnitt durch ein Netz auf glatter Linie) |
| `bewegung/glb.py` | was unter anderem Stoff verschwindet, Knochen je Ecke, drei Stufen. `LOSE`: wie frei ein Stück hängt |
| `bewegung/stoff.py` | gemalte Stoffbahnen und Relief. Gesichter: [koerper-gesichter.md](koerper-gesichter.md) |
| `godot/shader/kleid.gdshader` | Färbung je Person, Wind (`vertex`), Nässe, Schnee, Blut, Kette und Stahl |
| `bild/src/leute/kleidung.rs` | `tracht`: wer trägt was bei welchem Wetter. `stuecke`: welche Teile das sind. `faerbung`, `umkleiden` |
| `bild/src/naht.rs` | näht in der Mitte und Ferne alles zu einem Netz |
| `bild/src/leute.rs` | `Trieft`: über 0 nass, unter 0 verschneit |

COLOR.a sagt dem Shader, was es ist: unter .5 Stahl, unter .85 Kette, darüber Tuch, von 1 (liegt an) bis .86 (Saum, Schärpenende, Zipfel, weht am weitesten).

## Weitere Art hinzufügen
- **Beruf:** eine Zeile in `BERUFE`, mit Hose noch eine in `HOSEN`, dazu der Betrieb in `Leute::tracht`.
- **Fremder:** eine Zeile in `FREMDE` und eine in `fremde.rs`, siehe [fremde-haendler.md](fremde-haendler.md).
- **Farbe für Umhang oder Handschuh:** ein Wert in `UMHAENGE` oder `HANDSCHUHE`, das Spiel zählt selbst.
- **Anderes Stück, das von den Schultern hängt:** eine Zeile in `MANTEL` (`gewand.py`): Saum vorn, über den Armen, hinten, Weite, Falten.

Zum Ausprobieren `bewegung/trachten.sh` (Aufruf im Kopf): Stück in jeder Bewegung, mit `WIND`, `NASS=1` oder `NASS=-1` (Schnee). Danach `werkzeug/figuren`, `werkzeug/dran bau godot/einlesen.sh`, `werkzeug/bau` und die Ansichten unten.

## Ansichten
```
maenner  | hand  | uhr 1 11 1; trocken; trachten mann0,mann1,mann2,mann3,mann4,mann5,mann6,mann7 -70 -4 0; warte 8; sicht -70 -4 0 6.2 .12 .05
frauen   | hand  | uhr 1 11 1; trocken; trachten frau0,frau1,frau2,frau3,frau4,frau5,frau6,frau7 -70 -4 0; warte 8; sicht -70 -4 0 6.2 .12 .05
berufe   | hand  | uhr 1 11 1; trocken; trachten mann0:schmied,mann1:baecker,mann2:mueller,mann3:holzfaeller,mann4:saeger,mann5:fischer,mann6:bauer,mann7:schaefer -70 -4 0; warte 8; sicht -70 -4 0 6.2 .12 .05
winter   | hand  | uhr 3 11 2; trocken; trachten mann0,frau1:wirt,mann2:bauer,kind1,mann4:holzfaeller,frau5,mann:pilger,frau2:wache -70 -9 0 winter; schnee 1 1; warte 40; sicht -70 -9 0 6.2 .12 .05
regen    | hand  | uhr 1 11 1; regen; trachten mann0,frau1:wirt,mann2:bauer,kind1,mann4:holzfaeller,frau5,mann:pilger,frau2:wache -70 -4 0 regen; warte 30; sicht -70 -4 0 6.2 .12 .05
sturm    | hand  | uhr 1 11 1; trocken; wind 2.2 90; trachten mann0,frau1:wirt,mann2:bauer,kind1,mann4:saeger,frau3,mann:pilger,frau2:wache -70 -4 0; warte 8; sicht -70 -4 0 6.2 .12 .05
nacht    | hand  | uhr 1 23 1; trocken; trachten mann0,frau1:wirt,mann2:bauer,kind1,mann4:saeger,frau3,mann:pilger,frau2:wache -70 -4 0; warte 8; sicht -70 -4 0 6.2 .12 .05
fern     | hand  | uhr 3 11 2; trocken; trachten mann0,mann1,mann2,mann6,mann2:bauer,mann4:holzfaeller,frau1:wirt,frau5 -70 -9 0 winter; warte 8; sicht -70 -9 0 52 .7
leute    | stadt | uhr 1 11 1; warte 4; nah 1751 1.5 0 0.12
```
