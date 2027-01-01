# Ein Motiv ansehen

Baue das Spiel nach der [Anleitung](../../CONTRIBUTING.md#up-and-running). Für die folgenden Befehle im Ordner `spiel` brauchst du unter Linux außerdem Xvfb, NumPy und eine aktuelle Version von Pillow. Lass `GODOT` auf das Programm zeigen.

```sh
./bauen.sh --schnell
werkzeug/live an godot/titel.json
werkzeug/element stadt
werkzeug/element merke stadt
werkzeug/element stadt abend
werkzeug/live aus
```

Der erste Aufruf von `element` nimmt die [Titelstadt](stadt.md) auf. Unter `~/.cache/auenwacht-ablage/elemente/stadt/jetzt` findest du die Bilder und einen Bogen. Mit `merke` verschiebst du die Bilder nach `vorher`. Die letzte Aufnahme zeigt den Abend im Vergleich.

Für ein eigenes Motiv kopierst du das Blatt unter einem neuen Namen. Jede Zeile unter „Ansichten“ enthält Bildname, Spielstand und Befehle, getrennt durch senkrechte Striche. Gib den Pfad zu deinem Spielstand ohne Leerzeichen an. Mit `sicht` bestimmst du Zielpunkt X und Z, Drehung, Abstand und Neigung. `werkzeug/element liste` zeigt alle Blätter. Für einen Rundblick oder einen Vergleich der Jahreszeiten hilft `werkzeug/element --help`.

Mit `uhr 1 12 1` siehst du den zweiten Sommertag um zwölf Uhr. Jahreszeiten und Tage zählen ab null. Wähle für den Vergleich einen Tag ohne Fest, damit Buden und Schmuck das Motiv nicht verdecken.

Bestätigte Fehler gehören in die [Liste zur Alpha](../../docs/ALPHA.md).
