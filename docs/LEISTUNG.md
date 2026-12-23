# Leistung und Fotostudio

## Fotostudio

Nach `npm ci` und `npm run wasm` den Entwicklungsserver mit `npx vite --port 5201` starten. Chromium aus Playwright oder unter `/usr/bin/chromium` genügt. Im zweiten Terminal im Projektordner starten.

```sh
mkdir -p .local
DRAFT=1 node scripts/studio.mjs .local/bild- street people
PORT=5201 Q=royal node scripts/studio.mjs .local/detail- -
```

Im zweiten Fall bleibt Chromium ohne laufende Spielschleife offen. Pro Zeile einen Namen wie `street`, `town`, `lake`, `rain`, `castle`, `village` oder ein JSON-Objekt eingeben. `quit` beendet die Sitzung. Bei Quellcodeänderungen neu starten. Der Spielstand bleibt einschließlich Befehlen und Tick erhalten, bis der Dateiname wechselt oder `reload:true` gesetzt ist.

```json
{"name":"tor","at":[-7.5,-10.9],"d":15,"yaw":0.2,"tilt":0.4,"crop":[320,150,480,320]}
```

`run` führt vor dem Bild ein Stück JavaScript in der Seite aus, etwa um Betriebe in die Malkopie des Spielstands zu stellen oder die Kamera auf ein Feld zu richten. `W` und `H` bestimmen das volle Bild (1280 × 800), `CROP=x,y,w,h` in dessen Pixeln begrenzt schon die Kamera. Effekte am Rand und die Spiegelung können abweichen. Für Vergleiche das Vollbild nutzen. `DRAFT=1` wählt 640 × 400 und normal. Sonst gilt königlich, jeweils mit Klarheit 1. `Q`, `PLATES` und `CHROMIUM` überschreiben Stufe, Motive und Browser. Für `ui:true` das volle Bild verwenden. `submit` misst die Übergabe an die Grafik, `read` das Warten auf sie samt PNG-Kodierung, jeweils in ms. Ohne `GPU` malt der Prozessor. Das erste Bild dauert dann ein bis drei Minuten.

## Auf dem Gerät

Die Spieladresse mit `?probe` öffnet die Leistungsprobe, in den Einstellungen heißt sie **Bild messen**. Sie zeigt acht Kamerafahrten je Stufe mit dem Renderer, den Figuren, Bäumen und Jahreszeiten des Spiels, jeweils 0,6 s Vorlauf und 4,5 s Messzeit. Fensterwechsel und Größenänderungen starten die laufende Messung neu. Der kopierbare Bericht enthält Grafikchip, Pixelmaße, mittlere Bildzeit, P95, P99, die Zahl der Intervalle über 50 ms und, wo der Browser es erlaubt, die Zeit der Grafikkarte je Durchgang. Simulation, Netz und Spieloberfläche sind aus. Die Probe versendet nichts und speichert nur ihre Empfehlung.

Ohne Probe entscheidet beim ersten Start ein kurzer Rechentest (`effort` in `src/world/device.ts`), welche Stufe das Gerät bei seiner Pixelzahl schafft. Danach ändert das Spiel weder Stufe noch Schärfe von selbst. Königlich zeichnet jeden Bildpunkt, die anderen Stufen zeichnen 86, 72 und 60 % je Seite und sammeln den Rest über mehrere Bilder.

Wie oft gemalt wird, regelt `src/cadence.ts`. Während einer Eingabe, einer Kamerafahrt oder eines Gefechts gilt die Rate des Bildschirms. In Pause und nach längerer Ruhe sinkt sie, auf Akku früher.

## Grafikzeit messen

```sh
npx vite --port 5201
Q=royal VIEWS=Stadt,Gasse node scripts/gpu.mjs .local/gpu-
```

`scripts/gpu.mjs` liest die Zeitstempel der Grafikkarte und nennt die Kosten jedes Durchgangs, dazu Zeichenaufrufe, Dreiecke und Speicher. `PROFILE=1` zeigt, wo der Prozessor seine Zeit lässt, `PAN=6` bewegt die Kamera, `SHOT=1` legt Bilder ab, `PIXELS=2.07` hält die gezeichneten Megapixel fest. Unter Linux ohne Fenster braucht Chromium manchmal Hilfe, um die Karte zu finden. `GPU=<Bibliothek>` lädt dafür etwas vor.

