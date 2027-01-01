# Werkzeuge

Die Beispiele laufen unter Linux im Ordner `spiel`. Folge zuerst der [Bauanleitung](../CONTRIBUTING.md#up-and-running). Lass `GODOT` auf die ausführbare Datei zeigen. Für Aufnahmen brauchst du `xvfb-run` und einen Vulkan-Treiber.

## Ein Bild aufnehmen

```sh
./bild.sh "$PWD/dorf.png" --stand "$PWD/godot/titel.json" --stunde 17
```

[bild.sh](bild.sh) startet Godot für eine Aufnahme. Für eine Folge von Befehlen liest [film.sh](film.sh) eine Spur und schreibt mit FFmpeg einen Film. Die Befehle sind in [spur.rs](bild/src/spur.rs) beschrieben.

## Im laufenden Spiel nachsehen

Der Zugang für [live](werkzeug/live) gehört zum Profil `schnell`. Mit dem folgenden Bau ersetzt du die lokale Bibliothek. Für die normale Fassung baust du danach mit `./bauen.sh` neu.

```sh
./bauen.sh --schnell
werkzeug/live an godot/titel.json
werkzeug/live 'zeit; lager'
werkzeug/live 'sicht 0 0 200 60 .5; foto blick.png'
werkzeug/live aus
```

Ein Dateipfad lädt deinen eigenen Stand. Kurznamen wie `hand` setzen eine gleichnamige JSON-Datei unter `~/.cache/auenwacht-ablage/briefe/staende/` voraus. Auch die [Fotorunde](werkzeug/runde) braucht die in [ansichten.txt](werkzeug/ansichten.txt) genannten Stände. Für einen [Vergleich einzelner Motive](elemente/README.md) genügt die Titelstadt.

## Änderungen prüfen

* Mit `cargo run --release -p regeln --example lauf -- 2 1` spielt ein [Testspieler](regeln/tests/hilfe/spieler.rs) zwei Tage mit Saat 1. Für einen Vergleich vor und nach einem Umbau gibt es [abdruck](regeln/examples/abdruck.rs).
* Für die [Nahprobe](bewegung/README.md) kannst du einzelne Bewegungen auswählen. Die [Landschaftsvorschau](landschaft/schau/README.md) zeigt Gelände und Pflanzen ohne das übrige Dorf.
* Vergleiche bei der Ladezeit den ersten Start und das erneute Laden getrennt. Prüfe bei Änderungen am Zeichnen auch Nacht, Wasser und Niederschlag. [gleich](werkzeug/gleich) vergleicht Ansichten mit der [eigenen Godot-Fassung](eigenes-godot/LIESMICH.md).

## Pakete bauen

[packen.sh](packen.sh) baut unter Linux die Pakete für Linux, Windows und Macs mit Apple-Chip. Ein einzelnes Ziel wählst du mit `linux`, `windows` oder `mac`. Ohne Argument zeigt [werkzeug/fassung](werkzeug/fassung) die Versionsnummer an.
