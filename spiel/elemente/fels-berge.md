# Fels und Berge

## Was es ist
Felsen zwischen Gras und Wald gehen am Talrand in die fernen Berge über.
Umfasst: `FELS`, `BLOCK`, `STEIN`, `berg`, `draussen`, `boden.gdshaderinc` und `berg.gdshader`.

## Wo im Code
- `landschaft/src/form.rs` formt mit `brocken` die Steine. `landschaft/src/kraut/saat.rs` verteilt sie am Hang.
- `landschaft/src/gelaende.rs` schließt mit `berg` und `draussen` den Horizont an die letzte Kachel an.
- `godot/natur/boden.gdshaderinc` legt die Schichten auf den Hang, `fels.gdshader` auf die Brocken und `berg.gdshader` auf die Ferne.

## Weitere Art hinzufügen
Für einen weiteren Stein die Form in `brocken` und die Verteilung in `saat.rs` aufeinander abstimmen. Den Übergang zwischen Fels und Wiese von beiden Seiten prüfen.

## Ansichten
```
westhang | bruecke-hand | uhr 1 11 1; trocken; warte 12; sicht -90 -3 90 43 .58
schicht  | bruecke-hand | uhr 1 11 1; trocken; warte 12; sicht -83 -23 25 22 .58
nah      | bruecke-hand | uhr 1 11 1; trocken; warte 12; sicht -90 5 90 10 .6
ecke     | bruecke-hand | uhr 1 11 1; trocken; warte 12; sicht -110 -110 45 90 .3
abend    | bruecke-hand | uhr 1 19 1; trocken; warte 12; sicht 35 -108 0 68 .19
nacht    | bruecke-hand | uhr 1 23 1; trocken; warte 12; sicht -114 0 90 65 .28
regen    | hand         | regen; warte 18; sicht 55 -53 15 19 .36
winter   | bruecke-hand | uhr 3 12 2; schnee 1 1; warte 18; sicht -108 3 90 67 .43
```

## Bewegung
Steine und Fels bleiben fest. Beim Zoomen geht die feinere Form in die gröbere über. An der Ecke treffen zwei Seiten des Bergrings zusammen.

## Zusammenspiel
| Wann | Beobachtung | Ansicht |
|---|---|---|
| Wetter | Die nassen Steine liegen zwischen Gras und Laub | regen |
| Wind | Halme bewegen sich zwischen den ruhenden Steinen | nah |
| Jahreszeit | Schnee bleibt auf Vorsprüngen liegen | winter |
| Uhrzeit | Schatten wandern über die Felswände | abend, nacht |
| Nachbarn | Fels, Wald und Berg schließen ohne Spalt aneinander an | ecke, westhang |

## Offen
Nichts.
