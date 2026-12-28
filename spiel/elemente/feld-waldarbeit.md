# Feld- und Waldarbeit

## Was es ist
Leute bei der Arbeit draußen: graben, säen, jäten, sicheln und binden auf dem Acker, dreschen, gabeln und fegen auf der Tenne, hüten und scheren auf der Weide, fällen und entasten im Wald, angeln am Steg, im Winter Schnee schippen vor der Tür.
Umfasst: `Haltung::{Graben, Saeen, Jaeten, Sicheln, Binden, Dreschen, Gabeln, Fegen, Scheren}` und die Geräte dazu. Der Acker selbst, das Korn und die Orte stehen in den Blättern bauernhof, waldhuetten und fischerei-steg.

## Wo im Code
- Abläufe: `feldtag`, `feldgang` (Graben, Säen, Jäten), `feldarbeit` und `garbe` in `regeln/src/not.rs`. Tenne: `regeln/src/tenne.rs`. Wald: `faelle` und `am_liegenden` in `regeln/src/werk.rs`. Fegen vor der Tür: `schwelle` in `musse.rs`.
- Weg über den Acker: `Bau::mahd` (Meter auf dem Weg der Schnitter, fünf Schwaden hin und zurück) in `bauen.rs`. Sämann, Gräber und Jäter gehen denselben. `Mensch::saet` sagt, ob einer gerade säend geht, `weitergehen` macht ihn dann langsam.
- Stoppeln und Schnittkante: `soll` und `umbruch` in `landschaft/src/korn.rs`.
- Bewegung: `bewegung/arbeit.py` (`dreschen`, `gabeln`, `schippen`, `binden`, `scheren`, `entasten`), `folgen.py` (`saeen`, `sicheln`, `fegen`), `helfen.py` (`gehen_saat`), `bewegung.py` (`graben`, `jaeten`, `faellen`, `angeln`). Geräte: `geraete.py`. Was aus der Hand fliegt: `werkstueck.py`.
- Welche Bewegung, welches Gerät: `bild/src/leute/haltung.rs` (`schippt`, `huetet`), Teile in der zweiten Hand: `zweite_hand` in `geraete.rs`, Ton und Teilchen: `laut` in `handgriffe.rs`, `ARTEN` und `zeige` in `wirkung.rs`.
- Schippe an der Hauswand: `bild/src/spuren.rs`, ihre Form in `zimmerei/src/spuren.rs`. In der Hand ist sie `schneeschippe` in `geraete.py`. Zusammen ändern.

## Weitere Art hinzufügen
Eine neue Handarbeit ist eine Zeile in `ARBEIT` (`arbeit.py`: Dauer, Tempo, Gerät, Hand, Treffer) mit einem Zweig in `arbeit()`, dazu eine `Haltung` am Ende der Liste in `leute.rs` und eine Zeile in `bewegung()` (`haltung.rs`). Staub und Ton: eine Zeile in `laut`. Danach `werkzeug/figuren`, `werkzeug/dran bau godot/einlesen.sh`. Das Gerät gehört in `ZUSATZ` und, wenn man es am Gürtel trägt, in `am_gurt`.

## Ansichten
```
saeen     | ring     | warte 12; bis jemand Saeen 400; warte 40; nah nochmal 7 60 .35
graben    | ring     | warte 12; bis jemand Graben 400; warte 28; nah nochmal 6 100 .35
sicheln   | b1-tag26 | trocken; warte 12; bis jemand Sicheln 300; warte 34; nah nochmal 6 250 .4
binden    | b1-tag26 | trocken; warte 12; bis jemand Binden 300; warte 60; nah nochmal 5 230 .5
schippen  | hof      | uhr 3 11 1; trocken; schnee 1 0; warte 12; tu 35 Fegen 60 -5.5 22 60; warte 42; nah 35 5 50 .35
hueten    | hof      | uhr 1 9 1; trocken; warte 12; lauf 70; warte 30; nah 35 8 40 .35
dreschen  | winter   | warte 12; bis jemand Dreschen 400; warte 40; nah nochmal 6 200 .5
nachlese  | b1-tag26 | trocken; warte 12; lauf 192; warte 40; nah 453 6 110 .5
scheren   | hof      | uhr 0 22 2; warte 2; lauf 200; bis jemand Scheren 400; warte 50; nah nochmal 4 60 .5
```

## Bewegung
- Acker: Einmal graben sind fünf Stellen im Abstand von 2 m, einmal jäten drei. Beim Säen geht er 25 m mit 0,78 m/s und wirft mit jedem zweiten Schritt. Die Stoppeln verschwinden hinter dem Gräber, höchstens 1,6 m je Sekunde.
- Ernte: 22 Sekunden sicheln in zwei bis fünf Schritten, umdrehen, 4 Sekunden binden. Die Garbe bleibt genau dort stehen, wo sie gebunden wurde (`BINDET` 0,5 m, auch in `garbe`, gezeichnet in `haeuser/waren.rs`), und wird von derselben Stelle wieder aufgehoben (`hole` in `leute/plan.rs`). Am Anfang einer Schwade steht hinter ihm der Zaun, dann bindet er auf der gemähten daneben.
- Schippen: flach über den Boden schieben, heben, nach links werfen, 3,2 Sekunden. Der Schnee sammelt sich auf dem Blatt und fliegt als Klumpen weg.
- Zwischen zwei Stellen trägt der Gräber den Spaten in der Hand, das Blatt nach oben.
- Gejätet wird mit leeren Händen begonnen, erst dann kommt das Kraut.
- Hirten gehen und stehen mit dem Stab. Zum Streuen und Scheren legen sie ihn weg.
- Die Schnittkante folgt dem Schnitter. Beim Binden ist die ganze Garbe geschnitten (`soll` in `korn.rs`).

## Zusammenspiel
| | Antwort | Ansicht |
|---|---|---|
| Wetter | Liegt Schnee (ab 0,3), wird im Freien geschippt statt gefegt. Bei Nässe und Schnee staubt der Besen nur unter Dach. Bei Regen ruht der Flegel | schippen |
| Wind | keine, auch Spreu und Saat fallen gerade. Das Korn wiegt sich | sicheln |
| Jahreszeit | Säen im Frühling und Herbst, Schur am dritten Frühlingstag, Ernte im Sommer, dreschen Herbst und Winter | saeen, binden, dreschen |
| Uhrzeit | Feldarbeit nur in der Arbeitszeit, nachts nichts davon | hueten |
| Nachbarn | Garben tragen sie zum Tor, Hühner kommen zum Dreschen, Säen und Fegen. Wer nachliest, hat Ähren in der Hand | binden |

## Offen
- Vor der Tür bleibt nach dem Schippen kein geräumter Weg, der Schnee liegt überall gleich. Vorschlag: ein Eintrag im Bild der Trampelpfade (`abdruck.rs`), der mit neuem Schnee zugeht.
- Beim Graben gehen die Stoppeln schneller voran als der Gräber: Zwei Runden machen den ganzen Acker. Mehr Stellen hieße mehr Laufzeit und weniger Korn, das ist eine Frage der Spielregeln.
- Saat und Spreu fallen auch bei Wind gerade (`wirkung.rs`).
- Im Winter ohne Schnee wird gefegt, trotzdem fehlt solange die Schippe an der Wand und nicht der Besen (`spuren.rs` kennt nur die Jahreszeit).
- Wer vom Acker zum Tor geht, streift manchmal die Vogelscheuche: Sie steht nicht in der Karte der Wege.
- Beim Entasten steht der Holzfäller zu Anfang in der Krone, siehe waldhuetten.