### Intel HD Graphics P530

Eine schwache Prozessorgrafik von 2015, 1920 × 1080, bewegte Szene bei stehender Kamera. Stadt meint 150 Häuser, 200 Mauerstücke und über 600 Leute. Bildzeit in ms:

| Motiv | Schlicht | Fein | Prächtig | Königlich |
| --- | --- | --- | --- | --- |
| Dorf | 21 | 28 | 42 | 68 |
| Stadt | 27 | 38 | 57 | 72 |
| Gasse | 31 | 38 | 57 | 74 |
| Wald | 23 | 32 | 49 | 70 |
| See | 26 | 37 | 53 | 75 |
| Angriff | 27 | 36 | 57 | 81 |
| Tiefschnee | 37 | 36 | 53 | 74 |

Auf dem Rechner liefen nebenher andere Arbeiten, einzelne Werte schwanken um etwa 10 %.

### Was dort zählt

- Eckpunkte und die Größe voller Bildflächen kosten am meisten. Darum sind Eckpunktdaten klein gepackt, und nach dem Licht folgen nur zwei volle Durchgänge (`src/world/passes.ts`).
- Halme rechnet und siebt ein Rechenschatten (`src/world/turf.ts`). Gezeichnet wird, was im Bild steht.
- Ein Tiefenbild vorab spart auf gewöhnlichen Karten rund 10 ms. Chips, die in Kacheln malen (Apple, Handys, Tablets), verdecken selbst und lassen es aus.
- Halb so genaue Zahlen (`f16`) beschleunigen die vollen Durchgänge um rund ein Viertel, wo die Karte sie kann.
- Rechenschatten mit eigenem Arbeitsspeicher waren hier langsamer als gewöhnliche Durchgänge.

## Leute bei der Arbeit

`node scripts/crowd.mjs` (Vite auf `PORT`) misst die Prozessorzeit von `people.update`, also aller Leute, Tiere und ihrer Teile, je Bild und zählt die Instanzen, die sie der Grafik übergeben. Gemessen wird nur zur Arbeitszeit (8 bis 14 Uhr nach `sunlight.ts`) über vier Tage und damit an mehreren Stellen des Feldjahres: nah am Hof (6 m), in der Gasse (13 m) und über der ganzen Stadt (78 m), jeweils in „Die fünf Siegel“ und in der Probestadt mit 150 Häusern. Vor jedem Bild wartet das Skript, bis die Grafik fertig ist, sonst misst es den Software-Renderer mit.

Alltag mit Feldjahr und Berufsrunden gegenüber dem Stand davor, Mittel aus zwei abwechselnden Läufen mit je 30 Bildern, Software-Grafik in einer VM mit zwei Kernen. Die Werte schwanken um etwa 20 %:

| Ansicht | vorher ms | nachher ms | Instanzen vorher | nachher |
| --- | --- | --- | --- | --- |
| Fünf Siegel, Hof 6 m | 4,5 | 5,8 | 27 | 31 |
| Fünf Siegel, Gasse 13 m | 7,3 | 3,9 | 82 | 83 |
| Fünf Siegel, Stadt 78 m | 3,2 | 2,9 | 136 | 136 |
| 150 Häuser, Hof 6 m | 5,5 | 5,0 | 129 | 132 |
| 150 Häuser, Gasse 13 m | 9,9 | 7,9 | 257 | 259 |
| 150 Häuser, Stadt 78 m | 18,3 | 17,4 | 1180 | 1181 |

Nah am Hof kosten Knecht, Magd, Bauer und Ochse rund 1 ms mehr; das Profil zeigt `farmstead` mit etwa 1 ms je Bild samt den drei Figuren. In Gasse und Stadt liegt der Unterschied innerhalb der Schwankung; nachts und im Regen arbeitet ohnehin weniger Volk im Freien. Werkzeuge, Ofen, Trog und Brett zeichnet nur, wer näher als die feine Grenze (`finery`) steht. Das Feld selbst rechnet der Wiesenschatten: je Halm drei Kalenderabfragen im Eckpunkt, kein neuer Durchgang und keine neue Textur.

