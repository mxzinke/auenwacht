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

`W` und `H` bestimmen das volle Bild (1280 × 800), `CROP=x,y,w,h` in dessen Pixeln begrenzt schon die Kamera. Effekte am Rand und die Spiegelung können abweichen. Für Vergleiche das Vollbild nutzen. `DRAFT=1` wählt 640 × 400 und normal. Sonst gilt königlich, jeweils mit Klarheit 1. `Q`, `PLATES` und `CHROMIUM` überschreiben Stufe, Motive und Browser. Für `ui:true` das volle Bild verwenden. `submit` misst Übergabe an WebGL, `read` das Warten auf die Grafik samt PNG-Kodierung, jeweils in ms.

## Auf dem Gerät

Die Spieladresse mit `?probe` öffnet die Leistungsprobe, in den Einstellungen heißt sie **Bild messen**. Sie zeigt acht Kamerafahrten je Stufe mit dem Renderer, den Figuren, Bäumen und Jahreszeiten des Spiels, jeweils 0,6 s Vorlauf und 4,5 s Messzeit. Fensterwechsel und Größenänderungen starten die laufende Messung neu. Der kopierbare Bericht enthält Grafikchip, Pixelmaße, mittlere Bildzeit, P95, P99 und die Zahl der Intervalle über 50 ms. Simulation, Netz und Spieloberfläche sind aus. Die Probe versendet nichts und speichert nur ihre Empfehlung.

Ohne Probe entscheidet beim ersten Start ein kurzer Rechentest (`effort` in `src/world/device.ts`), welche Stufe das Gerät bei seiner Pixelzahl schafft. Danach regelt `pace.ts` die Schärfe nach der gemessenen Bildzeit. Auf Bildschirmen mit 120 Hz gibt sie bis auf 80 % je Achse nach, wenn das dafür doppelt so viele Bilder bringt, und nimmt die Schärfe zurück, wenn es nichts nützt. Eine manuelle Wahl der Stufe geht vor.

### Gemessen auf Intel HD Graphics P530

Eine schwache Prozessorgrafik von 2015, volles Bild 1920 × 1080, bewegte Szene bei stehender Kamera, Ausgabe 0.5.0. Bildzeit in ms:

| Motiv | Schlicht | Fein | Prächtig | Königlich |
| --- | --- | --- | --- | --- |
| Dorf | 17 | 25 | 35 | 51 |
| Stadt | 24 | 32 | 43 | 56 |
| Gasse | 24 | 31 | 40 | 49 |
| Wald | 19 | 26 | 35 | 49 |
| See | 24 | 30 | 42 | 55 |

Im Spiel gibt `pace.ts` dazu Bildpunkte ab, diese Messung hält sie fest. Aufnehmen mit `Q=normal VIEWS=Stadt PIXELS=2.07 node scripts/gpu.mjs .local/gpu-`. Auf dem Messrechner liefen nebenher andere Arbeiten, einzelne Werte schwanken um etwa 10 %.

## Erste Messung · Vergleichsbasis vor den Fernmodellen

`PORT=5201 EVENTS=1 node scripts/census.mjs .local/kosten` schreibt JSON und CPU-Profile für den Start und jede Bildschleife. `Q=normal,high`, `W`, `H` und `FRAMES` begrenzen den Lauf. Der alte Ereignistest misst den synchronen Weg. Für den Worker gilt die zweite Messung unten. Die Motive aus `src/probeScenes.ts` nutzen „Die fünf Siegel“. Dorf hat fünf Gebäude. Die künstlich ergänzte Stadt hat 150 Gebäude, 200 Mauerstücke und 200 gemeldete Einwohner. Mit Arbeitern und Besuchern liegen bis zu 648 Figurpositionen in Reichweite. Angriff und Regen setzen 16 Trupps ein. Die Szene dient dem Rendern und ist kein regelgeprüfter Spielstand.

Chromium auf der geteilten VM, 1920 × 1080, Pixeldichte 1. Das Skript wählt den Hardwarepfad, fängt WebGL-Zeichenbefehle vor der Rasterung ab und prüft die Summe gegen Three. `first` zeigt den Wechsel ins Motiv, `warm` das folgende bewegte Bild. JSON trennt Schatten, Spiegelung, Dachkarte, Szene, Umrisse und Nachbearbeitung. Vertices zählen eingereichte Indizes inklusive Instanzen, Post-Fragmente die Größe jedes Vollbilddurchlaufs. Tatsächlicher Overdraw, Vertex-Cache und GPU-Zeit sind so nicht messbar. Speicher ist eine Schätzung für aktive Ziele samt Tiefe und MSAA, ohne Treiber, Geometrie und Texturen. CPU-Mediane ohne Renderer-Aufrufe nach vier Aufwärmbildern schwanken mit der VM-Last.

### Zeichenaufrufe / Tausend Dreiecke beim Szenenwechsel

| Motiv | Niedrig | Normal | Hoch | Königlich |
|---|---:|---:|---:|---:|
| Dorf | 99 / 582 | 143 / 1021 | 311 / 1971 | 318 / 2619 |
| Stadt | 540 / 4013 | 555 / 6736 | 1084 / 12976 | 1093 / 14285 |
| Gasse | 303 / 1100 | 334 / 2010 | 591 / 5484 | 563 / 5879 |
| Wald | 122 / 728 | 155 / 1284 | 267 / 2103 | 268 / 2297 |
| See | 238 / 961 | 284 / 1807 | 526 / 4845 | 476 / 5045 |
| Angriff | 286 / 1429 | 312 / 2226 | 897 / 8279 | 917 / 10905 |
| Regen | 465 / 2011 | 483 / 3651 | 836 / 7289 | 903 / 9307 |

### Stadt nach Durchlauf

| Stufe | Schatten / Spiegel / Dach / Szene / Umrisse in Tsd. Dreiecken | Post in Mio. Pixel | Ziele MB | Folgebild vorher → jetzt, Aufrufe / Tsd. Dreiecke |
|---|---:|---:|---:|---:|
| Niedrig | 1887 / 0 / 0 / 1652 / 475 | 3,78 | 55 | 713 / 2500 → 333 / 2126 |
| Normal | 3501 / 0 / 0 / 2402 / 833 | 8,64 | 240 | 724 / 3960 → 344 / 3235 |
| Hoch | 4987 / 2509 / 1713 / 2776 / 991 | 10,75 | 388 | 1540 / 12161 → 626 / 8753 |
| Königlich | 5555 / 2718 / 1856 / 3034 / 1123 | 20,56 | 412 | 1547 / 13427 → 635 / 9712 |

