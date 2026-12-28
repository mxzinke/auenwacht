# Gehen und Tragen

## Was es ist
Wie Leute unterwegs sind: gehen, rennen, Stufen und Leitern steigen, einander ausweichen, und was sie dabei heben, tragen und absetzen. Leichtes liegt im Arm, Schweres zieht den Oberkörper nach hinten, Langes, Säcke und Fässer liegen auf der Schulter.
Umfasst: `Haltung::{Gehen, Rennen, Stehen, Heben, Ablegen}`, `Fuhre::Hand`, tragen.py.

Die Karren stehen in [karrenschuppen.md](karrenschuppen.md), die Waren selbst in [geraete-waren.md](geraete-waren.md), Eimer am Joch in [brunnen.md](brunnen.md), der Ochse in [ochse.md](ochse.md).

## Wo im Code
| Datei | Was |
|---|---|
| `bewegung/tragen.py` | Die Clips: `LANG` (Schulter), `ARME` (vor dem Bauch), wo die Last beim Heben liegt und wo sie hinkommt (`last`) |
| `bewegung/bewegung.py` | `Pose`: Haltung des Leibes dazu. `gewicht` lehnt sich zurück, `weicht` neigt den Kopf von der Schulterlast weg |
| `bewegung/bau.py` | `LEITER`: Füße und Hände laufen auf einer Linie von 72 Grad durch den Fußpunkt |
| `bild/src/leute/haltung.rs` | `bewegung()` wählt den Clip, `ersatz` den, der genommen wird, wenn einer fehlt |
| `bild/src/leute/geraete.rs` | `SCHWER` (wer sich zurücklehnt), `IM_ARM`, `auf_der_schulter` |
| `bild/src/leute/blick.rs` | Köpfe: Gruß, Gespräch, gesenkter Kopf im Regen |
| `bild/src/standfuss.rs` | Hält den Standfuß fest, `bild/src/tuer.rs` führt über Hausstufen und durch die Tür |
| `bild/src/haeuser/waren.rs` | Was gerade jemand aufhebt, fehlt schon im Haufen, im Regal und am Bau |
| `regeln/src/leute.rs` | `griffweite` (wo die Last neben oder vor den Füßen liegt), `zeit_fuer` (Dauer des Hebens) |
| `regeln/src/leute/plan.rs` | `hole`, `vor_haufen`: wo man steht, bevor man sich bückt |
| `regeln/src/leute/gang.rs`, `platz.rs` | Tempo nach Last, Hang und Weg, Ausweichen, `wendig` (wie schnell man sich mit der Last dreht) |
| `regeln/src/festbau.rs` | `leiterplatz`: Fuß, Standplatz und Ziel der Festleiter. Das Bild zeichnet die Leiter genau auf dieser Linie |

## Weitere Art hinzufügen
- **Neue schwere Ware:** ihre Form in `SCHWER`. Für die Schulter eine Zeile in `auf_der_schulter` und in `griffweite` und `zeit_fuer`, sonst greift sie neben den Haufen oder zu hastig.
- **Neue Gangart:** eine Zeile in `ARME` oder `LANG`, ihre Haltung in `Pose`, der Name in `haltung.rs` samt `ersatz`, eine Zeile in `bewegung/PRUEFUNG.md`. Dann `werkzeug/figuren`, `werkzeug/dran bau godot/einlesen.sh`, `werkzeug/bau`. Eine Änderung in `Pose` rechnet alle Clips neu, das dauert.

Danach `werkzeug/glieder NAME hand 60 "uhr 1 9 1; trocken; warte 12"`: Füße rutschen in 99 von 100 Tritten gar nicht, Gelenke springen in weniger als 0,1 % der Bilder.

