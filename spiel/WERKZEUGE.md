# Werkzeuge

## Fünf Werkzeuge für den Alltag

Die Aufrufe gelten ab `spiel/` unter Linux. Für den ersten Start brauchst du die [Bauanleitung](../CONTRIBUTING.md#up-and-running). Setze `GODOT` auf den Pfad zur ausführbaren Datei. Für Aufnahmen ohne Bildschirm brauchst du `xvfb-run`.

| Befehl | Aufgabe |
|---|---|
| [`werkzeug/bau`](werkzeug/bau) | Baut die Erweiterung im Profil `schnell` und stellt sie in `godot/bin` bereit. Mit `check` prüft es nur den Code. |
| [`werkzeug/proben WORT`](werkzeug/proben) | Führt Tests mit diesem Namensbestandteil aus. Ohne Suchwort laufen die schnellen Proben. |
| [`werkzeug/live an godot/titel.json`](werkzeug/live) | Öffnet einen Spielstand für wiederholte Befehle und Bilder. Mit `werkzeug/live aus` beendest du das Spiel. |
| [`werkzeug/runde`](werkzeug/runde) | Vergleicht feste Ansichten mit dem freigegebenen Stand. Ein Suchwort beschränkt die Auswahl. |
| [`werkzeug/dran wer`](werkzeug/dran) | Zeigt, was läuft und was wartet. Eigene längere Aufrufe stellst du mit `werkzeug/dran bau BEFEHL` an. |

## Ein Bild aufnehmen

```sh
werkzeug/bau
werkzeug/live an godot/titel.json
werkzeug/live 'gross 5003; uhr heute 12; sicht 0 0 200 40 .5; foto mittag.png'
werkzeug/live 'zeit; lager'
werkzeug/live aus
```

`live` erwartet den Werkzeugbau. Es verwendet einen lokalen Unix-Socket. Gib einen Dateipfad an, wenn du keinen vorbereiteten Stand hast. Kurznamen wie `hand` suchen eine JSON-Datei unter `~/.cache/auenwacht-ablage/briefe/staende/`. Die [Ansichten der Fotorunde](werkzeug/ansichten.txt) brauchen die dort genannten Stände.

| Befehl im offenen Spiel | Wirkung |
|---|---|
| `stand DATEI` | Lädt einen anderen Spielstand. |
| `gross SAAT`, `gruendung SAAT`, `tal SAAT` | Erzeugt ein Lager im großen Land, ein Lager im kleinen Tal oder ein Dorf im kleinen Tal. |
| `uhr heute STUNDE` | Ändert die Uhrzeit desselben Tages. Übersprungene Arbeit findet dabei nicht statt. |
| `sicht X Z DREH WEIT NEIG` | Setzt die Kamera sofort. `am HAUS X Z DREH WEIT NEIG` nimmt das Haus als Bezugspunkt. |
| `warte N`, `tempo V` | Lässt Bilder verstreichen oder ändert das Spieltempo. |
| `wahl haus ID`, `wahl mensch ID`, `wahl nichts` | Ändert die Auswahl ohne Mausklick. |
| `mensch ID`, `bau ID`, `lager`, `zeit` | Gibt den Zustand einer Person, eines Gebäudes, der Vorräte oder der Uhr aus. |
| `foto DATEI.png` | Wartet auf den fertigen Bildaufbau und speichert die Aufnahme. |

Die Befehlslisten stehen in [live.rs](bild/src/live.rs) und [spur.rs](bild/src/spur.rs). Eine Spur enthält einen Befehl je Zeile. Mit `werkzeug/live DATEI.txt` läuft sie im offenen Spiel. Für eine eigene Sitzung gibt es `./spiel.sh DATEI.txt`. Nutze dort `blick` und `bild` für Kamera und Aufnahme. [film.sh](film.sh) erzeugt aus einer Filmspur ein Video mit Ton.

Geänderte Shader liest das offene Spiel selbst ein. Für Bilder und Modelle gibt es `werkzeug/live bilder`. Nach Rust-Änderungen baut `werkzeug/live bau` die Erweiterung und startet neu. Nach einem getrennten Bau beendest du die alte Sitzung vor dem nächsten Start. `werkzeug/live wo` nennt die Protokolldatei. Das offene Spiel läuft stumm und mit festem Takt. Es eignet sich weder für Tonproben noch zur Messung der Bildrate.

[Spieltrailer](trailer/film.py) mit den dort genannten Prüfständen, NumPy und Pillow aufnehmen. Für den Rohschnitt nacheinander `python3 trailer/film.py probe` und `python3 trailer/film.py schnitt probe` ausführen.
Für beide Endfassungen in beiden Aufrufen `probe` durch `gross` ersetzen. Die Filme liegen unter `~/.cache/auenwacht-ablage/schaufenster/trailer/`.

## Fehler eingrenzen

* [proben](werkzeug/proben) lässt im kurzen Lauf die Einträge in [langsam.txt](werkzeug/langsam.txt) aus. `werkzeug/proben strasse::` filtert nach Modul. `zeiten` zeigt die Dauer der Regeltests. `voll` schließt Bild, Landschaft und Zimmerei ein. Trage neue Testdateien in [alle.rs](regeln/tests/alle.rs) ein.
* [fehler](werkzeug/fehler) sucht mit `werkzeug/fehler STAND SEKUNDEN` zuerst in den Regeln und dann im Bild nach Überschneidungen, Sprüngen und Waren ohne Ort. Vergleiche dieselbe Stelle vor und nach der Änderung. Ein Angler auf einem Steg kann wie eine Überschneidung aussehen.
* [glieder](werkzeug/glieder) misst Füße, Hände und Gelenke mit `werkzeug/glieder NAME STAND SEKUNDEN`. [figuren](werkzeug/figuren) berechnet betroffene Figuren und Bewegungen neu. `werkzeug/figuren ganz` verwirft den Zwischenspeicher. Einzelheiten stehen in der [Bewegungsprüfung](bewegung/PRUEFUNG.md).
* [sichern](werkzeug/sichern) prüft unter anderem beschädigte Speicherfächer und abgebrochene Messungen. [schliessen](werkzeug/schliessen) schließt das Fenster in verschiedenen Ladephasen und kontrolliert die Spielstände.
* [kirchenlauf](werkzeug/kirchenlauf) vergleicht den Kirchenbau in mehreren Tälern. [jahreslauf](werkzeug/jahreslauf) führt einen Stand mit verschiedenen Spielweisen fort und benötigt eine eingerichtete Umgebung für `fern`.

Für eigene längere Befehle kennt `dran` die Gruppen `bau`, `probe`, `figur` und `spiel`. Die folgenden Beispiele laufen ohne Godot.

```sh
werkzeug/dran bau cargo run --release -p regeln --example beobachte -- STAND.json
werkzeug/dran bau cargo run --release -p regeln --example taeler -- mass 5000 40
```

Der erste Aufruf sucht Auffälligkeiten im Tagesablauf. Der zweite vergleicht Baugrund und Rohstoffe über mehrere Saaten. Ersetze `STAND.json` durch einen vorhandenen Spielstand.

## Bilder vergleichen und messen

* [element](werkzeug/element) kennt mit `liste` alle [Motivblätter](elemente/README.md). `werkzeug/element NAME` erzeugt die Ansichten. `werkzeug/element merke NAME` legt den Vergleichsstand fest.
* Die Fotorunde markiert auffällige Ansichten mit einem Stern. `NAME-anders.jpg` zeigt Referenz, neues Bild und Unterschiede. Erst nach Sichtprüfung ersetzt `werkzeug/runde gut` die gemeinsame Referenz. [lichtmass.py](lichtmass.py) misst mit `python3 lichtmass.py BILD.png` Helligkeit, Farbe und Sättigung.
* [messen.sh](messen.sh) misst mit `./messen.sh SPUR.txt` die Prozessorzeit. In der Spur beginnt `profil NAME BILDER` einen Abschnitt. [passe](werkzeug/passe) misst mit `werkzeug/passe SPUR.txt STAND` die Arbeit des Grafikchips. `fort WORT` trennt die Abschnitte.
* [durchgaenge](werkzeug/durchgaenge) zählt unter Vulkan den Speicherverkehr je Bild. [gleich](werkzeug/gleich) vergleicht angehaltene Ansichten mit verschiedenen Einstellungen des [eigenen Godot](eigenes-godot/LIESMICH.md). Die Ergebnisse stehen unter [Messungen](../docs/messungen/README.md).

## Startbild und Pakete

[titelbild](werkzeug/titelbild) nimmt die Titelstadt bei unterschiedlichem Licht auf. [studio](werkzeug/studio) zeichnet mit [kronen.rs](werkzeug/kronen.rs) den Wald von oben. Nach dem Bau mit `werkzeug/dran bau python3 werkzeug/studio` aufrufen. Mit `klangwerk/auftritt.py studio lang` entstehen die Nacht am Wasser und das erste Krähen im Dorf. [auftrittfilm](werkzeug/auftrittfilm) nimmt mit `werkzeug/auftrittfilm AUS.mp4 kurz` den kurzen Auftritt auf. Mit `werkzeug/auftrittfilm AUS.mp4 lang 31 --studio` beginnt der Film beim Studiozeichen. Ein zusätzliches `--ladebogen` hält für eine Bildprobe die Fenster bei 0, 25, 60 und 100 Prozent je eine Sekunde lang fest. Die Python-Skripte [schild](werkzeug/schild.py), [vogtfenster](werkzeug/vogtfenster.py), [buchsiegel](werkzeug/buchsiegel.py), [bildnisse](werkzeug/bildnisse.py), [wappen](werkzeug/wappen.py) und [waechterbild](werkzeug/waechterbild.py) beschreiben ihre Eingaben im Dateikopf.

[freigabe](werkzeug/freigabe) baut die Bibliothek für die Ladezeitmessung. [ladezeit](werkzeug/ladezeit) vergleicht Starts mit leerem und vollem Shadercache. Wähle `neu`, `klein`, `gross` oder `titel`.

[fassung](werkzeug/fassung) zeigt die aktuelle Nummer und setzt mit einer Zahl die nächste Fassung. [packen.sh](packen.sh) baut mit `linux`, `mac` oder `windows` ein einzelnes Paket, ohne Angabe alle. [shaderbacken](werkzeug/shaderbacken) übersetzt Shader für die jeweilige Plattform. [shadertraeger](werkzeug/shadertraeger) erzeugt die Materialien, [shaderstand](werkzeug/shaderstand) ermittelt den Stand der Quellen.