- **Laden.** Im Startprofil der Chronik entfielen 12,3 von 26,8 s auf die Bodentextur. Erzadern werden jetzt zeilenweise und nach Reichweite aussortiert. Die gleiche Berechnung brauchte 1,6 s. Ein Folgelauf kam insgesamt auf 11,5 s, davon 3,6 s Weltaktualisierung inklusive Bauten und Pflanzen, 1,9 s Materialatlas und 1,0 s Figurenaufbau. Shader kommen erst beim Zeichnen hinzu. Der erste Dorfaufruf wartete rund 1,1 s in Shader- und Statusabfragen. Ein SwiftShader-Nahbild im Studio brauchte im Entwurf nach dem Aufbau 8,2 s und warm 2,8 s, davon 2,6 s bis zum PNG. Der Wechsel vom Ausschnitt zum Vollbild lieferte nach 4,7 s dasselbe Nahbild wie vor dem Umbau. Königlich dauerte der erste Versuch selbst bei 640 × 400 rund 19 s.
- **Umrisse und Mauern.** Stadt normal im ersten Bild 1111 → 897 → 555 Aufrufe. Die Prüfung beschränkt Hindernisse und 32 Randabfragen pro Pixel auf das Gebiet der Soldaten (hier 16 % des Bilds). Umrisse allein fielen von 1575 auf 825 Tsd. Dreiecke. 24 räumliche Mauergruppen erhöhen den Gesamtwert anschließend von 6711 auf 6736 Tsd., weil am Bildrand eine ganze Gruppe sichtbar wird. Zwei Umrissvergleiche waren pixelgleich. Beim Angriff blieben die angeklickten Mauerstücke identisch, der normierte Bildfehler (RMSE) betrug 0,019 %.
- **Spiegelung.** Bei sanfter Fahrt verwendet höchstens ein Zwischenbild die vorherige Projektion samt Textur. So entfällt in der Stadt auf hoch ein Durchlauf mit rund 2,5 Mio. Dreiecken. Das Folgebild in der Tabelle ist dieser günstige Fall. Bei schnellen Bewegungen und Kamerasprüngen wird neu gezeichnet. Im Bildtest mit 0,002 Radiant Schwenk am See fielen 265 auf 234 Aufrufe, der normierte Bildfehler betrug 0,356 %. Schattenauflösung, Laub und Nahmodelle blieben erhalten.
- **CPU und Spitzen.** In der Gasse auf normal sank der Dachtest von 6,2 auf 0,2 ms. Für die Stadt auf hoch blieben 10,6 von 16,8 ms bei den Figuren. Das Folgebild lud 148 Pufferbereiche mit 768 kB hoch. Im Messlauf auf normal kosteten Speichern in einen Testschlüssel, ein zusätzliches Haus und der Jahreszeitenwechsel 12 / 265 / 974 ms, jeweils vor dem Zeichnen. Die zweite Messung unten trennt die Sperre von der Arbeit im Folgebild.

**Geräteziele bleiben offen.** Für 60 Bilder/s stehen 16,7 ms zur Verfügung, für 45 Bilder/s 22,2 ms. Die bewegte Übersicht auf niedrig verlangt jetzt rund 46 statt 128 Mio. Dreiecke/s bei 60 Bildern/s. Die UHD 620 muss das mit Schatten und Nachbearbeitung bewältigen. Normal verarbeitet bei 60 Bildern/s rund 518 Mio. Post-Pixel/s vor den mehrfachen Texturabfragen. Auf A12 und Steam Deck ist die Bandbreite wichtig. Auf M1 und Mittelklassekarten kommen besonders Schatten und Spiegelungen hinzu. Aus SwiftShader lassen sich keine belastbaren Geräte-FPS ableiten.

## Zweite Messung · Stadt und Fernmodelle

`node scripts/distances.mjs .local/abstand` misst den Hardwarepfad bei 1920 × 1080 ohne Rasterung. `PICTURES=1` schreibt vier gerenderte Vergleichsbilder auf niedrig bei 640 × 360. Die Gasse bei 13 m und die höheren Ansichten haben verschiedene Neigungen. Die Trupps aus der Chronik sind dabei. Jede Zelle zählt Tausend Dreiecke vor und nach dem Umbau, gerundet. Für den Schattenwert wird eine Aktualisierung erzwungen, für das Folgebild die Kamera leicht geschwenkt.

| Abstand | Niedrig bewegt | Niedrig mit Schatten | Normal bewegt | Normal mit Schatten | Bildfehler niedrig (RMSE) |
|---:|---:|---:|---:|---:|---:|
| 13 m | 586 → 464 | 1100 → 644 | 993 → 799 | 1960 → 1206 | 0,56 % |
| 24 m | 598 → 462 | 1173 → 592 | 1089 → 850 | 2163 → 1167 | 2,47 % |
| 46 m | 1421 → 658 | 2301 → 787 | 2130 → 862 | 3709 → 1043 | 3,98 % |
| 78 m | 2129 → 767 | 4014 → 963 | 3157 → 936 | 6599 → 1215 | 3,64 % |

Bei 78 m auf niedrig sinken die Dreiecke für Gebäudeschatten von 553.000 auf 44.000, für sonstige Natur im Schatten von 943.000 auf 75.000. Die Figuren einschließlich Ausrüstung und Tieren sinken von 724.000 auf 218.000. Meshoptimizer aus Three erzeugt zusätzliche Indexlisten für dieselben Vertices. Nahe Häuser und Auswahlstrahlen sehen das Original. Kleine Unterschiede in fernen Dächern und Schatten sind sichtbar. Die Schwellen sind über die Straße verteilt. Die anschließende Kamerafahrt und die korrigierten Stoffkanten sind unten beschrieben.

### Umbauten im laufenden Bild

`node scripts/interruptions.mjs .local/wechsel.json` fährt die Renderer-Snapshots auf normal zwischen Browserbildern ab. Für den synchronen Pfad im aktuellen Stand `SYNC=1` setzen. Ein Haus wird ergänzt, die Uhr springt um ein Quartal, dann folgen Regen, 16 Trupps und Speichern im isolierten Browserprofil. Die Simulation ist aus. Einzelne Bauphasen bei unveränderter Grundstücksbelegung und neue Mauergruppen entstehen weiterhin auf dem Hauptfaden. `request` misst die direkte Sperre, `parts.receive` den späteren Tausch, `elapsed` die Wartezeit bis zur Übernahme. `next` enthält das gesamte folgende Bild einschließlich Three und GL-Aufrufen, ohne Rasterung. Die Werte sind Einzelmessungen in ms auf der geteilten VM.

| Ereignis | Direkte Sperre vorher → jetzt | Tausch | Folgebild vorher → jetzt | Neue Programme vorher → jetzt |
|---|---:|---:|---:|---:|
| Bau | 693,5 → 0,5 | 9,9 | 661,2 → 132,6 | 0 → 0 |
| Jahreszeit | 1324,9 → 0,5 | 2,6 | 1012,9 → 72,1 | 0 → 0 |
| Regenbeginn | 0,7 → 9,7 | – | 474,9 → 41,7 | 1 → 0 |
| Angriff | 0,7 → 0,5 | – | 246,8 → 37,7 | 3 → 0 |
| Speichern | 22,2 → 11,3 | – | 46,2 → 19,9 | 0 → 0 |

**Das 8-ms-Ziel bleibt offen.** Für Bau und Jahreszeit dauerte die Übergabe an den Worker separat 0,9 und 1,8 ms. Der längste gemessene Pflanzenblock dauerte 2,1 und 7,7 ms. Bis zum Tausch vergingen 2,28 und 2,33 Sekunden bei 94 und 93 weitergerechneten Bildern. Der teuerste Rest beim Bau ist das erste Folgebild mit 51 ms Renderer, 42 ms Sichtprüfung und 27 ms Figuren. Der Regenaufruf war in diesem Lauf langsamer, im vorigen Lauf lag er bei 0,8 ms. In dieser ersten Messung lief auch das regelmäßige Speichern synchron. Schwankungen der VM sind groß, eine Obergrenze ist damit nicht belegt.

Unter dem Ladebild starten Worker und `compileAsync` samt einer kleinen Szene für Kampfumrisse. Das kostete hier zusätzlich 6,2 s einschließlich des ersten Pflanzplans. SwiftShader bot kein `KHR_parallel_shader_compile`. Im letzten Lauf kam nach dem ersten Stadtbild kein neues Programm hinzu. Weitere Kameras, Wetterzustände und echte Geräte sind separat zu prüfen.

Der Worker berechnet Gelände, Pflanzbezirke, Gebäude auf niedrig und normal sowie Tierwege. Währenddessen bleibt das vorige Bild der Landschaft erhalten, Bewohner bewegen sich weiter. Beim Bau wechselten 4.764 Byte der Bodentextur und 360 Byte der Kronenkarte. Zum Jahreszeitenwechsel brauchten beide keine neuen Pixel. Bei fehlendem Worker oder OffscreenCanvas greift der synchrone Aufbau. Zwei schnell aufeinanderfolgende Aufträge wurden auf den letzten Zustand geprüft.