## Dauerprobe im Spiel

Nach dem WASM-Bau startet `node scripts/endurance.mjs years` einmalig Vite und Chromium mit einem eigenen Speicher. Der zweite Parameter ist optional der JSON-Ausgabepfad, sonst gilt `.local/endurance-<Modus>.json`. Nacheinander ausführen.

| Modus | Ablauf |
| --- | --- |
| `years` | Vier Jahre in „Die letzte Saat“ mit Kamerafahrten, Wetter, Bränden und Angriffen. Jährlich einen Mauerring bauen, ein Stück anklicken, alles abreißen und auf den Worker warten. `YEARS` ändert die Dauer. |
| `input` | Zwei Stunden beschleunigte Spielzeit mit Maus, Rad, Tasten, Menüs, Fenstergrößen und Tabwechsel. `GAME_SECONDS` und `SEED` ändern Dauer und Zufallsfolge. Falls Chromium beim Einfrieren die Sichtbarkeit beibehält, simuliert das Skript zusätzlich den Sichtbarkeitswechsel. |
| `dense` | Je 720 Eingaben mit drei festen Startwerten bei 900 × 600. Tastatur, Mausrad und HUD im Dokument, echte Mausklicks zwischen den Gruppen, Tempo, Mauerbau und Abriss, Grafikwechsel, Speichern und Laden. Die Uhr muss zwischen den Gruppen vorankommen, sofern weder Buch noch Pause sie anhalten. |
| `wear` | Steinkreis mit 60 Stücken. 13 Stücke samt Tor anknacksen, durchbrechen und ausbessern. Prüft den Tausch ohne Landschaftsauftrag und sämtliche Trefferflächen. `FALLBACK=1` beendet den Worker vor dem Schaden. |
| `pace` | Bei 1× und 4× jeweils einen Jahreszeitenwechsel und eine automatische Sicherung mit laufender Uhr über mindestens 60 Bilder beobachten. Der Vorlauf darf springen. |
| `old` | Beide Chroniken aus 0.3 jeweils ein Jahr weiterspielen. |
| `reload` | Zwanzigmal dieselbe Partie laden. Noch vor dem ersten Zug darf keine frühere Welt mehr erreichbar sein. `LOADS` ändert die Zahl der Durchgänge. |
| `device` | Die Grafik verlieren und wiederherstellen. Sicherung, Spieluhr und Fehler prüfen. `RASTER=1` prüft zusätzlich den Bildinhalt und speichert zwei PNGs. Mit `RELOAD=1` bleibt die Karte verloren, und der Test prüft den automatischen Neustart aus der Sicherung. |

Die Probe läuft auf Stufe `low` (änderbar mit `Q`). Ohne `RASTER=1` malt das Spiel nichts. Hauptthread und Landschaftsworker melden nach erzwungener Speicherbereinigung V8-Heap und externen Pufferspeicher in KiB. `gpu` zählt erzeugte Puffer und Texturen abzüglich der Freigaben, `reachable` nur die danach noch erreichbaren. `tasks.max` erfasst die längste Aufgabe des Hauptthreads ab 50 ms, inklusive der beschleunigten Simulationsschritte mit bis zu 400 Ticks. Die Werte sind keine Bildzeiten.

`PROFILE=1 LOADS=1 node scripts/endurance.mjs reload .local/laden` schreibt für Start und Neuladen je ein V8-Profil (`.cpuprofile`) sowie die langen Aufgaben, Ladephasen und Aufrufe der Grafik (`.json`).

## Ohne Bild

Regeln, Seiten und Speicher brauchen kein Bild. Steht `auenwacht.blind` im lokalen Speicher, übersetzt der Renderer alle Farben, zeichnet aber nichts. So laufen die Playwright-Proben auch ohne Grafikkarte zügig.
