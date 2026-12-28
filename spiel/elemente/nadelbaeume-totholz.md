# Nadelbäume und Totholz

## Was es ist
Fichten und Kiefern in jedem Alter, wie sie fallen, entastet werden und als Reisig vergehen, dazu das alte Holz im Wald: moosige Stämme, umgestürzte Fichten mit Wurzelteller, abgebrochene Strünke, und das Reisigbündel am Holzfäller und an der Backstube.
Umfasst: `TOTHOLZ`, `bruchholz.gdshader`, `Spur::Reisig`, `REISIG`, in `form.rs` die Arten 3 (Kiefer) und 4 (Fichte). Eine Tanne steht nur auf dem Weihnachtsmarkt (`FEST`), sie gehört zum Winterfest.

## Wo im Code
- Baum: `landschaft/src/form.rs`. `baum()` baut jede Stufe von nah bis zum anderen Ende des Landes. Fichte: Quirle aus `zweig()`, innen fünf dunkle Büschel, ab 58 m drei, ganz fern (`WEIT`, `LAND`) keine. `RICHTUNGEN` legt in `UV2.x` ab, wohin ein Ast wächst, der Shader legt ihn danach flach auf den Boden.
- `godot/natur/baum.gdshaderinc`: Fallen, Entasten, Rosten, Einsinken (`liegt`, `holzlang`), Überblenden der Stufen. Die dunklen Büschel zeigen immer dorthin, wohin der Stamm zeigt.
- `godot/natur/pflanze.gdshader`: Schnee auf Ästen, Stamm und Stumpf.
- `landschaft/src/wald.rs`: `faul()` sagt, wie vergangen das Reisig ist, 0 bis 1. Wie lange das dauert: `REISIG` in `regeln/src/land.rs`, 300 s.
- Totholz: `rumpf()`, `stummel()`, `schwamm()` und die Tabelle `TOTHOLZ` in `form.rs`, gestreut in `landschaft/src/kraut/saat.rs`, bemalt in `godot/natur/bruchholz.gdshader`. Stehendes trägt `COLOR.a` .4, die Erde am Wurzelteller `UV.x` unter -20.
- Schnee, der von Ästen rutscht: `Luft::zeige` in `landschaft/src/luft.rs`, `art==1` mit negativer Höhe in `godot/natur/luft.gdshader`. Er benutzt die Stücke des Laubfalls, der dann vorbei ist.
- Reisigbündel: `Reisig` in `zimmerei/src/spuren.rs`, der Platz in `bild/src/spuren.rs`.
- Zusammen ändern: `baum.gdshaderinc`, `pflanze.gdshader`, `luft.gdshader` und `form.rs` tragen auch Laubbäume, Obstbäume und die Tanne vom Fest. Die Tanne würfelt wie `tannenaeste` in `zimmerei/src/festzeit.rs`, sonst hängen ihre Sterne in der Luft.
- Nicht die Zahl der Würfe in `saat.rs` ändern, sonst liegt in jedem alten Tal alles woanders.

## Weitere Art hinzufügen
- Totholz: eine Funktion `fn(&mut Netz)` und ihr Name in `TOTHOLZ`. Mehr nicht, die Saat verteilt nach der Länge der Tabelle. Danach `windwurf`, `strunk`, `moosstamm` ansehen: Durch die neue Art wechseln die alten zum Teil ihren Platz.
- Nadelbaum: eine Spalte in `HOCH`, `BREIT`, `DICK` und ein Zweig in `baum()`. Danach `wiese`, `wald`, `weit` und der Test `baeume_bleiben_schlank`, der die Dreiecke je Stufe begrenzt.

