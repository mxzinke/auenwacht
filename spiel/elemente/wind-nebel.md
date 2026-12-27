# Wind und Nebel

## Was es ist
Der eine Wind des Tals, den man an allem sieht: Böen laufen über Gras und Korn, Bäume geben nach, Rauch, Fahnen, Wäsche, Regen und Schnee ziehen in dieselbe Richtung. Dazu, was in der Luft schwebt: Nebel über dem See, fallendes Laub, Pollen und Staub.
Umfasst: `Natur::{Pollen, Laubfall}`, `wind.rs`, `wind.gdshaderinc`, `luft.rs`, `luft.gdshader`.

## Wo im Code
- Richtung und Stärke: `weht(t)` in `landschaft/src/wind.rs`. Kommt aus Nordwest wie die verwitterten Wände (`luv` im Hausshader), pendelt darum herum und frischt eine gute halbe Stunde vor dem Regen auf. `licht.rs` reicht es als `wind` an alle Shader.
- Weg: `Weg` ebenda zählt zusammen, wie weit der Wind die Luft getragen hat, und reicht es als `windweg` weiter. **Alles, was treibt, nimmt `windweg`, nie `wind*TIME`.** Sonst fegt bei jeder Drehung das ganze Tal vorbei.
- Böen: `stoss(p)`, `brise(p)` und `wiegt(p, takt, welle)` in `godot/natur/wind.gdshaderinc`, für Ton und Mühle dasselbe in `Weg::stoss` und `Landschaft::brise`. Beide zusammen ändern.
- Wer mitgeht: Gras `wiese.gdshaderinc`, `halm`, Kraut und Beete `kraut`, `ranke`, `kohl`, Korn `korn.gdshaderinc`, Bäume `baum.gdshaderinc`, Wasser `wasser.gdshaderinc`, Fahnen und Wimpel `fahne.gdshaderinc`, `wimpel`, die langen Bänder der Tänzer `maiband`, Planen `ding`, am Haus `haus.gdshader`: Wäsche, Wetterhahn, Maibaum, lose Säume, Ladenschild, junge Bäume beim Förster.
- In der Luft: `luft.rs` und `luft.gdshader`, je Art ein Zweig: 0 Regen und Schnee, 1 Laub, 2 und 3 Staub und Splitter, 4 Pollen, 5 und 6 Glühwürmchen und Libellen, 7 Nebelschwaden.
- Ton: `zeige` in `bild/src/ton.rs`, Wind, Sturm und Blätter werden laut, wenn die Bö dort ankommt, wohin man schaut.

## Weitere Art hinzufügen
Ein Stück Stoff am Haus: in der Form `w.lose(hoehe, |w| …)`, ab da abwärts weht es. Hängt etwas Festes dahinter, `w.lose_vorn`. Ein ganzes Ding am Seil: `w.pendel`. Ein Schild findet der Shader über `Bau::schild()` von selbst (höchstens 0,99 m zu jeder Seite). Es schwingt nur das flache Brett: Was näher als 10 cm davor oder dahinter liegt, schwänge mit, der Test `nur_das_schild_schwingt` in `zimmerei` meldet es. Etwas mit eigenem Shader: `wind.gdshaderinc` einbinden, `brise(ort)` für Stoff, `wiegt(ort, …)` für Wurzeln. Danach `burg-sturm`, `burg-ruhig` und eine Reihe von drei Bildern ansehen, ein Standbild zeigt keine Bewegung.

## Ansichten
```
dorf-sturm   | wind | uhr 1 8 1; gewitter; wind 2.2 90; warte 60; sicht 0 0 0 45 .5
dorf-ruhig   | wind | uhr 1 11 1; trocken; wind .6 90; warte 60; sicht 0 0 0 45 .5
burg-sturm   | wind | uhr 1 8 1; gewitter; wind 2.2 90; warte 60; sicht 1 -46 0 24 .4 5
burg-ruhig   | wind | uhr 1 11 1; trocken; wind .6 90; warte 60; sicht 1 -46 0 24 .4 5
korn-sturm   | wind | uhr 1 8 1; gewitter; wind 2.2 90; warte 60; sicht 40 -6 200 16 .3
wald-sturm   | wind | uhr 1 8 1; gewitter; wind 2.2 90; warte 60; sicht 60 -24 330 16 .22 4
wald-ruhig   | wind | uhr 1 11 1; trocken; wind .6 90; warte 60; sicht 60 -24 330 16 .22 4
see-sturm    | wind | uhr 1 8 1; gewitter; wind 2.2 90; warte 60; sicht 60 30 90 45 .35
see-ruhig    | wind | uhr 1 11 1; trocken; wind .6 90; warte 60; sicht 60 30 90 45 .35
seenebel     | wind | uhr 2 6.6 2; trocken; wind .6 90; warte 60; sicht 60 30 90 40 .25
nebel-sturm  | wind | uhr 1 5 1; gewitter; uhr 2 6.6 2; wind 2.2 90; warte 60; sicht 60 30 90 40 .25
laub-ruhig   | hand | uhr 2 11 2; trocken; wind .6 90; warte 200; sicht 63 -30 330 9 .12 2.5
laub-sturm   | hand | uhr 2 11 2; trocken; wind 2.2 90; warte 200; sicht 63 -30 330 9 .12 2.5
schnee-sturm | winter | uhr 3 8 1; schneefall; wind 2.2 90; warte 60; sicht 0 0 0 30 .4
pollen       | wind | uhr 0 17.5 2; trocken; wind .6 90; warte 60; sicht -58 -6 60 9 .06 2
markise      | stadt | uhr 1 8 1; gewitter; wind 2.2 90; warte 20; am handwerkerhaus -2.8 4.4 20 7 .15 2.4
scheuche     | hand | uhr 1 8 1; gewitter; wind 2.2 90; warte 12; am 616 3.35 2.47 20 5 .3
```

