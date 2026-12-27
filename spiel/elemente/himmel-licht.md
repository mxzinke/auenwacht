# Himmel und Licht

## Was es ist
Der Himmel über dem Tal mit Sonne, Mond, Sternen und ziehenden Wolken, und das Licht, das von ihm auf alles fällt, zu jeder Stunde und in jedem Wetter.
Umfasst: `himmel.gdshader`, `spiegel.gdshaderinc`, `stand.gdshaderinc`, `mond.gdshaderinc`, `sonne.gdshaderinc`, `luftlicht.gdshaderinc`

## Wo im Code
- `landschaft/src/licht.rs`, `zeige()`: alles Licht aus Uhr, Jahr und Wetter. Sonne oder Mond ist eine Lampe (`richtung`, `strahl`), Himmelslicht rechnet `Himmel`, die Farbkurve `tonung()`. Wo der Mond steht, sagt `mondbahn()`, wie viel Wolken, `bewoelkt()`. Den Weg des Lichts beschreibt `docs/ARCHITEKTUR.md`.
- `godot/natur/himmel.gdshader`: was man vom Himmel sieht. `ballen()` sind die Wolken, `sterne()` das Sternenzelt. Alle Werte gibt `licht.rs` mit `am_himmel` hinein. Er kennt zwei Richtungen mehr als der Rest: `sonne` und `mond` sagen, wo sie wirklich stehen, `sonnenlicht` nur, woher das Licht kommt. Die Sonne geht unter, ihr Licht bleibt dabei 7 Grad über dem Boden, sonst liefen die Schatten durchs ganze Tal.
- `himmelsbild()` in `spiegel.gdshaderinc`: derselbe Himmel, einfacher gemalt, für See, Bach und Pfützen.
- `TRUEB` in `stand.gdshaderinc`: wie dicht die graue Decke bei Regen und Schneefall ist. Wer glitzert oder einen Wolkenschatten zeigt, nimmt es mal `1.-TRUEB`.
- Wolkenschatten auf Wiese, Halm und Baum: `wolkenschatten()` in `wiese.gdshaderinc`, dieselbe Zeile noch einmal in `baum.gdshaderinc`.

## Weitere Art hinzufügen
- Andere Farben einer Stunde: die Zeilen `oben`, `rand`, `mitte` (Himmel), `licht`, `grund` (Wolken) in `fragment()`. Danach »abend« und »morgen« ansehen, dazu das Wasser am See.
- Mehr oder weniger Wolken: `schoen` in `bewoelkt()`. Größere: die Zahlen hinter `q*` in `ballen()`.
- Etwas Neues am Himmel (Komet, Zugvögel, Nordlicht): eine Farbe, die in `fragment()` vor der grauen Decke dazukommt. Steht es bei den Sternen, gehört es in `sterne()`, dann dreht es sich mit.
- Nie `pow` oder `sqrt` aus etwas, das unter null fallen kann: Ein ungültiger Punkt wird im Glühen zum schwarzen Fleck. Das ist hier passiert, genau gegenüber der Sonne.

## Ansichten
```
mittag    | wind | uhr 1 11 1; trocken; warte 12; sicht 0 0 0 30 -.3 32
abend     | wind | uhr 1 19.4 1; trocken; warte 12; sicht 0 0 80 30 -.3 32
sterne    | wind | uhr 1 20.4 1; trocken; warte 12; sicht 0 0 80 30 -.3 32
mond      | wind | uhr 1 22 1; trocken; warte 12; sicht 0 0 0 30 -.55 32; sicht 0 0 160 30 -.55 32
morgen    | wind | uhr 1 5.4 1; trocken; warte 12; sicht 0 0 270 30 -.3 32
gewitter  | wind | uhr 1 8 1; gewitter; warte 12; sicht 0 0 90 30 -.3 32
schnee    | wind | uhr 3 9 1; schneefall; warte 12; sicht 0 0 90 30 -.3 32
dorfnacht | wind | uhr 1 22 1; trocken; warte 12; sicht 0 -17 20 60 .6
dorfschnee | wind | uhr 3 12 2; schneefall; warte 12; sicht 0 -17 20 60 .6
see       | wind | uhr 1 19.4 1; trocken; warte 12; sicht 60 30 90 40 .25
seenacht  | wind | uhr 1 22 1; trocken; warte 12; sicht 60 30 180 40 .25
```
NEIG unter null blickt nach oben, so weit kippt die Kamera im Spiel nicht. Dort sieht man Himmel nur flach über dem Wald, wenn man tief unten nach außen schaut.