### Vorgaben für die Skelettfiguren

Für 60 Bilder/s auf hoch sollten Figuren inklusive Ausrüstung und Tieren zusammen höchstens etwa 3–4 ms CPU belegen. Die 9.500 Dreiecke nur in unmittelbarer Nähe, 1.600 für mittlere Entfernung, 340 für die Übersicht. 200 ferne Figuren kosten damit 68.000 Dreiecke pro Durchlauf. Vor dem Posieren nach Kamera, Spiegel und anstehenden Schatten filtern. Ferne Posen zeitlich versetzt mit 10–15 Hz berechnen, Bewegung dazwischen im Shader interpolieren. Auswahl, Fußpunkte und Namensregister weiter pro Bild aktualisieren. Nur belegte und geänderte Matrix- bzw. Knochenbereiche hochladen. Die bisherige Vereinfachung gilt für starre Instanzen ohne Skelett. Nach der Zusammenführung Figurenzahlen und CPU-Profil neu messen.

## Glas und Sicht nach einem Bau

In jeder Fernstufe folgen auf die Hülle alle ursprünglichen Scheiben. Dasselbe gilt für den Worker. Auf niedrig nutzen Glas und Hülle denselben Shader. Auf normal bleiben bis 61 m die Zimmer sichtbar. Dahinter zeichnet das Grundmaterial die Scheiben mit Glasverlauf und nächtlichem Fensterlicht. Bei der Rückfahrt erscheinen die Zimmer ab 57 m. Hoch und königlich behalten das eigene Glasmaterial.

`SEPARATE=1 node scripts/distances.mjs .local/getrennt` zeichnet die Scheiben immer getrennt. Ohne `SEPARATE` gilt die normale Umschaltung. Die Tabelle zählt Aufrufe in der Stadt mit 150 Häusern einschließlich Kanten und einer Schattenaktualisierung, ohne Nachbearbeitung.

| Abstand | Niedrig getrennt → zusammen | Normal getrennt → nach Entfernung |
|---|---:|---:|
| 13 m | 470 → 309 | 492 → 492 |
| 24 m | 501 → 317 | 539 → 538 |
| 46 m | 788 → 483 | 790 → 724 |
| 78 m | 908 → 555 | 908 → 555 |

Die Übersicht spart je 196 Aufrufe in Szene und Kanten sowie 157 im Schatten. Mit aktualisiertem Schatten bleiben 1,00 Mio. Dreiecke auf niedrig und 1,25 Mio. auf normal. Die Werte gelten für die bisherige Mauer. Das Mischen der Materialien ändert die Indexzahl nicht.

`PAN=1 Q=low,normal node scripts/distances.mjs .local/fahrt` nimmt je 17 Bilder von 20 bis 60 m auf. Mit `DISTANCES=41,42,44` lassen sich einzelne Abstände wiederholen. Auf beiden Stufen bleiben Häuser und rote und blaue Markisen sichtbar. Die Stoffbahnen sind im Farbdurchgang von der Vereinfachung ausgenommen. Einzelne Dachdetails und Schatten wechseln noch sichtbar. Die Stichproben bei 448 × 252 CSS-Pixeln ersetzen keine flüssige Fahrt bei voller Auflösung.

Beim Bauen berechnet der Worker zusätzlich die Höhengrenzen des Geländes und vergleicht Gartenmodelle. Bei der Erweiterung von 149 auf 150 Häuser blieben alle 16 Gartenmodelle erhalten. Die Sichtprüfung der Pflanzen beginnt in den Vorbereitungsschritten. Eine Kamerabewegung verwirft veraltete Listen. Nur der geänderte Abschnitt der Instanzpuffer wird hochgeladen.

Einzelmessungen des ersten Bildes nach einem Bau auf normal, in ms. Alle Läufe nutzen die neuen Materialien und dieselbe Kamera. Die Messhaken sind schon beim Vorlauf aktiv.

| Stand | Sicht inkl. Gelände | Figuren | Renderer | Ganzes Folgebild |
|---|---:|---:|---:|---:|
| Vor dem gestaffelten Sichttest | 58,6 | 26,7 | 73,3 | 160,8 |
| Mit Vorbereitung und Gartencache | 0,6 | 13,5 | 26,0 | 43,8 |
| Wiederholung mit vorgewärmtem Schatten | 1,8 | 14,1 | 31,6 | 49,2 |

Beim zweiten Lauf dauerte ein unverändertes Bild mit Schatten 46,4 ms. Die Bauanfrage kostete 0,8 ms, der spätere Tausch separat 18 ms. Bis zur Übernahme vergingen 2,64 s, währenddessen liefen 103 Bilder weiter. Die Pflanzenvorbereitung beanspruchte insgesamt 25,6 ms verteilt auf mehrere Bilder. Beim Jahreszeitenwechsel brauchte das Folgebild noch 62,5 ms. Die VM schwankt stark. Der Figurencode blieb gleich, seine Differenz ist kein belegter Gewinn.

Regelmäßiges Speichern belegte 0,3 bis 0,4 ms in der Spielschleife. Der eigentliche Schreibvorgang dauerte 3,8 bis 16,3 ms. Er läuft in einer freien Browserphase, bei fehlender Gelegenheit nach spätestens rund 1,8 s im aktiven Tab. Ohne Idle-API wird nach dem nächsten Bild geschrieben. Ausblenden, Verlassen und manuelles Speichern bleiben synchron. Das Skript prüft den geschriebenen Tick und das Verwerfen des ausstehenden Auftrags beim Verlassen.

Der letzte Lauf erzwang auch im Angriff eine neue Schattenkarte. Zuvor konnten direkt nach der Umrissmaske zwei Tiefenprogramme hinzukommen. Das Ladebild stellt diese Reihenfolge mit einer 4 × 4 Pixel großen Schattenkarte nach. Bei Bau, Jahreszeit, Regen, Angriff und Speichern kamen im Kontrolllauf keine Programme mehr hinzu. Die Spitzen bleiben relevant, etwa 90 ms im ersten Regenbild und 117 ms während der Vorbereitung eines Jahreszeitenwechsels. Das 8-ms-Ziel ist nicht belegt.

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
| `context` | Mit `WEBGL_lose_context` die Grafik verlieren und wiederherstellen. Sicherung, Spieluhr und WebGL-Fehler prüfen. `RASTER=1` prüft zusätzlich Bildinhalt und speichert zwei PNGs. Mit `RELOAD=1` bleibt der Kontext verloren und der Test prüft stattdessen den automatischen Neustart aus der Sicherung. |

Die Probe nutzt den Hardwarepfad auf Stufe `low` (änderbar mit `Q`). Ohne `RASTER=1` entfallen Zeichenbefehle und Rasterung. Hauptthread und Landschaftsworker melden nach erzwungener Speicherbereinigung V8-Heap und externen Pufferspeicher in KiB. `gl` zählt Erzeugungen abzüglich expliziter Freigaben, `reachable` nur die danach noch erreichbaren WebGL-Objekte. Letzteres ist beim Neuladen aussagekräftiger, da Three interne Objekte auch der Speicherbereinigung überlässt. `tasks.max` erfasst die längste Hauptthread-Aufgabe ab 50 ms, inklusive der beschleunigten Simulationsschritte mit bis zu 400 Ticks. Die Werte sind keine Bildzeiten. Wetter- und Gefechtszähler zählen Beobachtungen, keine einzelnen Ereignisse.

## Ladezeit und kurze Spitzen

