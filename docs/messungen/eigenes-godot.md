# Vorlage: ein eigenes Godot für die vierfache Glättung

Stand 26. Dezember 2026. Nur gelesen und gerechnet, nichts gebaut, auf dem Mac nichts gemessen. Zeilen beziehen sich auf Godot `4.8-stable`, Ordner `servers/rendering/`.

**Empfehlung:** Erst die nächste Mac-Messung abwarten. Zeigt „Nichts im Bild“ dort mit Glättung mindestens 3 ms mehr als ohne, lohnt sich der Umbau. Dann zuerst Schritt A und B, beide zusammen in einem Bau, C nur bei Bedarf. Die Mac-Vorlage käme aus einer GitHub-Maschine.

## Was heute je Bild passiert

Der Chip im Mac malt in kleinen Kacheln und hält alle vier Proben eines Punkts in schnellem Speicher auf dem Chip. Teuer wird es, wenn ein Durchgang endet und der nächste weitermalt: Dann wandern alle Proben in den Hauptspeicher und wieder zurück.

Bei 2560 × 1664 sind das je Umzug 136 MB Farbe (RGBA16F) und 68 MB Tiefe, unverdichtet gerechnet. Bei 2940 × 1846 sind es 174 und 87 MB.

| Durchgang | Stelle in `render_forward_clustered.cpp` | lädt | speichert |
|---|---|---:|---:|
| Tiefe vorab | 2225 | – | 68 |
| Kontaktschatten (unser Haken, liest nur Probe 0) | 2257 | – | – |
| Festes und Himmel | 2316 | 68 | 204 |
| Laub, Wasser, Rauch | 2518 | 204 | 136 |
| Farbe auflösen | 2534 | 136 | – |

Zusammen rund **820 MB je Bild**. Ist Wasser im Blick, kommt ein weiteres Auflösen dazu.

Der letzte Schritt ist auf dem Mac ein eigener Durchgang: `MDCommandBuffer::resolve_texture` (`metal3_objects.cpp`, 467) lädt die ganze vierfache Farbe neu, nur um sie aufzulösen. Dass gespeichert wird, entscheidet `rendering_device_graph.cpp` (346 und 2388): Beide Bilder gelten als wegwerfbar, aber jeder Folgeschritt, der sie braucht, erzwingt das Speichern.

## Was sich zusammenlegen lässt

Die Zeiten sind Obergrenzen: gesparte Menge geteilt durch 100 GB/s, den Speicherdurchsatz des M2. Der Chip verdichtet Bilder, der echte Gewinn liegt deshalb eher darunter. Auf der P530 lässt er sich nicht vorhersagen, sie malt nicht in Kacheln.

| | Schritt | spart je Bild | höchstens | Aussehen |
|---|---|---:|---:|---|
| A | Farbe am Ende des Laub-Durchgangs auflösen statt danach | 272 MB | 2,7 ms | gleich |
| B | Festes und Laub in einem Durchgang, wenn kein Wasser im Blick ist | 408 MB | 4,1 ms | gleich |
| C | Tiefe im festen Durchgang neu malen statt speichern und laden | 136 MB | 1,4 ms | zu prüfen |

**A. Auflösen im selben Durchgang.** `get_color_pass_fb` (186) bekommt eine Fassung mit Auflöseziel, der Aufruf in 2534 entfällt. Der Rahmen dafür ist da: `FramebufferPass.resolve_attachments` in `rendering_device.cpp` (3364), auf dem Mac umgesetzt in `metal3_objects.cpp` (1306). Der Mobile-Weg von Godot macht es bereits so (`render_forward_mobile.cpp`, 299). Kleiner Eingriff, geringes Risiko.

