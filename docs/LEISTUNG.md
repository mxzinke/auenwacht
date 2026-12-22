# Leistung und Fotostudio

Nach `npm ci` und `npm run wasm` den Entwicklungsserver mit `npx vite --port 5201` starten. Ein zweites Terminal im Projektordner genügt.

```sh
DRAFT=1 node scripts/studio.mjs .helfer/bild- street people
PORT=5201 Q=royal node scripts/studio.mjs .helfer/detail- -
```

Im zweiten Fall bleibt Chromium ohne laufende Spielschleife offen. Pro Zeile einen Namen wie `street`, `town`, `lake`, `rain`, `castle`, `village` oder ein JSON-Objekt eingeben. `quit` beendet die Sitzung. Bei Quellcodeänderungen neu starten. Der Spielstand bleibt einschließlich Befehlen und Tick erhalten, bis der Dateiname wechselt oder `reload:true` gesetzt ist.

```json
{"name":"tor","at":[-7.5,-10.9],"d":15,"yaw":0.2,"tilt":0.4,"crop":[320,150,480,320]}
```

`W` und `H` bestimmen das volle Bild (1280 × 800), `CROP=x,y,w,h` in dessen Pixeln begrenzt schon die Kamera. Effekte am Rand und die Spiegelung können abweichen. Für Vergleiche das Vollbild nutzen. `DRAFT=1` wählt 640 × 400 und normal. Sonst gilt königlich, jeweils mit Klarheit 1. `Q`, `PLATES` und `CHROMIUM` überschreiben Stufe, Motive und Browser. Für `ui:true` das volle Bild verwenden. `submit` misst Übergabe an WebGL, `read` das Warten auf die Grafik samt PNG-Kodierung, jeweils in ms.
