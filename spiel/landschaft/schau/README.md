# Die Landschaft allein ansehen und messen

Im Ordner `spiel/landschaft/schau` baut dieser Aufruf die Erweiterung, importiert alle Bilder und schreibt `bilder/Mittag.png`.

```sh
./bild.sh Mittag 17 20 39 -2.5 .64 13 4 42 130
```

Hinter dem Namen folgen Zielpunkt X und Z, Entfernung in Metern, Drehung und Neigung in Radiant, Stunde, Tag ab null, Saat und Anzahl der Messbilder. Eine weitere Zahl zeigt den nächstgelegenen Baum nach dieser Zahl von Sekunden im Fall. Ohne Argumente gelten die Mittagswerte mit 90 Messbildern. Die Probe legt zwei sich kreuzende Wege, einen Hof, einen Acker und ein Beet in die sonst unveränderte Spielwelt.

```sh
./bild.sh Wald -51 22 39 1.4 .62 13 4 42 100
./bild.sh Morgen 26 23 22 -1.75 .39 7 2
./bild.sh Regen 23 19 9 -1.7 .32 16 5
./bild.sh Herbst 18 21 24 -2.7 .43 17 9
./bild.sh Schnee 17 20 39 -2.5 .64 11 15
./bild.sh Mond 17 20 39 -2.5 .64 23 4
./bild.sh Faellung 25 21 10 -.57 .46 16 6 42 20 2.12
```

Die Ausgabe nennt den Grafikchip, Median und 95. Perzentil der GPU-Zeit des Viewports, Aufrufe und Dreiecke. 35 Bilder zum Aufwärmen und das Auslesen des PNGs zählen nicht mit. Die Kamera und die Spielzeit bleiben während der Messung fest. Wind, Wolken und Niederschlag bewegen sich weiter. Weitere GPU-Verbraucher beeinflussen die Messung.

Die Probe nutzt Forward+, 4× MSAA und 1280 × 800. Über `GODOT` lässt sich der Pfad zur ausführbaren Godot-4.8-Datei setzen. `GROESSE=2560x1664`, `MSAA=2`, `MSAA=0` und `OHNE_SCHATTEN=1` dienen zum Vergleich. Linux braucht Xvfb und Vulkan. Auf dem Mac öffnet sich ein Fenster.

## Tageslicht über vier Jahreszeiten vergleichen

```sh
mkdir -p bilder
REIHE=1 ./bild.sh Zeiten 0 -12 47 .25 .61 12 1 1 | tee bilder/stunden.log
```

Dieser Modus hält die Kamera fest, setzt die Uhr vor jeder Aufnahme und schreibt 52 PNGs in den Ordner `bilder`. Für Frühjahr, Sommer, Herbst und Winter stehen die Tage 1, 6, 9 und 14. Die letzte Aufnahme jeder Reihe zeigt 1 Uhr des Folgetags. Der Dateiname verwendet dafür 2500. In diesem Modus ersetzen die festen Zeiten und Tage die beiden entsprechenden Argumente.

Jede mit `LICHT,` beginnende Zeile enthält Ausgangstag, Uhrzeit, gemittelte Bildhelligkeit und Bildpfad. Gemessen wird der Helligkeitseindruck im fertigen sRGB-Bild als Y′ mit den Gewichten 0,2126 für Rot, 0,7152 für Grün und 0,0722 für Blau, von 0 bis 255. Die Messung schließt auch Wetter und Schneedecke ein. Der Bildabruf blockiert die GPU. Der Zeitvergleich läuft deshalb separat.

## Drei Täler und Bauarbeiten

Die Saaten 42, 43 und 44 wählen Auental, Weiherfeld und Steingrund. Die Talreihe stellt je sechs Kameras um 13 Uhr im Frühjahr, Sommer, Herbst und Winter auf. Die erste Ziffer hinter dem Namen bezeichnet Fels, Ufer, Talblick, Nahsicht, Talrand und Steinbruch aus der Höhe (0 bis 5). Die zweite Ziffer zählt die Jahreszeiten ab 0.

```sh
for saat in 42 43 44; do
    TALBILDER=1 ./bild.sh "Tal-$saat" 0 0 39 0 .6 13 4 "$saat"
done
EBNEN=1 ./bild.sh Bauplatz 0 0 39 .65 .67 13 4 42 21
```

Die Bauprobe hebt und senkt eine 26 m breite Fläche in fünf Schritten über vier Kacheln hinweg. Die Zeilen mit `EBNEN` nennen Bildnummer und CPU-Zeit für die Aktualisierung der Landschaft in Mikrosekunden. Dafür wird nur die Welt in der Probe geändert.

Für Einzelmessungen blendet `OHNE=Boden` Gelände und Wasser aus. `OHNE=Kraut` entfernt den Bewuchs einschließlich Felsen und Feldern. `OHNE=Wald` entfernt Bäume, Stümpfe und ihre Schattenwerfer. Diese Optionen gelten ausschließlich für die Probe.

Mit `ZIELHOEHE=5` liegt der Zielpunkt fünf Meter über dem Boden, etwa auf Höhe einer Baumkrone. Ohne diese Angabe sind es 0,6 Meter.
