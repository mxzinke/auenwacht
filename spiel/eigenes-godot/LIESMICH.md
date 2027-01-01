# Die eigene Godot-Fassung

Für den [normalen Bau](../../CONTRIBUTING.md#up-and-running) genügt Godot 4.8. Die eigene Fassung kann mehrere Schritte beim Zeichnen zusammenlegen. So muss die Grafikkarte das Bild seltener in den Speicher schreiben und wieder einlesen. Ob das Zeit spart, hängt von der Grafikkarte und der Szene ab.

[vorab.rs](../landschaft/src/vorab.rs) prüft, ob Godot das Glätten der Kanten im selben Durchgang und das gemeinsame Zeichnen von festen und durchsichtigen Flächen unterstützt. Für die Beruhigung des Bildes vor dem Vergrößern springt [ruhe.rs](../landschaft/src/ruhe.rs) ein, wenn Godot die Einstellung fehlt.

Mit einer angemeldeten GitHub CLI holt `./hole.sh linux` oder `./hole.sh mac` die Vorlage zum Stand in [COMMIT](COMMIT). [pruefe.sh](pruefe.sh) prüft die Vorlage. Beim Packen wählt [packen.sh](../packen.sh) die vorhandene eigene Vorlage. Mit `STANGE=1` erzwingst du die Standardfassung.

Die vorbereiteten Shader müssen zur Fassung passen. [SHADER](SHADER) kennzeichnet den Stand der Shadertexte. Für den Vergleich auf derselben Maschine dient [gleich](../werkzeug/gleich).
