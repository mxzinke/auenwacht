# Die Landschaft ansehen

Setze `GODOT` auf den Pfad zu Godot 4.8. Unter Linux brauchst du zusätzlich Xvfb. Führe im Ordner `spiel/landschaft/schau` diesen Befehl aus.

```sh
./bild.sh Mittag 17 20 39 -2.5 .64 13 4 42 130
```

Das [Skript](bild.sh) baut die Vorschau, liest die Bilder ein und startet Godot. Die Aufnahme liegt danach in `bilder/Mittag.png`. Bei Problemen mit dem Import hilft `bilder/import.log`.

Nach dem Namen folgen Zielpunkt X und Z, Abstand, Drehung und Neigung in Radiant, Stunde, Tag, Saat und Anzahl der Messbilder. Die Vorgaben stehen in [lib.rs](src/lib.rs).
