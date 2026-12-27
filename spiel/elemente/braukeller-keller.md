# Braukeller und Keller

## Was es ist
Das Brauhaus ist eine offene Halle mit einem gemauerten Kamin. Auf dem Herd sitzt ein gehämmerter Kupferkessel, daneben liegt das Lagerfass auf seinem Bock, vorn stehen Bottiche und Garben, am Giebel rankt Hopfen. Über dem First sitzt eine Haube mit Lamellen, durch sie zieht der Dampf ab. Der Keller ist ein Gewölbe unter Rasen mit einem Tor aus zwei Flügeln, dahinter führt eine Treppe hinunter.
Umfasst: `Art::{Braukeller, Keller}`, `Qualm::Schwaden`, `Haltung::{Einmaischen, Abfuellen}`, `Geraet::{maischholz, maische, trichter, bierstrahl}`, `Sud` in `gewerk.rs`.

## Wo im Code
| Datei | Was |
|---|---|
| `zimmerei/src/brauhaus.rs` | `brauhaus`: alles am Haus. `kessel`, `lagerfass`, `geraet` (Maischgabel, Schaumkelle), `dunsthaube`, `hopfen`. `schaum`: die Blasen auf dem Sud, zwei Hälften |
| `zimmerei/src/keller.rs` | `keller`, `boeschung` (Rasen), `tor` und `fluegel`, `kellertor` (das offene Tor: gemalte Treppe und beide Flügel) |
| `zimmerei/src/werk.rs` | `Werk::blank`: gehämmertes Metall. `Werk::gekippt`: Was darin gebaut wird, liegt auf der Seite |
| `bild/src/gewerk.rs` | `Sud`: Glut, Flammen, Schaum, Bier in den Fässern |
| `bild/src/haeuser.rs`, `haeuser/rauch.rs` | Rauch am Kamin (`bau.rauch`), Dampf über der Haube (`bau.dampf`, Zeile `Schwaden`) und über dem Platz `kessel` |
| `bild/src/tuer.rs` | Ein Tor breiter als `ZWEI` bekommt zwei Flügel |
| `regeln/src/leute/plan.rs` | `hinunter` und `herauf`: Wer im Keller etwas holt oder ablegt, geht hinein und kommt wieder heraus |

Gemeinsam genutzt: `Werk::blank` markiert mit u ab 600, daraus macht `formen.rs` eine eigene Fläche (`Stoffart::Blank`): derselbe Shader mit `#define BLANK`, wie beim Fels, damit keine Wand dafür mitbezahlt. `keller::OFFEN` als Alpha heißt Rasen unter freiem Himmel: Darauf bleibt der Schnee liegen, auch dicht neben einer Wand.

## Weitere Art hinzufügen
- Noch etwas aus blankem Kupfer: `w.blank(|w| …)`, die Beulen kommen von selbst. Was höher als 4 m sitzt, setzt Patina an.
- Noch ein Haus, aus dem es dampft: ein Punkt in `bau.dampf`. Wann es dampft, sagt `qualmt` in `haeuser.rs`.
- Noch ein großes Tor: `w.blaetter.push(…)` mit mehr als zwei Metern Breite, seine Form in `tuer.rs` neben `kellertor`.
- Noch ein Lager, in das man hineingeht: ein Wort in `hinunter` und eines in `herauf`.

## Ansichten
```
halle     | salzerei  | uhr 1 11 1; trocken; warte 12; am 812 0 0 0 7 .25 1
kochen    | salzerei  | uhr 1 11 1; tempo 3; warte 1500; tempo 1; trocken; am 812 -0.8 -0.6 20 3 .3 1; zeichne 1; warte 160
haube     | salzerei  | uhr 1 11 1; tempo 3; warte 1500; tempo 1; trocken; am 812 0 .7 40 5 .3 5.5; zeichne 1; warte 160
hopfen    | salzerei  | uhr 1 11 1; trocken; warte 12; am 812 0 1.2 0 4 .3 1.8
kahl      | salzerei  | uhr 3 11 2; trocken; warte 60; am 812 0 1.2 0 4 .3 1.8
tor       | b4-tag60  | uhr 1 14 1; trocken; warte 12; am 797 0 1.5 0 4.5 .15 1.2
rasen     | b4-tag60  | uhr 1 14 1; trocken; warte 12; am 797 .3 -.4 160 4 .35 1.6
schnee    | b4-tag60  | uhr 3 11 2; trocken; warte 90; am 797 -1 1 -60 5 .3 1.2
abend     | b4-tag60  | uhr 1 20 1; trocken; warte 60; am 797 .5 1 20 6 .2 1.3
```
Zusehen, wie jemand hinuntergeht: Stand b4-tag60 ohne `uhr`, `am 797 0 .6 12 7 .3 1`, nach etwa zwölf Sekunden öffnet sich das Tor zum ersten Mal.

