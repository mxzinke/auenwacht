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

Die Spieladresse mit `?probe` öffnet die Leistungsprobe. Sie zeigt sieben Kamerafahrten je Stufe, jeweils 0,6 s Vorlauf und 4,5 s Messzeit. Das ergibt rund 143 s plus Ladezeiten. Fensterwechsel und Größenänderungen starten die laufende Messung neu. Die Auflösung bleibt je Stufe fest. Der kopierbare Bericht enthält Grafikchip, Pixelmaße, mittlere Bildzeit, P95, P99 und die Zahl der Intervalle über 50 ms. Gemessen wird der Abstand der Browserbilder per `requestAnimationFrame`, einschließlich Wartezeit auf die Grafik. Simulation, Netz und Spieloberfläche sind aus.

Nur die Empfehlung pro Displaygröße bleibt lokal gespeichert. Die Probe ändert keinen Spielstand und versendet keine Ergebnisse. Die Automatik nimmt die höchste Stufe, die in jeder Szene mindestens 55 Bilder/s erreicht (normal 45), P95 ≤ 33,5 ms und P99 ≤ 50 ms. Sonst startet sie niedrig. Ohne Probe starten Intel UHD, Software und unbekannte Geräte niedrig, bekannte schnellere Grafikchips normal oder hoch. Die laufende Anpassung darf weiter absenken. Eine manuelle Wahl geht vor.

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