## Ansichten
```
wiese        | nadel | uhr 1 11 1; trocken; warte 12; sicht -62 -12 200 30 .35
nah          | nadel | uhr 1 11 1; trocken; warte 12; sicht -74 -10 200 9 .12
spiel        | nadel | uhr 1 11 1; trocken; warte 12; sicht -74 -10 200 45 .75
holz         | nadel | uhr 1 11 1; trocken; warte 12; sicht -70 -38 200 9 .5
reisig       | nadel | uhr 1 11 1; trocken; warte 12; sicht -58 -38 200 10 .6
winter       | nadel | uhr 3 11 1; trocken; schnee 1 0; warte 12; sicht -62 -12 200 30 .35
winter-nah   | nadel | uhr 3 11 1; trocken; schnee 1 0; warte 12; sicht -74 -10 200 9 .12
winter-holz  | nadel | uhr 3 11 1; trocken; schnee 1 0; warte 12; sicht -70 -38 200 9 .5
faellt       | nadel-fall | warte 30; sicht -66 -10 200 22 .4 2
wald         | hand  | uhr 1 11 1; trocken; warte 12; sicht 60 -40 200 110 .5
weit         | hand  | uhr 1 11 1; trocken; warte 12; sicht 40 -80 200 200 .5
reisigbund   | hand  | uhr 1 11 1; trocken; warte 12; am holzfaeller 0 0 90 9 .4
winter-wald  | hand  | uhr 3 11 1; trocken; schnee 1 0; warte 12; sicht 60 -40 200 110 .5
winter-weit  | hand  | uhr 3 11 1; trocken; schnee 1 0; warte 12; sicht 40 -80 200 200 .5
windwurf     | hand  | uhr 1 11 1; trocken; warte 12; fort pflanze; sicht 42.5 -55.1 200 4.5 .5
strunk       | hand  | uhr 1 11 1; trocken; warte 12; fort pflanze; sicht 26.4 -75.8 200 4.5 .4
moosstamm    | hand  | uhr 1 11 1; trocken; warte 12; fort pflanze; sicht 11.8 63.1 200 4.5 .4
```
Die Stände `nadel` und `nadel-fall` macht `python3 nadel.py` in `briefe/staende/` aus `hand`: freie Bäume bei -74/-10, -62/-10 und -50/-10, alle Alter bei z -20 und -27, gefällte in fünf Stufen bei z -38, Stümpfe bei z -53. In `nadel-fall` fallen die drei freien gerade um. `fort pflanze` nimmt die Bäume weg, die im Wald sonst vor dem Totholz stehen, `zurueck` holt sie wieder.

## Bewegung
- Der ganze Baum wiegt sich im Wind, oben mehr. Er kippt langsam an, fällt schneller und federt nach.
- Beim Entasten fällt Ast für Ast und liegt flach neben dem Stamm, jeder etwas anders gedreht. In fünf Minuten werden die Nadeln rostrot, dann sinkt er ein.
- Im Winter lässt hin und wieder ein Ast seinen Schnee los, im Sturm öfter. Das reicht 48 m weit.
- Totholz, Reisigbündel und Stümpfe stehen still.

## Zusammenspiel
| | Antwort | Ansicht |
|---|---|---|
| Wetter | Schnee liegt oben auf den Ästen, auf dem Stamm und dem Stumpf, bis in die Ferne. Wo die Axt gerade war, ist weniger. Regen macht alles dunkler | winter, winter-holz, winter-wald |
| Wind | Der Baum biegt sich, im Winter rutscht mehr Schnee | winter |
| Jahreszeit | Nadeln bleiben grün, auch wenn der Laubwald gilbt oder kahl ist | wald, winter-wald |
| Uhrzeit | Wie jede Pflanze: abends warmes Licht an den Rändern, nachts dunkel vor dem Himmel | `element zustaende nadelbaeume-totholz nadel "sicht -64 -22 200 34 .45"` |
| Nachbarn | Unter Totholz wachsen weder Farn noch Steine, in Büschen liegt keines. Wo gebaut wird, räumt `Kraut` alles weg | windwurf |

Gemessen mit `passe` in 2560x1664 auf `hand`, Bild ohne und mit den neuen Fichten, Summe aller Schritte und dahinter Chip, in Millisekunden. Ohne: Mittel aus zwei Läufen, mit: ein Lauf.

| Blick | ohne | mit |
|---|---|---|
| Wald im Sommer, 110 m | 175 und 199 | 175 und 190 |
| Über das Tal, 200 m | 168 und 191 | 171 und 183 |
| Wald im Schnee, 110 m | 176 und 201 | 179 und 190 |
| Mitten im verschneiten Wald, 28 m | 214 und 240 | 220 und 235 |

Der Chip schwankt hier um 10 ms. Im Schnee kosten die Polster auf den Ästen in den Schritten 2 bis 3 Prozent. Eingespart ist es an schmaleren Astkarten, an Büscheln, die ab 40 m halb so viele sind und ab 250 m fehlen, und daran, dass unsichtbare Teilchen nicht mehr gezeichnet werden.

## Offen
- Wald: Leute laufen durch umgestürzte Stämme hindurch. Die Regeln kennen das Totholz nicht, es wird erst im Bild gestreut. Vorschlag: die drei Arten mit derselben Saat in `land.rs` legen und wie Fels umgehen lassen.
- Dichter Wald aus der Nähe: Die Kamera steht mitten in Ästen, dann verdeckt ein Büschel das halbe Bild. Das betrifft jeden Baum und gehört zur Kamera.
- `luft.rs`: Schnee rutscht nur bis 48 m weit, im Blick über das Tal sieht man davon nichts.
- `form.rs`: Kiefern haben beim Entasten noch lose Büschel statt ganzer Äste. Vorschlag: ihre Büschel auf Zweige setzen wie bei der Fichte.
