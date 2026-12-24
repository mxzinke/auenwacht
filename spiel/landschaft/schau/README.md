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
