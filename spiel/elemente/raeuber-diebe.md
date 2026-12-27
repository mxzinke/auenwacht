# Räuber und Diebe

## Was es ist
Wer nachts kommt: der einzelne Dieb, der geduckt von Schatten zu Schatten schleicht und die Beute in seinen Sack packt, und die Bande mit Halstüchern, Keulen und Fackeln. Dazu ihr Lager im Wald mit Zelten, Sitzstämmen, Beutehaufen und Pfahlwerk, und der kleine Rastplatz einer Bande, die mit ihrer Beute den Tag abwartet.
Umfasst: `Zier::{Zelt, Sitzstamm, Beutehaufen, Pfahlwerk, Asche, Kaltkorb}`, `Haltung::{Erwischt, Suchen}`, `Geraet::{sack, keule}`. Feuer, Feuerkorb und Fackel stehen in [feuer-rauch.md](feuer-rauch.md), Kampf und Ramme bei der Wehr.

## Wo im Code
- Bewegung: `bewegung/dieb.py` (Tabelle `DIEB`: schleichen, einsacken, erwischt, rennen_last, hinlegen, hochkommen, hochstemmen), `kauern` in `anliegen.py`. Der Sack an Knochen 37 wächst beim Einsacken über seine Größe.
- Welche Haltung welche Bewegung zeigt: `bewegung()` in `bild/src/leute/haltung.rs`, gleich danach der Block »Out to rob« für die Waffe in der Hand und das Ducken im Zelt (`Bande::im_zelt`).
- Halstuch, Waffe, Fackel und was nach dem Kampf liegen bleibt: `bild/src/raubzeug.rs`. Kleider: `RAEUBERKLEID` in `kleidung.rs`. Der Sack, unter dem sich der Dieb versteckt: `sackform` in `bild/src/truppe.rs`.
- Dunkle Gestalten am Feuer einer Bande, die erst noch kommt: `bild/src/leute/gestalten.rs`.
- Formen: `zimmerei/src/lager.rs`. Das Tuch von Zelt und Beutehaufen geht durch `Werk::bauscht` und bewegt sich in `haus.gdshader`. Aufgestellt wird alles in `bild/src/aufbau.rs`.
- Abläufe: der Dieb in `regeln/src/nacht.rs` (`dieb_plan`), die Bande in `kampf.rs` (`raeuber_plan`, `am_lagerfeuer`), Beute und Rast in `raub.rs` (`hortlage`, `zum_haufen`, `rast_plan`). `lagerzaeune` in `kampf.rs` sagt, wodurch dort niemand läuft: Feuer, Stämme, Zelte, Beutehaufen.

## Weitere Art hinzufügen
- Zelt: Farbe und Höhe in `c` und `h` von `zelt`, ein Platz in `ZELTE` (`kampf.rs`). Die Höhe muss über einen stehenden Mann reichen.
- Beschäftigung am Feuer: ein Zweig in `am_lagerfeuer` mit Ort, Blick und Haltung, dazu die Bewegung in `haltung.rs`. Danach `lager-spiel` und `ruehrt` ansehen.
- Bewegung für den Dieb: eine Zeile in `DIEB`, bei einmaligen auch in `DIEB_EINMAL`, dann `werkzeug/figuren` und `werkzeug/dran bau godot/einlesen.sh`.

## Ansichten
```
lager-nah   | raub-lager-ruehrt    | uhr 1 11 1; trocken; warte 60; sicht -70.5 -98.7 0 12 .4
lager-spiel | raub-lager-ruehrt    | uhr 1 11 1; trocken; warte 60; sicht -70.5 -98.7 90 32 .7
beute       | raub-lager-ruehrt    | uhr 1 11 1; trocken; warte 60; sicht -74.9 -98.8 90 5 .4
lager-nacht | raub-lager-ruehrt    | uhr 1 22.5 1; trocken; warte 60; sicht -70.5 -98.7 0 17 .5
sturm       | raub-lager-ruehrt    | uhr 1 11 1; gewitter; wind 2.2 90; warte 60; sicht -70.5 -98.7 0 14 .4
schnee      | raub-lager-ruehrt    | uhr 3 11 2; schnee 1 0; warte 60; sicht -70.5 -98.7 0 14 .4
rast        | raub-bande-schlaeft  | warte 60; sicht -108.5 23.5 200 10 .5
dieb        | raub-dieb-greift     | warte 90; sicht -50.3 -13.7 200 7 .5
```
Die Stände macht `cargo run --release --example raubstand -- lager hand.json raub-lager`, ebenso mit `dieb` und `bande`: eine Nacht, je Anblick eine Datei drei Sekunden vorher (`raub-dieb-duckt`, `raub-bande-schultert` …), und druckt, wer es wo tut. Die Bewegung zeigt dann `beobachte NUMMER 9 .5 6 .4 PFAD`.