`PROFILE=1 LOADS=1 node scripts/endurance.mjs reload .local/laden` schreibt für Start und Neuladen je ein V8-Profil (`.cpuprofile`) sowie die langen Aufgaben, Ladephasen und WebGL-Aufrufe (`.json`). Für den Jahreslauf `PROFILE=1 YEARS=1 node scripts/endurance.mjs years` verwenden. Jeweils ein Lauf auf der geteilten VM mit SwiftShader, ohne Rasterung. Laufzeiten enthalten Wartezeit auf andere Prozesse.

| Probe | Vorher | Nachher |
| --- | ---: | ---: |
| Linde, längste Aufgabe beim Neuladen auf Schlicht | 12.062 ms | 804 ms |
| Linde, Kaltstart bis zur Messmarke einschließlich Vite | 25,8 s | 21,2 s |
| Beschleunigtes Jahr, längste Aufgabe / Anzahl ab 50 ms | 529 ms / 49 | 288 ms / 17 |
| 13 Schäden, Fein, Risse / Bresche | 309 / 585 ms synchron | 0,5 / 0,3 ms Auftrag, 6,4 / 1,5 ms Tausch |
| Schlicht, 14 m, Aufrufe / Dreiecke | 256 / 570.040 | 256 / 569.516 |
| Spielcode beim Start ohne Three, Worker und WASM | 1.197 kB | 1.116 kB in drei Teilen |

Vorher entfielen beim Neuladen etwa 4,2 s auf Häuser und Bewuchs, 2,2 s auf Gelände, 2,0 s auf den gemalten Texturatlas und 0,9 s auf Figuren. Die Landschaft samt Wasser, Wald und Gebäudeformen entsteht jetzt im Worker. Das Spiel übernimmt die Geometrie in Gruppen und verwendet den Atlas beim Wechsel der Chronik weiter. In der letzten Kaltprobe blockierten Atlas und Figuren noch 1.532 und 1.040 ms. Das sind auch auf echter Hardware CPU-Aufgaben. Die 200-ms-Grenze ist verfehlt. Die erste WASM-Initialisierung kostete in der Ausgangsprobe rund 0,6 s einschließlich Spielaufbau. Texturübertragungen belegten im letzten Kaltlauf zusammen 121 ms. Shader und erste Programmnutzung hängen vom Treiber ab. Three nutzt `compileAsync`, SwiftShader bot hier kein `KHR_parallel_shader_compile`. Keine Hochrechnung auf Gerät oder Bildrate.

Bei den Mauern stammt der Ausgangswert aus der früheren Angriffsprobe. Der Kontrollring legt das Tor in die Mitte der 13 Stücke. Die Wartezeit des Workers steckt in keinem der beiden neuen Werte. Auf Königlich dauerten die zwei Tausche 2,3 und 5,7 ms. Ohne Worker wird höchstens ein geänderter Lauf je Bild erzeugt. Schlicht verwendet je Blattbüschel neun gebogene Zweige statt acht flacher Flächen samt undurchsichtigem Kern. Das Budget bleibt bei 36 Dreiecken. Der zusätzliche 14-m-Vergleich auf Fein zeigt beim Wechsel von der alten Studioaufnahme zum neuen Ladeweg 364 Aufrufe in beiden Bildern und 945.745 statt 943.586 Dreiecke. Die Bilder sind visuell ähnlich, mit einer Farbabweichung (RMSE) von 0,25 % des Farbwertbereichs.

Im beschleunigten Jahr entstand die alte Spitze beim ersten Ochsenkarren. Der Aufruf baute auch Pferd, Räder und andere Ladungen. Jetzt übernimmt er den vorhandenen Wagenkasten mit Säcken und setzt den Wimpel ein. Die neue Spitze ist im Profil größtenteils als Browserarbeit ohne JavaScript-Stapel ausgewiesen. Im separaten Stadttest auf Fein kostete das erste Bild nach dem Angriff 35,3 ms, nach dem Bau 56,5 ms und nach der Jahreszeit 30,3 ms, inklusive Three ohne Rasterung. Während der Jahreszeitenwechsel vorbereitet wurde, erreichte ein Bild 66,5 ms. Die Bauänderung wurde nach 2,04 s sichtbar.

Bei 1× / 4× dauerte `App.draw` abzüglich aller `renderer.render`-Aufrufe maximal 31,9 / 34,5 ms, die Übernahme der Jahreszeit 15,3 / 8,0 ms und die Sicherung 4,9 / 0,6 ms. Das sind einzelne Rückrufe. Auch Threes CPU-Arbeit im Renderer fehlt. Der Eingabetest bestand mit 2.160 Aktionen, drei geladenen Sicherungen und ohne Seitenfehler.

Dialoge samt Zunftbaum, Briefwechsel, Beispielchroniken und Leistungsprobe liegen außerhalb des Startpakets. Der Offline-Cache enthält alle elf JavaScript-Dateien. Der Chromium-Test startete ohne Netz, öffnete die LAN-Seite und den Zunftbaum und importierte beide Chroniken und die Probe. Die lokale Raumsuche und noch nie gehörte MP3s blieben erwartungsgemäß ohne Antwort. Das Weltmodul bleibt mit rund 709 kB über der Vite-Warngrenze.

## Skelettfiguren, Laub und Schneedecke

Die drei Werte je Feld stehen für **361ce21 → 3bab68a → optimiert**. Die beiden ersten Stände umfassen auch andere Änderungen, etwa an Gebäuden, Tieren und Texturen. Der erste Sprung ist deshalb keine isolierte Messung der Menschen. Die Vergleichsbilder zeigen den zweiten Sprung.

Für jeden Quellstand Vite mit passendem WASM und passenden Daten starten. Das **aktuelle** Skript gegen den jeweiligen Port ausführen, pro Stand ein eigenes Präfix wählen.

```sh
PORT=5331 node scripts/seasons.mjs .local/neu
PORT=5331 CPU_ONLY=1 Q=normal,high node scripts/seasons.mjs .local/cpu-neu
PORT=5331 PICTURES=1 BROWSER=webkit node scripts/seasons.mjs .local/bilder-neu
```

Stadt, Gasse und Überblick kommen direkt aus „Die fünf Siegel“ mit den Studiokameras `town`, `street`, `wide`. Ab Angriff bleiben 150 Häuser, 200 Mauerstücke, 200 gemeldete Bewohner und 16 Trupps im Bildzustand. Regen nutzt die Studiokamera `rain`, Schnee die Gasse mit Schneefall und `sky.snow = 90`. Beim alten Stand setzt das Skript die damals nur gemalte Schneehöhe auf 0,9. Diese künstlichen Zustände gehen nie an die Simulation.

### Geänderte Dateien

- Figuren und Laden in [human.ts](../src/world/human.ts), [humanPose.ts](../src/world/humanPose.ts), [people.ts](../src/world/people.ts) und [world.ts](../src/world/world.ts).
- Boden, Schneedecke und Häuser in [sward.ts](../src/world/sward.ts), [snow.ts](../src/world/snow.ts), [snowfield.ts](../src/world/snowfield.ts) und [materials.ts](../src/world/materials.ts).
- Automatik und Messungen in [pace.ts](../src/world/pace.ts), [probe.ts](../src/probe.ts), [probeScenes.ts](../src/probeScenes.ts), [census.mjs](../scripts/census.mjs) und [seasons.mjs](../scripts/seasons.mjs).
- Tests in [render.spec.ts](../tests/render.spec.ts), Messbericht in diesem Dokument und Bildpaare unter `.helfer/leistung.png`.

### Pro bewegtem Folgebild

