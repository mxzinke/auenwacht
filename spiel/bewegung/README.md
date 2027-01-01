# Figuren und Bewegungen

Im Ordner `spiel/bewegung` erzeugt `./bauen.sh` mit uv die Figuren und Bewegungen für `spiel/godot/leute`. Die Versionen von Python, NumPy, SciPy und Pillow stehen im [Bauskript](bauen.sh).

## Nahprobe

Unter Linux brauchst du Godot 4.8, Xvfb, Python 3 und ImageMagick mit `montage`. Setze `GODOT` auf den Pfad zum Programm. Mit diesem Aufruf kannst du den Gang eines Mannes von vorn und von der Seite vergleichen.

```sh
BOGEN=1 ./schau.sh mann_gehen
```

Der Bogen liegt in `schau/ausgabe`. Namen für weitere Proben findest du in [clips.json](../godot/leute/clips.json) und [tiere.json](../godot/leute/tiere.json). Der Bau prüft unter anderem die Stellung der Füße und bricht ab, wenn eine Bewegung im [Verzeichnis](PRUEFUNG.md) fehlt.

## Herkunft

In `vorlage/` liegen Körper, Trachten und Texturen für die Figuren. Die Körper basieren auf dem CC0-Grundmodell von MakeHuman aus [MPFB2](https://github.com/makehumancommunity/mpfb2) in der Fassung 30c159e. Kleidung, Haare und Bemalung stammen aus Auenwacht, siehe [Herkunft der Spielgrafik](../../docs/ASSETS.md). Die Kinder verwenden kürzere Beine, schmalere Schultern, einen größeren Kopf und ein verkürztes Untergesicht. Alle Bewegungen und Geräte entstehen hier aus eigenen Formeln. Es gibt keine fremden Animationsdateien.