## Ansichten
```
arm      | gehen-a | uhr 1 10 1; trocken; warte 100; tempo 0; nah 29 3.4 290 .12
holz     | gehen-a | uhr 1 10 1; trocken; warte 100; tempo 0; nah 24 3.4 20 .12
schulter | gehen-a | uhr 1 10 1; trocken; warte 100; tempo 0; nah 18 2.4 10 .05 .7
laden    | gehen-h | uhr 1 10 1; trocken; warte 95; tempo 0; nah 25 4 120 .2
stufen   | gehen-t | uhr 1 10 1; trocken; am 101 0 4 60 7 .45; warte 80
leiter   | stadt   | warte 5; bis jemand Steigen 300; warte 70; tempo 0; nah Steigen 5 90 .1 1
regen    | gehen-a | uhr 1 10 1; regen; lauf 30; warte 5; nah 33 3.4 290 .12; warte 60; tempo 0; nah 33 3.4 290 .12
schnee   | gehen-b | uhr 3 10 1; schneefall; lauf 40; warte 40; tempo 0; nah 29 3.4 20 .12
nacht    | gehen-a | uhr 1 22.5 1; trocken; warte 100; tempo 0; nah 29 3.4 20 .12
hoch     | gehen-a | uhr 1 10 1; trocken; warte 100; tempo 0; sicht -72 -4 25 24 .7
```
Die Stände macht `gehen.py` (`python3 gehen.py` im Ordner der Stände) aus `hand` und `stadt`: `gehen-a` und `gehen-b` alle zwanzig Waren, `gehen-c` Eimer, Bündel, Karre und ein Kranker, `gehen-r` rennt, `gehen-h` hebt und legt ab, `gehen-t` geht über Hausstufen.

## Bewegung
- Der Schritt richtet sich nach dem Tempo der Regeln, der Fuß bleibt dabei stehen. Mit Stein, Bier und Wein geht man am langsamsten (0,72), am Hang noch langsamer.
- Schweres im Arm: Oberkörper 7 Grad zurück, Knie weich, kurze Schritte, die Last am Bauch. Leichtes: aufrecht.
- Heben dauert 1,2 s, auf die Schulter 1,8 s. Man tritt vor den Haufen, zu Brettern und Stämmen längs daneben. Abgesetzt wird dort, wo die Hände sind.
- Ist der Haufen inzwischen leer, bückt sich niemand mehr danach.
- Wer etwas Langes trägt, dreht sich erst und geht dann. Ein Karren braucht für eine Viertelkurve knapp eine Sekunde, vorher eine Viertelsekunde.

## Zusammenspiel
| Womit | Was geschieht | Ansicht |
|---|---|---|
| Wetter | Im Regen gehen alle 16 % schneller, ohne Kapuze mit gesenktem Kopf. Umhänge kommen drinnen vom Haken. Im Schnee bleiben Tritte zurück | regen, schnee |
| Wind | Leute gehen unbeirrt weiter, nur ihre Kleidung und was baumelt antwortet | |
| Jahreszeit | Winterkleider, der Sack liegt dann auf dem Umhang | schnee |
| Uhrzeit | Wer nachts ohne Last sucht, trägt die Laterne (`gehen_laterne`) | nacht |
| Nachbarn | Ausweichen nach rechts, wer steht, macht Karren und Trage Platz. Türen gehen auf, Stufen werden einzeln genommen | stufen |

## Offen
- Kinder haben keine Clips zum Tragen. Die Regeln geben ihnen nichts in die Hand, ein gestellter Stand zeigt die Ware vor ihren Füßen. Vorschlag: `gehen_arme` und `halten` in `AUCH_KIND`, sobald Kinder helfen.
- Wen der Regen draußen überrascht, der zieht keinen Umhang an, bis er einmal im Haus war (`kleidung.rs`, `regen`).
- Ein Schulterfass drückt den Winterumhang nicht ein, der Kragen steht an der Achsel offen (`gehen-b`, 18, Winter). Das gehört zur Kleidung.
- Der Karren dreht sich langsamer als früher, aber weiter um die Füße dessen, der schiebt, siehe [karrenschuppen.md](karrenschuppen.md).