Chromium mit SwiftShader auf der geteilten VM. Fenster 1920 × 1080, Pixeldichte 1, feste Stufenauflösung. Hardwarepfad mit echten Three- und GL-Aufrufen bis auf Zeichnen, Löschen und Auflösen der Bildpuffer. Nach dem Wechsel mit frischen Schatten folgt ein kleiner Schwenk. Die Zahlen enthalten alle Durchläufe dieses zweiten Bildes, einschließlich möglicher Wiederverwendung von Schatten und Spiegelung. Die erste Aufnahme mit Schatten steht im JSON unter `first`. Auf Prächtig und Königlich scheiterte bei 3bab68a der Vertexshader des Schneefelds. Three zählte auch diese Einreichung, die Pixel blieben aus.

| Stufe und Motiv | Aufrufe | Tsd. Dreiecke | Programme im Speicher | Puffer + Knochen in kB |
|---|---:|---:|---:|---:|
| Schlicht · Stadt | 105 → 105 → 105 | 264 → 274 → 274 | 22 → 22 → 22 | 39 → 39 → 39 |
| Schlicht · Gasse | 116 → 116 → 116 | 285 → 296 → 296 | 22 → 22 → 22 | 36 → 36 → 36 |
| Schlicht · Überblick | 120 → 120 → 120 | 394 → 398 → 398 | 22 → 22 → 22 | 41 → 41 → 41 |
| Schlicht · Angriff | 167 → 167 → 167 | 662 → 687 → 683 | 22 → 22 → 22 | 187 → 187 → 187 |
| Schlicht · Regen | 139 → 139 → 139 | 315 → 334 → 335 | 22 → 22 → 22 | 44 → 44 → 44 |
| Schlicht · Schnee | 129 → 129 → 129 | 293 → 315 → 316 | 23 → 23 → 23 | 31 → 31 → 31 |
| Fein · Stadt | 144 → 144 → 144 | 408 → 409 → 405 | 27 → 28 → 28 | 40 → 40 → 40 |
| Fein · Gasse | 153 → 127 → 127 | 485 → 424 → 427 | 27 → 28 → 28 | 48 → 148 → 101 |
| Fein · Überblick | 137 → 137 → 137 | 605 → 609 → 609 | 27 → 28 → 28 | 70 → 70 → 70 |
| Fein · Angriff | 251 → 252 → 252 | 970 → 898 → 900 | 27 → 28 → 28 | 204 → 319 → 243 |
| Fein · Regen | 247 → 215 → 215 | 636 → 582 → 578 | 28 → 29 → 29 | 62 → 175 → 100 |
| Fein · Schnee | 197 → 163 → 163 | 553 → 520 → 526 | 30 → 31 → 31 | 44 → 154 → 79 |
| Prächtig · Stadt | 166 → 129 → 129 | 963 → 843 → 843 | 35 → 37 → 37 | 48 → 148 → 128 |
| Prächtig · Gasse | 160 → 127 → 127 | 681 → 595 → 595 | 35 → 37 → 37 | 51 → 146 → 100 |
| Prächtig · Überblick | 160 → 136 → 136 | 1871 → 1821 → 1821 | 35 → 37 → 37 | 115 → 349 → 252 |
| Prächtig · Angriff | 278 → 272 → 272 | 1936 → 1700 → 1700 | 35 → 37 → 37 | 223 → 424 → 383 |
| Prächtig · Regen | 270 → 229 → 229 | 1233 → 1118 → 1118 | 37 → 39 → 39 | 71 → 562 → 149 |
| Prächtig · Schnee | 217 → 198 → 198 | 955 → 971 → 971 | 39 → 42 → 42 | 52 → 544 → 105 |
| Königlich · Stadt | 362 → 274 → 274 | 3009 → 2568 → 2568 | 35 → 37 → 37 | 256 → 302 → 281 |
| Königlich · Gasse | 333 → 264 → 264 | 2028 → 1735 → 1735 | 35 → 37 → 37 | 144 → 200 → 152 |
| Königlich · Überblick | 308 → 260 → 260 | 5653 → 5551 → 5551 | 35 → 37 → 37 | 167 → 374 → 277 |
| Königlich · Angriff | 557 → 558 → 558 | 5632 → 4529 → 4529 | 35 → 37 → 37 | 626 → 952 → 704 |
| Königlich · Regen | 668 → 584 → 584 | 4500 → 3819 → 3819 | 37 → 39 → 39 | 202 → 581 → 335 |
| Königlich · Schnee | 582 → 521 → 521 | 3937 → 3630 → 3630 | 39 → 42 → 42 | 176 → 584 → 283 |

Puffer umfassen `bufferData` und `bufferSubData`, dazu die RGBA32F-Knochentextur. Sonstige Texturen fehlen. Auf Fein in der Gasse sinkt die Zahl der Pufferaufrufe von 95 über 74 auf 69. Auf Prächtig im Schnee sind es 83 → 50 → 50. Bei 38 genutzten Posen belegt die gemeinsame Übertragung dort 48 × 108 statt 256 × 128 Texel, also 83 statt 524 kB. Die kürzeren Ansichten teilen ein CPU-Array, belegen auf der GPU aber jeweils eigene Texturen. Kleine Differenzen bei der Zahl der Dreiecke auf den unteren Stufen entstehen durch die nach Three-Objekt-ID versetzten Fernstufen.

Beim ersten Bild nach dem Aufbau der Angriffsszene auf Prächtig steigen die Kosten deutlich. Einschließlich Schatten sind es 1.304 → 1.295 → 1.295 Aufrufe, 8,76 → 8,16 → 8,16 Mio. Dreiecke und 140,3 → 145,7 → 145,7 MB Puffer und Knochen. Dazu gehört der einmalige Wechsel auf die künstlich erweiterte Stadt. Diese Übertragung wiederholt sich beim Schwenken nicht. Auf Königlich bleiben nach dem Umbau beim Wechsel 1.322 Aufrufe und 9,84 Mio. Dreiecke.

### CPU pro Bild

Im getrennten Durchlauf ohne Renderer-Aufrufe folgen je Kamera auf einen Vorlauf drei Serien mit je zwölf Aufwärm- und 32 Messbildern. Gezeigt ist der mittlere der drei Mediane in ms. Bei `actors` ist es wegen der groben Zeitauflösung der mittlere von drei Mittelwerten. `world.actors` erfasst Klima und Zustand. Erst `world.render` wertet `people.update` mit der aktuellen Kamera aus. Beide stecken in der letzten Spalte. Die geteilte VM schwankt. Zehntel ändern sich auch ohne Codeänderung.

| Stufe und Motiv | actors | people.update | Gesamt ohne Renderer |
|---|---:|---:|---:|
| Fein · Stadt | 0,02 → 0,03 → 0,02 | 2,0 → 1,4 → 1,7 | 4,5 → 4,9 → 4,2 |
| Fein · Gasse | 0,04 → 0,03 → 0,02 | 2,2 → 3,5 → 2,9 | 5,2 → 5,7 → 4,6 |
| Fein · Überblick | 0,16 → 0,04 → 0,08 | 1,2 → 1,7 → 1,2 | 3,5 → 4,6 → 3,7 |
| Fein · Angriff | 0,03 → 0,01 → 0,02 | 4,0 → 4,3 → 4,1 | 5,5 → 5,7 → 5,8 |
| Fein · Regen | 0,02 → 0,02 → 0,03 | 2,7 → 3,2 → 3,1 | 4,3 → 4,9 → 5,0 |
| Fein · Schnee | 0,03 → 0,03 → 0,04 | 2,6 → 3,2 → 2,9 | 4,2 → 4,8 → 5,3 |
| Prächtig · Stadt | 0,02 → 0,03 → 0,03 | 2,0 → 5,0 → 3,3 | 4,5 → 8,1 → 5,9 |
| Prächtig · Gasse | 0,03 → 0,03 → 0,03 | 2,1 → 4,7 → 3,3 | 4,0 → 8,5 → 6,0 |
| Prächtig · Überblick | 0,03 → 0,01 → 0,04 | 1,7 → 3,4 → 3,6 | 4,9 → 6,3 → 7,2 |
| Prächtig · Angriff | 0,03 → 0,02 → 0,02 | 7,7 → 10,0 → 9,5 | 10,1 → 12,6 → 12,3 |
| Prächtig · Regen | 0,03 → 0,03 → 0,02 | 4,4 → 8,9 → 6,7 | 6,7 → 11,6 → 9,6 |
| Prächtig · Schnee | 0,04 → 0,05 → 0,21 | 4,3 → 8,4 → 8,2 | 6,2 → 12,0 → 11,2 |