**B. Ein Durchgang für Festes und Laub.** Auch das kann der Mobile-Weg schon (`merge_transparent_pass`, 914 und 1332). In Forward+ ist es mehr Arbeit: Die Werte für den Laub-Durchgang (`_setup_environment`, 2507) müssen vor dem Beginn feststehen, und beide Listen müssen in dieselbe Zeichenliste. Bedingungen:
- Niemand liest zwischendurch das Bild. Wasser tut das, dann bleibt es bei zwei Durchgängen und nur A wirkt.
- Unser Haken vor dem Laub (`landschaft/src/vorab.rs`, `PRE_TRANSPARENT`) ist heute immer an. Er müsste ausgehen, solange kein Wasser zu sehen ist.
- „Leistung messen“ kann dann „Laub, Wasser und Kanten“ nicht mehr einzeln stoppen.

**C. Tiefe nicht aufheben.** Zwischen Tiefe und Festem rechnet unser Kontaktschatten, deshalb lassen sich die beiden nicht zusammenlegen. Man könnte die Tiefe beim Auflösen als einfaches Bild ablegen (Metal kann Probe 0 nehmen, genau die liest unser Haken) und im festen Durchgang neu malen. Dagegen spricht: Verdecktes wird dann womöglich doppelt gerechnet, und die weichen Blattränder verlassen sich auf die vorab gemalte Tiefe. Nur als Versuch.

**Nicht empfohlen:** ein Farbformat mit halber Größe. Es spart viel, kostet aber Genauigkeit, und in Nebel und Nachthimmel drohen Stufen.

## Wie wir die Mac-Vorlage bekämen

Eine Vorlage ist das leere Spielprogramm von Godot. Unser Paket setzt Bibliothek, Bilder und Signatur dazu. `packen.sh` signiert schon heute unter Linux, daran ändert sich nichts.

1. **GitHub-Maschine mit macOS (empfohlen).** Unser Repository ist öffentlich, die Maschinen sind dafür kostenlos. Ein von Hand gestarteter Ablauf holt `4.8-stable`, legt unsere Änderung als Patch darauf und baut nur, was wir brauchen: `scons platform=macos arch=arm64 target=template_release`. Godots eigener Ablauf (`.github/workflows/macos_builds.yml`) dient als Vorbild und nimmt `macos-26`. Ob Vulkan, ANGLE und AccessKit wegbleiben können, zeigt der erste Bau.
2. **Auf dem MacBook des Nutzers.** Braucht Xcode und dort Zeit und Platz. Nur als Ausweg.
3. **Von Linux aus (osxcross).** Godot unterstützt es (`platform/macos/detect.py`, 136), aber das Apple-SDK muss man sich selbst beschaffen, und dessen Lizenz erlaubt die Nutzung nur auf Apple-Rechnern. Rate ich ab.

Danach kommt das Programm als `godot_macos_release.universal` in eine Kopie von `macos.zip`, und `export_presets.cfg` nennt sie unter `custom_template/release`. Dieselbe Änderung gehört auch in eine Linux-Vorlage: Damit prüfen wir hier, ob das Bild gleich bleibt, bevor der Mac an der Reihe ist.

## Was es dauerhaft kostet

- Bei jeder neuen Godot-Fassung den Patch nachziehen und zwei Vorlagen bauen.
- Fehler im Zeichnen können dann auch von uns stammen. Die unveränderte Vorlage muss zum Vergleich baubar bleiben.
- A wäre auch für Godot selbst nützlich. Nähmen sie es an, fiele unser Patch dafür weg.

## Was vor der Entscheidung fehlt

1. Auf dem Mac „Nichts im Bild“ mit und ohne Glättung. Das ist die beste Schätzung dafür, was der Speicherweg wirklich kostet. In Build 1 brachte „Glättung ganz“ mit vollem Bild 11,93 ms, darin stecken aber auch Kanten und Laub.
2. Falls die Zahl dazwischen liegt: eine Aufnahme mit Xcode. Sie zeigt je Durchgang, was wirklich geladen und gespeichert wird und wie stark der Chip verdichtet.
