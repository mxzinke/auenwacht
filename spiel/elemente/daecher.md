# Dächer

## Was es ist
Geschwungene Dächer aus Ziegeln, Schindeln oder Reet, die an der Traufe auslaufen, mit First, Ortgang, Gauben, gemauertem Schornstein, Bleiblech in Kehlen und um den Schornstein, runde Turmhauben mit Dachknauf und Wetterhahn, im Winter Schneewülste und Eiszapfen.
Umfasst: `Stoff::Ziegel`, `Stoff::Schindel`, `Stoff::Stroh`, `schneesaum.gdshader`, `Werk::windfahne`.

## Wo im Code
- `zimmerei/src/dach.rs`: eine Fläche für alles (`Dach`). `decke` deckt, `Feld::legen` legt die Platten, `kante` ist die dicke Kante einer Platte, `ortgang`, `reiter` (First), `kragen` (Blei um den Schornstein), `kehlen` (Blei an der Gaube). `hoch(x, z, hub)` sagt, wie hoch das Dach irgendwo ist.
- `zimmerei/src/reet.rs`: Reet. `seite` (Lagen), `borte` (Rolle am Ortgang), `first` (Haube mit Ruten und Kreuzhölzern), `fell` macht aus Punkten eine weiche Haut.
- `zimmerei/src/turm.rs`: `haut` deckt alles Runde, `kegel`, `sparren`. Auch für Burg, Ecktürme, Mühle, Brunnen und Kirche.
- `zimmerei/src/haus.rs`: `giebel` und `gaube`. `zimmerei/src/dorf.rs`: `kamin`. `zimmerei/src/wetterhahn.rs`: der Hahn.
- `zimmerei/src/schnee.rs`: `saum` sucht die offenen Dachkanten der fernen Form und legt Wulst und Zapfen darauf. Am Ortgang verbindet `kanten` die Lagen zu einem Stück, unter der Firsthaube bleibt es frei. Dazu `godot/shader/schneesaum.gdshader`.
- `godot/shader/haus.gdshader`: Nässe, Schnee, Reif, Licht auf First und Kanten, das Drehen des Hahns (`UV.x < -900` auf Eisen).
- `HALT` in `godot/natur/schnee.gdshaderinc`: wie leicht Schnee abrutscht, für Dach und Wulst dieselbe Zahl.
- `zimmerei/src/dachdecker.rs`: Leiter und Kniestellen. Die Regeln haben davon eine Tafel (`regeln/src/bauen/dach.rs`), die Probe `das_dach_steht_wie_gezeichnet` vergleicht und druckt sie neu. Eine geänderte Tafel verschiebt den ganzen Spielverlauf und kippt die Proben in `folgsam.rs`. Bei Reet darf das Bild deshalb bis 0,35 m abweichen, `klettern` (`bild/src/leute/klettern.rs`) gleicht es beim Absteigen aus.
- `bild/src/formen.rs`: `ziegelkoerper` lässt die kurzen Kanten ab 34 m weg und verlässt sich auf die Reihenfolge der Ecken: Platte (6), dann die Kanten.

## Weitere Art hinzufügen
Eine Zeile in `sorte()` (`dach.rs`): Reihe, Breite, Dicke, abgeschnittene Ecke, Unordnung. Ein neuer Stoff braucht dazu eine Lage in `schicht()` (`bild/src/formen.rs`) und in den drei Abfragen `uv.z==4. || uv.z==5. || uv.z==8.` im Hausshader. Danach `ziegel`, `spiel` und `winter` ansehen. Etwas Neues, das sich in den Wind dreht: mit `w.windfahne(stift, …)` bauen, Blick nach +X.