Den Stand `wind` macht, in `~/.cache/auenwacht-ablage/briefe/staende`, aus `feuer-johanni`: jedes Wohnhaus bekommt Wäsche, jeder Acker reifes Korn.
```
python3 -c "import json;d=json.load(open('feuer-johanni.json'));[b.update({'Wohnhaus':{'waesche':True},'Acker':{'wuchs':1.0}}.get(b['art'],{})) for b in d['bauten']];json.dump(d,open('wind.json','w'))"
```

## Bewegung
- Böen: Flecken von etwa 30 m, laufen dreimal so schnell wie der Wind. Dazwischen lässt er auf 0,6 nach, darin steigt er auf 1,4.
- Regen fällt schräg mit dem Wind, Schnee treibt noch weiter. Wolkenschatten ziehen in dieselbe Richtung.
- Bäume geben als Ganzes nach, oben mehr als unten, dann Äste, dann Blätter. Büsche nur mit den Zweigen.
- Laub segelt mit dem Wind, landet auf dem Boden und wird ab Windstärke 0,7 am Boden weitergefegt. Im Sturm fallen mehr als doppelt so viele Blätter.
- Nebelschwaden bilden sich, treiben und lösen sich auf. Bei Wind entsteht keiner.
- Mühlenflügel drehen im Sturm 1,7-mal so schnell wie im Lüftchen.
- Absichtlich still: gestutzte Hecken, Baumstümpfe, Schilder von Buden, das Tuch der Markise selbst (nur der Saum weht).

## Zusammenspiel
| | Antwort | Ansicht |
|---|---|---|
| Wetter | Der Wind ist vor dem Regen da. Regen vertreibt den Seenebel. Unter Dächern regnet es nicht | burg-sturm, nebel-sturm |
| Wind | Er selbst. Rauch, Fahnen, Wäsche, Korn, Regen und Wasser zeigen dieselbe Richtung | burg-sturm, korn-sturm |
| Jahreszeit | Pollen im Frühling, Laub im Herbst, Nebel das ganze Jahr | pollen, laub-sturm, seenebel |
| Uhrzeit | Nebel nach Sonnenaufgang und dünn am Abend, Pollen nur bei Tag | seenebel |
| Nachbarn | Schilf, Seerosen und Bäume stehen im Nebel, nicht davor. Laub verschwindet hinter Dächern. Tuch vor einem Pfosten weht nicht hindurch | seenebel, markise |

Kosten, `passe` in 2560x1664 im Gewitter, »Chip« je Bild. Alte und neue Shader in einem Lauf: Dorf 135,7 alt, 136,9 und 140,1 neu, Wald 171,7 alt, 170,6 und 173,7 neu, See 226,9 alt, 223,6 neu, also im Rauschen. Beide ganzen Fassungen in getrennten Läufen, je zwei, vom Startblick aus: im Mittel 207,5 alt, 211 neu. Eine Ursache für diese 2 % hat sich beim Tauschen der Shader nicht gefunden.

## Offen
- Himmel: die Wolken am Horizont ziehen in `himmel.gdshader` noch nach eigener Uhr. Vorschlag: `windweg` auch dort, das betrifft das Titelbild.
- Titelbild: Wind und Neigung sind zur Titelstunde anders als auf dem gemalten Bild. Vorschlag: `werkzeug/titelbild` nach dem Einfügen.
- Schatten von Säumen und Ladenschildern stehen still, der ferne Schattenkörper kennt sie nicht.
- Markise: das Tuch selbst bauscht sich nicht.
- Vogelscheuche: Die Hutkrempe steht still.
- Garnstränge am Handwerkerhaus und Lichterketten hängen still. Vorschlag: `pendel` wie bei den Wurstseilen.
- Schneewehen auf Boden und Eis sind fest nach Westwind gezeichnet. Für den Nordwestwind passt das ungefähr.
- `TIME` springt nach einer Stunde Spiel auf null, dann zucken Bäume und Tuch ein Bild lang. Was über `windweg` läuft, nicht.
