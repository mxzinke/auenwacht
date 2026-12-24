# Bewegungen für Auenwacht

`spiel/bewegung/bauen.sh` erzeugt und prüft das Paket in `spiel/godot/leute/`. Das Skript verwendet uv, Python 3.12, NumPy und SciPy. uv lädt die festgelegten Versionen beim ersten Aufruf. Mit den passenden Python-Paketen geht auch `python3 spiel/bewegung/bewegung.py`.

## Nahprobe

```bash
spiel/bewegung/schau.sh mann_hacken frau_gehen_schulter kind_spielen
FIGUR=1_0 BOGEN=1 spiel/bewegung/schau.sh kind_gehen
```

Die Probe läuft unter Linux mit Bash, Python 3, Godot 4.8, Xvfb und ImageMagick (`montage`). Sie nutzt die Vulkan-GPU wie die Technikprobe. Der Pfad zum Godot-Programm lässt sich mit `GODOT` setzen. Die GLBs werden direkt über GLTFDocument geladen. Der Prüfer braucht keinen Import des Spielprojekts.

In `schau/ausgabe/` entstehen je Clip Einzelbilder, ein JPG-Kontaktbogen mit zehn Bildpaaren und bei vorhandenem ffmpeg ein stummes MP4 mit 30 Bildern/s. Je Paar steht links die Vorderansicht und rechts das Profil. Treffer liegen auf dem jeweils nächsten Bild. `BOGEN=1` rendert nur die zehn Bildpaare. `FIGUR=1_0` wählt die zweite Tracht in höchster Detailstufe und schreibt in einen eigenen Unterordner. Die erste Ziffer reicht bei Erwachsenen von 0 bis 3 und bei Kindern von 0 bis 1. Die zweite Ziffer bezeichnet die Detailstufe 0 bis 2. Die [Prüfliste](PRUEFUNG.md) beschreibt den Stand.

## Anbau im Spiel

Eine Einheit entspricht einem Meter. +Y weist nach oben, +Z in Blickrichtung und +X zur linken Körperseite. Nur ein Netz der gewünschten Figur und Stufe einblenden. Alle Trachten einer Körperform teilen ihr Skelett mit 31 Knochen. Der Clipname beginnt mit `mann_`, `frau_` oder `kind_`.

`clips.json` enthält unter `clips` die Metadaten je Animation. `dauer` und `treffer` sind Sekunden. Treffer beim Überschreiten des Zeitpunkts auslösen und beim Schleifenwechsel beide Teilintervalle prüfen. `schleife` am AnimationPlayer setzen. `heben` und `ablegen` laufen einmal. Die Fortbewegung steckt im Spiel. Pro Sekunde Clipzeit verschiebt das Spiel die Figur um `tempo` Meter nach +Z. Bei vorgegebener Weggeschwindigkeit die Abspielrate mit Weggeschwindigkeit geteilt durch `tempo` skalieren. Ruhende Clips haben Tempo null.

Für Gegenstände bestimmt `geraet` den Mesh-Namen in `geraete.glb`. `hand` beschreibt die Trageweise. Maßgeblich für die Befestigung ist `knochen`. Auch Schulter und beidarmige Lasten hängen an der rechten Hand. Das Gerät erhält die globale Transformation des Skeletts, multipliziert mit `get_bone_global_pose(index)` und anschließend mit dem lokalen Transform aus `ort` und `drehung` (Quaternion in der Reihenfolge x, y, z, w). Die Geräteachsen stehen unter `geraete`. Der Korb kann durch den Fischkorb oder ein Bündel mit gleichem Griffabstand ersetzt werden. Die Schüssel sitzt links. Die Angel endet lokal bei ungefähr (0, 1,848, 0,242). Die Schnur zum Wasser muss das Spiel je nach Wasserhöhe ziehen.

Die Arbeitsziele in `schau/schau.gd` sind einfache Messkörper. Beim Mann liegt die Baumachse bei X 0,345 und Z 1,06, die Holzoberkante auf dem Klotz bei Y 0,66 und Z 1,09. Der gesägte Stamm liegt quer bei Y 0,83 und Z 0,69, die Wand bei Z 0,80. Die Hilfsgeometrie gehört zur Probe.

## Herkunft

Die gepackten Körper in `vorlage/` und die vier PNGs sind Kopien der Auenwacht-Modelldaten und Atlanten. Die Trachten enthalten die Auswahl von Kleidungsstücken, Farben und Gesichtsformen der bisherigen Figuren und zwei Kindertrachten. Das Werkzeug benötigt weder Browsercode noch die alte Technikprobe. Die Körper basieren auf dem CC0-Grundmodell von MakeHuman aus [MPFB2](https://github.com/makehumancommunity/mpfb2) in der Fassung 30c159e. Kleidung, Haare und Bemalung stammen aus Auenwacht, siehe [Herkunft der Spielgrafik](../../docs/ASSETS.md). Die Kinder verwenden kürzere Beine, schmalere Schultern, einen größeren Kopf und ein verkürztes Untergesicht. Alle Bewegungen und Geräte entstehen hier aus eigenen Formeln. Es gibt keine fremden Animationsdateien.