## Bewegung
- Solange gebraut wird, brennt das Feuer unter dem Kessel, der Schaum hebt, senkt und dreht sich in zwei Hälften, darüber steht Dampf. Der Kamin raucht, aus der Haube zieht weißer Dampf mit dem Wind. Danach glimmt es vier Minuten nach, und der Schaum fällt zusammen.
- Blätter und Dolden schwanken im Wind.
- Das Tor geht mit beiden Flügeln auf, man sieht Stufen und unten Licht auf Fässern. Hinein geht man mit der Last, heraus ohne. Wer etwas holt, umgekehrt.
- Still mit Absicht: Lagerfass, Gerät an der Wand, Kellerlaterne (sie ist fest an der Mauer).

Kosten, `passe` in 2560x1664 neben sechs anderen Spielen, Spalte »Chip«, alt und neu: Keller aus 14 m 165,4 und 160,2 ms, Brauhaus beim Brauen aus 14 m 129,4 und 139,4, aus 45 m 124,9 und 130,2. Dieselbe eingefrorene Ansicht schwankte dabei zwischen 132 und 152 ms, der Unterschied liegt also im Rauschen. Mit und ohne Rauch war nichts zu messen. Die nahe Form des Kellers hat 12 000 Dreiecke mehr als zuvor, das meiste davon Halme. Kein Licht mit Schatten, kein Durchgang mehr. Den Hausshader allein maß die Abnahme am eingefrorenen Dorf aus 30 m, alt und neu dreimal im Wechsel: Das blanke Kupfer als Zweig kostete jede Wand mit, zusammen 3 von 135 ms Chip. Als eigene Fläche kostet es sie nichts mehr (feste Flächen 63,1 und 62,9 ms).

## Zusammenspiel
| | Antwort | Ansicht |
|---|---|---|
| Wetter | In der Halle bleibt es trocken. Schnee liegt auf Haube, Dach, Rasen und Bogen, die längsten Halme schauen heraus. Regen macht Stein und Kupfer dunkel | zustaende, schnee |
| Wind | Rauch und beide Dämpfe ziehen mit, der Hopfen schwankt | haube |
| Jahreszeit | Der Hopfen treibt im Frühling aus, trägt im Sommer Dolden, verliert sie nach der Ernte und steht im Winter kahl | hopfen, kahl |
| Uhrzeit | Abends brennen die Laternen an Halle und Keller, die am Keller nachts mit halber Kraft weiter. Nachts wird nicht gebraut | abend |
| Nachbarn | Der Rasen läuft in den Boden aus, auch am Hang. Leere Fässer vor dem Keller zeigen, was darin lagert | tor |

## Offen
- Kellertreppe ist gemalt: Aus steilem Winkel von der Seite wirkt sie flach. Ein echtes Loch im Boden bräuchte eine Aussparung im Gelände.
- Im Keller steht niemand sichtbar: Die Last verschwindet hinter der Tür, und das Fass neben dem Tor erscheint erst mit dem Ablegen. Vorschlag: Fässer vor dem Tor mit eigenen Gängen auffüllen.
- Karren und Ochsen laden weiter vor dem Tor ab. Vorschlag: Der Fuhrmann trägt die letzten Meter von Hand.
- Diebe und Leute im Kampf greifen ohne Gang hinein zu.
- Am Kessel rührt niemand mit der Maischgabel an der Wand, der Brauer nimmt die Kelle. Vorschlag: ein Clip in `spiel/bewegung`.
- Baustelle des Kellers: Der Lehrbogen steht, bevor das Gewölbe gemauert ist, und ist schon schwarz hinterlegt (`Werk::oeffnen`, gilt für alle Türen).
