# Laubbäume

## Was es ist
Buche, Eiche und Birke im Tal und auf den Bergen, vom Setzling bis zum Stumpf: Wurzeln greifen in den Boden, im Frühling treibt die Krone Blatt für Blatt aus, im Herbst färbt sich jeder Baum anders, im Winter steht er kahl mit Schnee auf den Ästen. Unter den Buchen blüht hier und da eine Wildkirsche. Gefällt stürzt der Baum, wirft beim Aufschlag Laub und Staub, wird Ast für Ast kahl und lässt einen Stumpf stehen, der ergraut und einsinkt.
Umfasst: `Natur::Laub`, `form.rs`, `wald.rs`, `baum.gdshaderinc`, `pflanze.gdshader`, `schatten.gdshader`.

## Wo im Code
- Form: `baum(art, variante, stufe)` in `landschaft/src/form.rs`, die Liste der Stufen steht darüber. Stamm `stamm` entlang `linie`, Füße `wurzelfuss`, Laub `krone`, Äste `winterkrone`, Zweige `reis`. Drei Varianten je Art.
- Es ist aus jeder Ferne **derselbe** Baum: Jede Stufe hat am Ende ihrer Strecke (`WANDEL`, `WEITAB`, `WEITER`, gleich in Formen und Shader) die Gestalt der nächsten. Wer an den Ästen dreht, prüft das mit »Ferne« unten.
- Wer wann was trägt: `zustand` in `landschaft/src/wald.rs` (Laub, kahl, Laub an echten Zweigen), Schatten `schattennetz`, Fallen `sturz`, Entasten `entastet`, Stümpfe `stuempfe`. Farbe und Zufall eines Baumes hängen an seinem Ort. Liegt oder reist er, sagt ihm `eigenart` die alte Nummer.
- Shader: `godot/natur/baum.gdshaderinc` rechnet Austrieb, Farbe, Laubfall, Wind und das Entasten, `pflanze.gdshader` malt Rinde, Blatt und Schnee, `schatten.gdshader` den Schatten.
- Aufschlag: `Luft::zeige` in `luft.rs`, Zweige 2 und 3 in `luft.gdshader`.

## Weitere Art hinzufügen
Eine Farbe: zwei Einträge in `HERBSTFARBEN`. Eine Art: Höhe und Breite in `HOCH` und `BREIT`, ihr Zweig in `baum` und eine eigene Zahl im Alpha der Blattfarbe (Buche .28, Eiche .32, Birke .36), daran erkennt der Shader die Art. Danach `austrieb`, `herbst`, `winter` und die Ferne ansehen, dann die Proben in `landschaft`: Sie zählen die Dreiecke und vergleichen die fernen Stufen.

## Ansichten
```
fuss      | baeume | uhr 1 11 1; trocken; warte 30; sicht -63 -10 26 9 .25
austrieb  | baeume | uhr 0 13 1; trocken; warte 30; sicht -63 -10 26 26 .3
bluete    | baeume | uhr 0 12 2; trocken; warte 30; sicht -63 -10 26 26 .3
herbst    | baeume | uhr 2 10 3; trocken; warte 30; sicht -63 -10 26 26 .3
laubfall  | baeume | uhr 2 12 5; trocken; warte 60; sicht -63 -10 26 20 .3
winter    | baeume | uhr 3 11 1; warte 30; sicht -63 -10 26 20 .3
regen     | baeume | uhr 1 8 1; regen; warte 40; sicht -63 -10 26 14 .3
nacht     | baeume | uhr 1 23.5 1; trocken; warte 30; sicht -63 -10 26 26 .3
gefaellt  | baeume | uhr 3 11 1; warte 30; sicht -66 -38 10 24 .35
stuempfe  | baeume | uhr 1 11 1; trocken; warte 30; sicht -61 -50 10 8 .5
wald      | baeume | uhr 2 12 3; trocken; warte 60; sicht -30 -60 160 50 .5
land      | baeume | uhr 0 13 1; trocken; warte 60; sicht -30 -60 160 275 .5
```
Den Stand macht `python3 baeume.py` in `~/.cache/auenwacht-ablage/briefe/staende`: eine freie Wiese mit jeder Art, jedem Alter, jedem Schritt des Fällens. `baeume-fall` daneben ist dieselbe Wiese, in der drei Bäume gerade zu kippen anfangen.
Ferne: `starr 1; foto a.png; baeume 40 90; foto b.png` (dazu weit weg `baeume 22 58 900 990`) muss zweimal dasselbe Bild geben.

## Bewegung
- Im Wind gibt der Baum als Ganzes nach, oben mehr, dann jeder Ast, dann die Blätter. Zweige und Laub gehen miteinander.
- Austrieb und Laubfall laufen über zwei Tage, ein Baum früher als der andere, ein Blatt früher als das nächste.
- Der Fall dauert knapp zwei Sekunden und wird schneller. Danach fliegen Blätter vom Rücken der Krone, Staub rollt zu beiden Seiten. Im Winter sind es Zweigstücke und Schnee, bei Nadelbäumen Nadeln.
- Beim Entasten fallen die Äste neben den Stamm und verrotten.
- Absichtlich still: Stümpfe. Nichts wird für die Kamera kleiner oder durchsichtig.

## Zusammenspiel
| | Antwort | Ansicht |
|---|---|---|
| Wetter | Nasse Rinde und Schnittflächen werden dunkel, Schnee liegt oben auf Ästen, Stamm und Stumpf | regen, winter, gefaellt |
| Wind | Biegt sich mit den Böen, siehe Blatt Wind und Nebel. Sein Laub zieht mit | laubfall |
| Jahreszeit | Kahl, junges Grün, Blüte der Wildkirsche, Sommer, Farbe je Baum, kahl. Der Schatten ist der von Ästen, bis das Laub halb offen ist | austrieb, bluete, herbst, laubfall, winter |
| Uhrzeit | Licht scheint durch die Blätter, Äste im Schatten behalten bei Tag etwas Himmelslicht, nachts nicht | nacht |
| Nachbarn | Der neue Baum steht neben dem alten Stumpf. Die Berge treiben und färben sich mit dem Tal | stuempfe, land |

Kosten, `passe` in 2560x1664 auf der Wiese aus `baeume`, »Chip« je Bild in ms, alter und neuer Stand zweimal im Wechsel bei sechs Spielen nebenher: Sommer 143 und 135 alt, 137 neu, Winter 139 und 149 alt, 143 neu, Frühling 141 und 145 alt, 146 und 152 neu, Wald von schräg oben 193 und 183 alt, 190 und 196 neu, also in der Streuung. Teurer ist nur der weite Blick übers Land am ersten Frühlingstag: 174 und 171 alt, 192 und 195 neu. Vorher standen dort Stämme ohne Äste. Er kostet damit so viel wie im Sommergrün (203), Herbst (201) und Winter (204).

## Offen
- Gefällter Stamm: Wo die Axt war, wird er auf die Dicke der Ware geschält (`holzdicke` in `wald.rs`, 17 cm halb), bei einer Eiche von 46 cm sieht das nach viel Verlust aus. Vorschlag: Ware und Stamm der Eiche dicker, das trifft auch Säge und Karren.
- Schatten stehender Bäume wiegen sich nicht mit. Das zu ändern hieße, die Schatten jedes Bild neu zu malen.
- Titelbild: Es zeigt noch die alten Bäume. Vorschlag: nach dem Einfügen `werkzeug/titelbild`.
- Büsche wirken nachts bläulicher als die Kronen darüber (`kraut.gdshader`), gehört ins Blatt der Büsche.