Auf Fein sinkt die Zeit für die Figuren in der Gasse von 3,5 auf 2,9 ms. Im Angriff bleiben es 4,1 ms und die Gesamtzeit verändert sich kaum. Im Schnee auf Fein braucht das Gesamtbild trotz günstigerer Figuren 0,5 ms länger. Auf Prächtig brauchen die Figuren in der Gasse 3,3 statt 4,7 ms. Im Angriff liegen 9,5 statt 10,0 ms noch weit über dem früheren Richtwert von 3–4 ms. In der Übersicht stieg die Gesamtzeit von 6,3 auf 7,2 ms. Der verlässlichste Gewinn liegt bei der pro Bild übertragenen Datenmenge.

Schlicht bleibt bei starren Figuren. Die übrigen Stufen berechnen freie Fernposen ab 32 m zeitversetzt mit 20 Hz, ab 48 m mit 15 Hz. Der Fußpunkt wandert jedes Bild mit. Bei Fokus, Griffen, Drehung oder Reihenwechsel wird neu gerechnet. Ein früher Sichttest spart auch Arbeit an starren Körperteilen. Auswahl und Kollisionsabstand werden vorher aktualisiert.

### Start, Nachladen und Speicher

Je eine Studiomessung pro Stufe. Start ab `game.solo` bis Welt und Texturen bereit sind, ohne Browserstart, Module und reguläres Ladebild. Der Speicher ist der Hauptkontext nach der Schneeszene und erzwungener Speicherbereinigung in Chromium. Externer Speicher umfasst unter anderem ArrayBuffer und WASM. GPU, Treiber und Worker sind darin nicht enthalten.

| Stufe | Start s | JS-Heap MB | Extern MB |
|---|---:|---:|---:|
| Schlicht | 19,6 → 28,6 → 24,0 | 34 → 34 → 34 | 147 → 145 → 145 |
| Fein | 30,1 → 10,2 → 33,7 | 35 → 36 → 36 | 237 → 224 → 224 |
| Prächtig | 32,9 → 32,0 → 12,8 | 355 → 413 → 413 | 318 → 306 → 306 |
| Königlich | 23,1 → 11,5 → 8,0 | 419 → 422 → 422 | 422 → 410 → 410 |

Die folgende Tabelle vergleicht **nur 3bab68a → optimiert**. Nach zwei Gassenbildern ohne Skelettfiguren startet der Test das 3,55-MB-Paket direkt, ohne die Wartefrist der Spielschleife. Die größte Pause ist der längste Abstand eines 4-ms-Timers während des Ladens. Das erste sichtbare Bild erzwingt eine neue Schattenkarte. Die Shaderzeit zählt nur Kompilier-, Link- und Statusabfragen in diesem Bild. Zeiten in ms.

| Stufe | Paket bis bereit | Größte Pause im Paket | Erstes Bild | Davon Shader | Neue Programme im Bild |
|---|---:|---:|---:|---:|---:|
| Fein | 397 → 3112 | 167 → 2268 | 2844 → 114 | 2148 → 27 | 3 → 2 |
| Prächtig | 316 → 1775 | 104 → 1095 | 2129 → 124 | 1317 → 0 | 2 → 0 |
| Königlich | 314 → 1406 | 116 → 718 | 1925 → 62 | 1209 → 0 | 2 → 0 |

Die Vorbereitung übersetzt das Material mit `compileAsync`, lädt die Texturen in getrennten Aufgaben und bindet Geometrie und Schattenprogramm auf 4 × 4 Pixeln, bevor die neuen Figuren erscheinen. Auf Fein blieben zwei Programme auch im alten Kontrolllauf ohne Menschenpaket. Das Studio überspringt die im Spiel vorgesehene Schattenvorbereitung. SwiftShader meldete kein `KHR_parallel_shader_compile`. Ein erheblicher Teil der Pause fällt jetzt in die Vorbereitung. Das Laden kann also weiterhin ruckeln. WebKit mit paralleler Übersetzung hatte auf Fein / Prächtig während der Vorbereitung Timerabstände bis 275 / 321 ms. Für eine Prognose auf den Zielgeräten schwanken die Start- und Ladezeiten zu stark.

### Shaderarbeit

Statische Stichprobe in **Texturlesestellen / Rechenoperationen**. Die Materialteile aus `cover`, `rise`, `sheen` bzw. dem Hausmaterial mit Relief und einem direkten Licht wurden in einfache Fragmentshader eingebettet und mit glslang 15.1 (`-G -Os`) übersetzt. Gezählt sind SPIR-V-Befehle für Bildabfragen bzw. Gleitkommaarithmetik, Vektor- und Matrixprodukte, Ableitungen und eingebaute mathematische Funktionen. Ein Vektorbefehl zählt einmal. Konstant gesetzt sind Stufe, Tag, mäßiger Wind, Wetter und die Wahl von flachem Boden ohne Fels oder Pfütze. Enthalten sind auch verbliebene Alternativzweige, z. B. für Stoff und Holz. Schattenfilter, Zimmer, Himmelsreflexion und die Geometrie der zusätzlichen Schneedecke fehlen. Der Vergleich beschreibt den kompilierten Shadertext. Wie viele dieser Befehle die GPU ausführt, bleibt offen.

| Stufe | Boden trocken | Boden 90 % Schnee | Haus trocken | Haus 90 % Schnee |
|---|---:|---:|---:|---:|
| Schlicht | 15/211 → 16/252 → 5/131 | 17/304 → 25/364 → 14/243 | 5/127 → 6/136 → 6/136 | 8/162 → 10/185 → 9/178 |
| Fein | 15/211 → 16/252 → 5/131 | 17/304 → 25/364 → 14/243 | 6/272 → 7/285 → 7/285 | 9/307 → 11/334 → 10/327 |
| Prächtig | 16/218 → 17/259 → 6/138 | 19/322 → 42/663 → 30/531 | 7/285 → 8/298 → 8/298 | 11/332 → 12/347 → 11/340 |
| Königlich | 16/218 → 17/259 → 6/138 | 19/322 → 42/663 → 30/531 | 7/285 → 8/298 → 8/298 | 11/332 → 12/347 → 11/340 |

Auf trockenem ebenem Gelände entfallen sieben Felsabfragen und bis zu vier Abfragen für Spuren und Pfützen. Im Schnee nutzt die Neigung den bereits berechneten Mittelpunkt. Auf einem schneebedeckten Dach ist ab 75 % Tiefe die Verteilung vollständig gesättigt, die erste Fleckenprobe entfällt. Bei Laub auf Prächtig kostet der flache Boden 19/263 → 20/451 → 9/330. Ein einzelnes Blatt benötigt unter anderem vier trigonometrische Funktionen, eine Wurzel und zwei `fwidth`. Auf Dächern entfallen beide Blätter, sobald ihr Beitrag mit der Entfernung null wird. Wände ohne Vorsprung sparen die Laubprobe.