## Ansichten
```
ziegel     | hand | uhr 1 11 1; trocken; warte 12; am 282 0.6 1.7 330 2.5 .5 2.9
reet       | hand | uhr 1 11 1; trocken; warte 12; am 45 0 0 60 10 .5 4.1
gaube      | hand | uhr 1 11 1; trocken; warte 12; am 6 0 0 120 9 .6 5.1
turm       | hand | uhr 1 11 1; trocken; warte 12; am 187 2.2 2.6 30 9 .5 6.1
spiel      | hand | uhr 1 11 1; trocken; warte 12; am 45 0 0 60 34 .6
hahn       | hand | uhr 1 11 1; trocken; wind 1 90; warte 12; am 197 0 0 30 7 .25 13.1
gewitter   | hand | uhr 1 8 1; gewitter; warte 12; am 69 0 0 30 12 .5 6.1
winter     | winter | uhr 3 11 2; trocken; warte 12; am 101 0 0 30 12 .5 5.1
```

## Bewegung
Der Wetterhahn steht im Wind, zuckt in Böen und pendelt bei Flaute (Vertex-Teil von `haus.gdshader`). Rauch und tropfendes Regenwasser gehören den Teilchen (`rauch.gdshader`, `wirkung.rs`). Sonst steht ein Dach still. Der Schatten des Hahns dreht sich nicht mit, das fällt nicht auf.

## Zusammenspiel
| | Antwort | Ansicht |
|---|---|---|
| Wetter | Nass wird Ton tiefer und röter und glänzt flach, von der untersten Traufe tropft es. Schnee liegt zuerst auf der Wetterseite und auf den Kanten, rutscht fleckweise ab, und wo er abgerutscht ist, hängt auch kein Wulst und kein Zapfen. Am warmen Schornstein liegt er dünner | gewitter, winter |
| Wind | dreht den Hahn. Schnee sammelt sich auf der Seite nach Nordwest | hahn, winter |
| Jahreszeit | Raureif und Schnee nach `schnee`, sonst keine | winter |
| Uhrzeit | Abends glüht der First gegen das Licht, nachts fangen Kanten und First das Himmelslicht | zustaende |
| Nachbarn | Steht einer nah, wird der Überstand gekürzt (`Bau::schmiege`), Wulst und Blei gehen mit | spiel, winter |

Kosten, gemessen mit `passe` bei 2560x1664 gegen den Stand davor, Stand `hand`: »Dicht« 37,3 statt 37,1 ms nah, 47,5 statt 47,2 aus 40 m, 53,9 statt 53,6 aus 62 m. Winter 47,5 statt 47,7, 59,0 statt 58,1, 68,7 statt 67,4. Der Schneesaum allein war nicht messbar. Beim Einfügen noch einmal im Winter gegen den Stand ohne diese Dächer, »Chip«, acht Spiele nebenher: 96 statt 98 bis 99 ms nah, 122 statt 115 bis 118 aus 40 m, 129 statt 129 bis 133 aus 62 m, kein klarer Unterschied.

## Offen
- Wo der Schnee am Ortgang anfängt, läuft der Wulst aus nächster Nähe in eine lange Spitze aus (`da` in `schneesaum.gdshader`, eine Ecke alle 0,45 m). Vorschlag: am Anfang rund abschließen.
- Die runden Hauben haben wenige, große Ziegel, zwischen zweien bleibt aus nächster Nähe ein Spalt. Mehr Ziegel sprengen die Grenze der Burg (119000 Dreiecke, `burg_waechst_am_selben_ort`). Vorschlag: die Platten auf runden Dächern leicht wölben statt teilen.
- Rauch treibt zu einem Teil immer in dieselbe Richtung (+X, etwas +Z), auch gegen den Wind: feste Schwerkraft in `bild/src/haeuser/rauch.rs`. Sie auf null zu setzen, genügt. Danach die Bildrate im Winter messen, denn eine Fahne vor der Kamera kostet allein bis zu 10 ms.
- Regenwasser tropft nur von der untersten Traufe, nicht von Gauben und Vordächern (`traufe` in `haeuser/form.rs`).
- Bei halbem Schnee ist das Dach je nach Fleck fast leer oder fast voll, dazwischen gibt es wenig. Das ist Absicht, sonst wird rotes Dach lila.