## Bewegung
- Der Dieb schleicht geduckt, kauert hinter Büschen, horcht vor der Tür, packt in drei Griffen ein und sieht sich nach jedem um. Mit dem Sack auf der Schulter schleicht er weiter oder rennt. Erschrickt er, fällt ihm der Sack herunter oder er drückt ihn an sich.
- Am Feuer sitzen und trinken sie, morgens und abends schürt einer die Glut unter dem Topf. Nachts schlafen drei von vieren in den Zelten: geduckt und schnurgerade hinein (`raeuberweg` in `streife.rs`, neben der Mitte ist das Tuch niedriger als ein Mann), in der Hocke umdrehen, hinlegen, aufstemmen, geradeaus wieder heraus. Die Wachen stehen bewaffnet am Rand.
- Jeder Haufen Beute liegt, wo ihn jemand hingelegt hat, und verschwindet erst, wenn sich einer danach bückt und ihn schultert.
- Zelttuch und Beutetuch bauschen sich mit dem Wind. Gestänge, Kisten und Pfähle stehen still.

## Zusammenspiel
| | Antwort | Ansicht |
|---|---|---|
| Wetter | Nasses Tuch wird dunkler, Schnee liegt auf den Zeltbahnen, Kisten und Stämmen. Das Feuer brennt im Regen weiter | sturm, schnee |
| Wind | Das Tuch zwischen First und Pflöcken gibt nach, je stärker es weht | sturm |
| Jahreszeit | Im Lager Winterkleider. Unterwegs behalten sie an, womit sie gekommen sind | schnee |
| Uhrzeit | Dieb und Bande scheuen das Licht. Nachts schlafen sie im Lager, morgens und abends wird gekocht | lager-nacht |
| Nachbarn | Ums Lager ist das Gras fort, am Rastplatz tritt es sich über den Tag aus. Niemand geht durch Feuer, Stamm oder Zelt. Ist das Lager leer, bleiben Asche, Zelte und kalter Korb | lager-spiel, rast |

## Offen
- Waffen sind beim Tragen fort und nach dem Ablegen wieder da (`haltung.rs`, »Out to rob«). Vorschlag: am Gürtel oder auf dem Rücken wie der Schild der Wachen.
- Beim Schultern nimmt einer bis zu drei Haufen derselben Ware, zu sehen ist ein Stück auf der Schulter.
- Drängen sich zwei zwischen Feuer und Kochendem, steht einer kurz im Steinkranz (`gang.rs`, `schulter` achtet nicht auf Zäune).
- Ein Gefasster wird nicht gefesselt oder abgeführt: Er fegt zur Strafe, verbeugt sich und rennt davon. Der Besen kommt aus dem Nichts.
- Am Rastplatz tritt gelegentlich einer dicht an einem Schläfer vorbei und ihm dabei über die Beine.
- `rennen_last` und `erschrecken_last` gibt es nur für den Mann, der Dieb ist immer einer.
- Schnee deckt die Zelte nur unten, wo das Tuch flacher liegt, die steile Hälfte am First bleibt kahl (`weiss` in `haus.gdshader`). Vorschlag: die Schwelle für `bauscht`-Tuch senken.
- Dreht sich einer im Zelt in der Hocke um, rutschen seine Füße dabei auf der Matte. Man sieht es nur tief durch die Öffnung.