### Automatik und Bildvergleich

„Bild messen“ wartet ab Fein auf das Menschenpaket. Die achte Fahrt führt durch die verschneite Gasse mit dem Angriff im Hintergrund. Bei konstanten 30 Bildern/s reduziert `Pace` die Auflösung in einer Folge künstlicher Zeitintervalle nach 1,30 → 0,60 s und meldet Erschöpfung nach 3,77 → 1,67 s. Bei 40 Bildern/s löst die niedrigste Auflösung nach 4,18 s einen Stufenwechsel in der Automatik aus. Ein einzelner Hänger oder konstante 60 Bilder/s senken nichts. Die Probe selbst hält die Auflösung fest.

Zwölf WebKit-Bildpaare, Fein 800 × 450 und Prächtig 1024 × 576. Elf Paare zeigen keine auffällige Verschlechterung und höchstens 0,263 % normierte Farbabweichung (RMSE). In der verschneiten Gasse auf Prächtig sind es 4,59 %. Dort erscheint jetzt die räumliche Schicht. Die Blattfunktion mit `fwidth` war vorher auch im Vertexshader enthalten und verhinderte dessen Übersetzung. Der WebKit-Test prüft einen tatsächlichen Zeichenaufruf des Schneefelds und die Fehlerkonsole. Die Standbilder zeigen keine zeitlichen Übergänge.

**Die Geräteziele sind offen.** Für Intel UHD 620, A12, Steam Deck, M1 und eine mittlere Grafikkarte fehlen Messungen am Gerät. Besonders die Schlacht mit aktualisierten Schatten, der erste Einsatz eines Programms und der Speicherbedarf auf hohen Stufen bleiben relevant.

## Angriff mit 16 und 32 Trupps

**2ffbc3c → optimiert.** Der direkte Vergleich verwendet auf beiden Seiten die neuen Tiere und denselben Dachschnee. In der vollen Stadt mit 16 Trupps liegen die drei CPU-Mediane im Zielbereich. Mit 32 Trupps liegt Fein bei den Figuren 0,2 ms darüber. Die VM hat keine Hardware-GPU. Schon die Ausgangsmessung der Figuren auf Prächtig schwankte zwischen 6,7 ms hier, 7,9 ms im ersten Profillauf und 9,5 ms beim vorigen Umbau. Das erlaubt keine Zusage für die Bildrate auf dem Büro-Laptop.

| Ansicht auf 1920 × 1080 | Trupps | `people.update` in ms | Bild ohne Renderer in ms |
|---|---:|---:|---:|
| Fein | 16 | 3,8 → 2,4 | 5,3 → 4,0 |
| Fein | 32 | 4,0 → 2,7 | 5,2 → 4,3 |
| Prächtig | 16 | 6,7 → 3,4 | 8,4 → 5,2 |
| Prächtig | 32 | 7,0 → 4,0 | 8,6 → 5,9 |

`battle` ist die Studiokamera in 26 m Entfernung. Die Chronik „Die fünf Siegel“ wird für das Bild auf 150 Häuser und 200 zusätzliche Mauerstücke erweitert. Zwei Reihen von je acht Speertrupps mit Schilden liefern 48 Soldaten, bei `double` kommen jeweils 2 m dahinter zwei weitere Reihen dazu. Die Uhr läuft innerhalb jeder Serie, Truppenverluste und neue Geschosse simuliert das Studio dabei nicht. Die Siedlung bleibt belebt. Bei einem vom Spiel gemeldeten Überfall gehen einige Umstehende ins Haus.

Chromium, fester Hardwarepfad, 1920 × 1080 auf Fein und 2457 × 1382 auf Prächtig. Vergleichsläufe nacheinander. Zwei Vorläufe mit je 44 Bildern, dazwischen einmal synchroner Pixelabruf. Danach der Median von sieben Serienmedianen mit je zwölf Aufwärm- und 32 Messbildern. Der gesamte Bildcode umfasst `actors` und die Weltaktualisierung in `render`. Die Aufrufe von Three für Zeichnen, Zielwechsel und Löschen sind für diese Messung ausgesetzt. Die Schattenlisten werden trotzdem gefüllt. Die Zeiten enthalten weder Simulation noch Benutzeroberfläche.

### Wo die Zeit bleibt

Stichproben des Chromium-Profilers mit 250 µs Sollabstand über separat aufgenommene 220 Bilder je Fall. Anteil an allen Stichproben in `people.update` bei 16 Trupps, einschließlich aufgerufener Funktionen. Die Zeilen überlappen sich. Kleine oder eingebettete Funktionen lassen sich so nur eingeschränkt trennen.

| Bereich | Fein | Prächtig |
|---|---:|---:|
| Bänke, spielende Kinder, Gespräche und Hunde | 35,5 % → 36,2 % | 60,1 % → 53,1 % |
| Trupps einschließlich Ausrüstung | 20,9 % → 19,6 % | 8,5 % → 9,4 % |
| Wege der Bewohner einschließlich Zeichenvorbereitung | 17,7 % → 15,0 % | 15,5 % → 15,2 % |
| Übrige Tiere | 10,9 % → 15,1 % | 7,1 % → 11,1 % |
| Skeletthaltungen | 6,9 % → 4,6 % | 17,0 % → 9,4 % |
| Davon Arme und Beine mit inverser Kinematik | 3,2 % → 2,1 % | 8,9 % → 4,7 % |
| Knochenmatrizen | 2,3 % → 1,4 % | 9,1 % → 3,5 % |
| Aufbau starrer Teile mit `emit` | 28,9 % → 13,6 % | 24,6 % → 16,4 % |
| Wiederverwendung starrer Teile | 0,0 % → 16,3 % | 0,0 % → 14,7 % |
| Personenregister | 0,2 % → 0,1 % | 0,2 % → 0,1 % |
| Umrisse in der Figurenroutine | 0,0 % → 0,4 % | 0,2 % → 0,1 % |
| Rauch und Partikel | 0,3 % → 0,2 % | 0,1 % → 0,1 % |

Auf Prächtig sind die 110 regulären Skelettplätze in dieser Ansicht bereits vor den Trupps durch Bewohner belegt. Die Soldaten tragen hier hauptsächlich starre Teile. Der Profiler erfasste bei ihnen auf Prächtig keine Skelettpose. Auf Fein liegt ein Teil der Trupps innerhalb der kleineren Reichweite für Skelettfiguren. Waffen und Rüstungen nutzen dieselbe Ausgabe wie andere starre Teile. Für die Kombination aus Sichttest und Kopieren in Kamera-, Schatten- und Spiegelinstanzen entfallen nach dem Umbau rund 20 % auf `Part.submit` auf Prächtig. Die anschließende Verarbeitung der Umrisse im Renderer liegt außerhalb von `people.update`.

### Änderungen

- Unter 20 m und für die Person im Fokus wird die Haltung in jedem Bild berechnet. In der Ferne erhalten Bewegung und Kampf ab 20, 32 und 48 m gestaffelt 20, 15 und 12 neue Haltungen je Spielsekunde. Für ruhende Bewohner reichen 10. Das Personenregister, die Bewegungsrichtung und die Position bleiben aktuell. Vom Spieler angesprochene Personen, Werkzeug, Laternen, Geschütze, Reiter und Sonderaktionen bleiben bei ihrer bisherigen Behandlung.
- Die letzte Haltung gehört dem einzelnen Menschen. Ein Wechsel der sichtbaren Instanzzeile kann sie dadurch nicht jemand anderem zuordnen. Hand, Waffe und Rüstung erhalten dieselbe Verschiebung und Drehung. Neu sichtbare Körperteile gehen auch in einen erst später benötigten Schatten- oder Spiegelpass ein. Es gibt keine neuen Shader oder Übertragungsformate. Die gespeicherten Haltungen kosten zusätzliche CPU-Daten, pro belegter Skelettkopie 1.728 Byte plus Transformationsmatrizen für starre Teile.
- Ein Sichttest für die gesamte Figur spart Einzeltests bei vollständiger Abdeckung. Dasselbe gilt für Pflanzbezirke. Weglängen werden einmal je Route berechnet. Mehrere Bilder desselben Zustands teilen die Prüfung der Wege. Die Schatten der Skelettfiguren nutzten schon vor dem Umbau ab 9 m die einfachste Geometrie.