## Bewegung
- Wolken ziehen mit dem Wind des Tages (`zug`), im Sturm dreimal so schnell, und gehen dabei langsam in andere über.
- Sterne drehen sich in einem Tag einmal um den Pol im Norden, die hellsten funkeln.
- Der Mond wandert in der Nacht von Süden nach Westen, die Schatten mit ihm. In der Dämmerung tauschen Sonne und Mond die Lampe, während keiner von beiden scheint: Kein Schatten springt.
- Ein Blitz erhellt die Wolken um ihn herum.

## Zusammenspiel
| | Antwort | Ansicht |
|---|---|---|
| Wetter | Vor dem Regen ziehen anderthalb Stunden lang Wolken auf. Bei Regen und Schneefall liegt eine graue Decke darüber, ohne Sonne, Mond, Sterne, Glitzern und harte Schatten. Regen ist dunkler als Schneefall | gewitter, schnee, dorfschnee |
| Wind | treibt Wolken und ihre Schatten | mittag |
| Jahreszeit | Tage sind im Sommer 14,7 Stunden lang, im Winter 10,7. Die Wintersonne steht tiefer, der Wintermond höher. Im Sommer geht die Sonne im Nordwesten unter | dorfschnee |
| Uhrzeit | Morgens und abends glüht der Himmel auf der Seite der Sonne, gegenüber wird er violett. Dann kommen nach und nach die Sterne | abend, sterne, morgen, mond |
| Nachbarn | See, Bach und Pfützen spiegeln denselben Himmel, Sonne und Mond legen eine Lichtstraße genau unter sich. Häuser und Leute nehmen Richtung und Farbe aus denselben Zahlen | see, seenacht |

Kosten, `passe` in 2560x1664 auf dem Entwicklungsrechner, Chip je Bild, mehr als die Hälfte des Bildes Himmel: vorher 197 ms am Tag und 213 ms in der Nacht, jetzt 199 und 213 ms. Das liegt in der Streuung.

## Offen
- `zug` in `licht.rs`: Der Zweig `element/wind-nebel` summiert den Wind schon selbst (`windweg`). Nach dem Einfügen `zug` durch `-windweg*.025` im Shader ersetzen, dann ziehen Wolken und ihre Schatten nach derselben Zahl.
- Wolkenschatten fallen auf Wiese, Weg, Fels und Wald, nicht auf Häuser, Leute und Waren. Bei höchstens 20 Prozent dunkler fällt es kaum auf. Vorschlag: einmal je Ecke in `SONNENWAERTS` nachschlagen.
- Die Wolken am Himmel, ihre Schatten und die im See sind drei verschiedene Muster. Man sieht sie nie zugleich so, dass man vergleichen könnte.
- Die Sonne geht auch im Hochsommer südlich von Osten auf, obwohl sie im Nordwesten untergeht. Das bleibt so: Von Nordosten lägen morgens alle Fronten im Schatten, auf die man blickt (angesehen und verworfen).
- Der Mond ist jede Nacht fast voll. Phasen hießen dunkle Nächte, das wäre eine Entscheidung fürs Spiel.
- `werkzeug/titelbild`: Die gemalte Titelnacht hat noch den alten Mond im Nordwesten. Beim Überblenden ist längst Tag, es springt nichts. Beim nächsten Malen kommt der neue von selbst.