### Was beim ersten Angriff hochgeladen wird

Im Studio ersetzt `battle` die bisherige Stadt auf einmal. Das kostet auf Prächtig 1.293 Zeichenaufrufe und 145,39 MB, auf Fein 438 und 65,77 MB. Allein der Aufbau derselben Stadt **ohne Trupps** braucht bereits 144,60 bzw. 65,03 MB. Im Spiel löst der Marsch über freies Gelände diesen Neuaufbau nicht aus. Änderungen an Bauwerken und die Besetzung von Stationen können weiterhin Geometrie ändern.

Für die zweite Messung steht die Stadt schon. Nach einem Bild ohne Soldaten erscheinen erstmals 16 Trupps, dann weitere 16. Das Studio prüft über `world.refresh(s, true)` jeweils den Bauzustand und erzwingt die Aktualisierung von Schatten und Hintergrund. Gemessen sind übertragene Pufferdaten und Knochenzeilen in dezimalen MB. Die Aufrufe zählt Three, die Rasterisierung ist in diesem Lauf abgestellt. Der Messwert umfasst auch alle Bewohner und die Umgebung.

| Wechsel | Zeichenaufrufe | Dreiecke ohne Vorladen | MB ohne Vorladen | MB mit Vorladen | MB im Folgebild |
|---|---:|---:|---:|---:|---:|
| Fein, 0 → 16 | 439 | 1.080.496 | 1,749 | 0,332 | 0,243 |
| Fein, 16 → 32 | 439 | 1.265.830 | 0,382 | 0,382 | 0,304 |
| Prächtig, 0 → 16 | 928 | 6.198.943 | 2,506 | 1,139 | 0,382 |
| Prächtig, 16 → 32 | 928 | 6.866.451 | 1,360 | 1,360 | 0,435 |

Die bestehende Probebühne im Ladebild zeichnet einmal 16 zusätzliche, außerhalb des Bildes liegende Objekte mit dem vorhandenen Tiefenmaterial. So gelangen die Geometrien für beide Wachenfarben, Köpfe, Arme, Speere, Schilde und die Umrissform früh auf die Grafikkarte. Der isolierte Upload umfasst 1,406 MB auf Prächtig und 1,455 MB auf Fein. Das kostet auch in friedlichen Partien Speicher. Individuelle Wappen und andere Waffen können später eigene Geometrie benötigen. Für den Vergleich isoliert `PRIME=1` diese Geometrie auf einer eigenen Bühne, weil das Studio den Ladebildschirm überspringt. Die Messung belegt die verschobenen Bytes. Wie lang der Ladevorgang auf echter Hardware dauert, bleibt offen.

Bei beiden Wechseln gibt es keine neuen Programmverknüpfungen. Die Zahl der Zeichenaufrufe bleibt gleich. Auf Fein lag die Dreieckszahl im Lauf mit Vorladen durchgehend um 7.226 höher, auch in der Stadt ohne Soldaten. Die Ursache dafür ist offen. Auf Prächtig kommen bei 16 Trupps 2.414 starre Instanzen für die Kamera, 2.304 für die Sonne und 3.599 für die Spiegelung zusammen. Das Folgebild kommt mit 2.196 für die Kamera aus und behält Schatten und Spiegelung. Die 271 Zeichenaufrufe im Folgebild entsprechen dem Ausgangsstand. Für eine frische Spiegelung, Umrisse und Schatten bleibt der Zeichenaufwand hoch.

### Sichtkontrolle und Tests

Die sechs Bildpaare in `.helfer/schlacht.png` zeigen jeweils das dritte Bild in WebKit. Damit sind bereits gespeicherte Posen im Einsatz. Normierte Farbabweichung (RMSE) im Originalbild auf Fein und Prächtig bei 6 m Entfernung 0,004 % und 0,011 %, bei 26 m 0,498 % und 0,525 %, bei 54 m 0,241 % und 0,236 %. In der Nähe bleiben die Speere an den Händen. An Standbildern lässt sich die Flüssigkeit der Bewegungen nicht beurteilen. Der Test für die Griffposition vergleicht die Verschiebung und Drehung gepackter Hand- und Armknochen mit der Matrixrechnung für starre Teile. Ein zweiter Test prüft den Sichttest an den Grenzen des Kameravolumens.

Alle zwölf Render-Tests mit WebKit, die Typprüfung, die Formatprüfung und der Vite-Build liefen erfolgreich. Die acht Chromium-Profile, die Mediane beider Stände und die Zähler der Übertragungsläufe liegen in `.helfer/schlacht-profile.zip`. Die Änderungen betreffen die Figuren in `people.ts`, `human.ts` und `humanPose.ts`, die Sichttests in `visibility.ts` und `stands.ts`, das Ladebild in `world.ts` und die Messungen und Tests in `scripts/seasons.mjs` und `tests/render.spec.ts`. Die Klasse `Batch`, die Knochentextur und die Shader bleiben unverändert.

### Wiederholen

Jeweils den Vite-Port des zu prüfenden Stands angeben. Das aktuelle Skript läuft gegen beide Stände, die Option `PRIME=1` setzt den Umbau voraus. Bei knappen Ressourcen die Browserläufe einzeln ausführen.

```sh
export PORT=5331 Q=high,normal SIEGE=1
CPU_ONLY=1 PROFILE=1 node scripts/seasons.mjs .local/profil
node scripts/seasons.mjs .local/wechsel
COLD=1 node scripts/seasons.mjs .local/erster-angriff
# Nur im optimierten Stand
COLD=1 PRIME=1 node scripts/seasons.mjs .local/vorgeladen
PICTURES=1 BROWSER=webkit node scripts/seasons.mjs .local/bilder
```

## Verbrauch je Lage

`PORT=4273 node scripts/verbrauch.mjs .local/verbrauch.json` misst in „Voll“ (Jahr 5, 53 Gebäude) acht Lagen nacheinander: Spiel bei 1× und 4×, Schwenk, Pause, Dialog, Leerlauf, verborgener Tab und Startbildschirm. Zeichenbefehle sind abgefangen. Gemeldet werden CPU aller Chromium-Prozesse, Hauptthread, Bilder je Sekunde, Teile des Bildes, Stilneuberechnungen, DOM-Änderungen und die Übergabe der Simulation. `ALLOC=1` ergänzt Allokationen, `PROFILE=1` ein CPU-Profil mit inklusiven Zeiten. `Q`, `SECONDS`, `SAVE` und `STATES` begrenzen den Lauf.

Nach 0.5.0 regelt `src/cadence.ts` die Bildrate. Während einer Eingabe, einer Kamerafahrt, eines Gefechts oder einer Verfolgung gilt die Rate des Bildschirms. Pause, Startbildschirm und 45 s ohne Eingabe (auf Akku 15 s) zeichnen 30 Bilder. Meldet der Browser den Akku, bleiben es höchstens 60. In diesen Lagen misst `pace.ts` nicht mit. Auf der VM sank die Prozess-CPU in Pause und Leerlauf von rund 0,95 auf 0,53 Kerne. Der Bericht samt Rohdaten liegt in `.helfer/verbrauch.md`.
