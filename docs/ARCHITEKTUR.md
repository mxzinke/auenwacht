# Wie Auenwacht gebaut ist

Alle Pfade gehen von [spiel/](../spiel/) aus. Die [Bauanleitung](../CONTRIBUTING.md#up-and-running) beschreibt den Start mit Godot.

## Ordner und Rust-Pakete

Der [Cargo-Arbeitsbereich](../spiel/Cargo.toml) enthält `regeln` und `bild`. Die Bibliothek [bild](../spiel/bild/Cargo.toml) bindet auch `zimmerei` und `landschaft` über lokale Pfade ein. Beide haben eigene Arbeitsbereiche. Zu `landschaft` gehört die [Vorschau](../spiel/landschaft/schau/README.md).

| Ordner | Aufgabe |
|---|---|
| [regeln](../spiel/regeln/src/) | Rust berechnet Land, Zeit, Bewohner, Waren, Bauten und Herrschaften ohne Godot. |
| [zimmerei](../spiel/zimmerei/README.md) | Rust erzeugt Bauteile und Modelle in der Reihenfolge des Aufbaus. |
| [landschaft](../spiel/landschaft/src/) | Boden, Wasser, Pflanzen, Licht und Wetter erscheinen als Godot-Objekte und Shader. |
| [bild](../spiel/bild/src/) | Die Rust-Bibliothek verbindet Regeln und Godot. Sie verarbeitet Eingaben, baut die Szene auf und steuert Tafeln und Ton. |
| [godot](../spiel/godot/) | Hier liegen das Projekt, die Startszene, die Erweiterung, Shader und Spieldaten. |
| [bewegung](../spiel/bewegung/README.md) und [klangwerk](../spiel/klangwerk/) | Python bereitet Figuren, Bewegungen und Tondateien vor. |
| [werkzeug](../spiel/WERKZEUGE.md) und [elemente](../spiel/elemente/README.md) | Hier stehen Hilfen für Bau und Prüfung sowie ein Beispiel für den Bildvergleich. |

## Vom Klick zum nächsten Bild

1. Godot lädt über `auenwacht.gdextension` die Bibliothek und öffnet [spiel.tscn](../spiel/godot/spiel.tscn). Der Wurzelknoten ist die Rust-Klasse `Spiel` in [lib.rs](../spiel/bild/src/lib.rs). Beim Laden verteilen `bild/src/umzug.rs` und `landschaft/src/atem.rs` längere Arbeiten auf mehrere Bilder.
2. `input` und `unhandled_input` leiten Ereignisse an [eingabe.rs](../spiel/bild/src/spiel/eingabe.rs). Die Kamera verarbeitet Gesten. Tafeln liefern einen `Wunsch`. [wuensche.rs](../spiel/bild/src/spiel/wuensche.rs) trennt Bedienung wie das Öffnen einer Tafel von Spielbefehlen.
3. [Welt::befehl](../spiel/regeln/src/befehl.rs) prüft einen Auftrag und kann ihn mit `Nein` ablehnen. Auch die Bauvorschau fragt die Regeln. Die Tafel selbst verbucht keine Ware.
4. Godot ruft `process` auf. In [naechstes_bild](../spiel/bild/src/spiel/ablauf.rs) bestimmen vergangene Zeit, Pause und Tempo, wie viele feste [Regelschritte](../spiel/regeln/src/welt/takt.rs) fällig sind. Die Darstellung nutzt die Restzeit für Bewegungen zwischen den Schritten.
5. Die Szene aktualisiert Landschaft, Häuser, Menschen, Tiere, Geräusche und Kamera. [zeichnen.rs](../spiel/bild/src/spiel/zeichnen.rs) ergänzt Vorschau, Markierungen und Auswahl. Godot zeichnet die Szene und die Oberfläche.
6. [Nebenan](../spiel/bild/src/nebenan.rs) kann während des Zeichnens schon den nächsten Schritt rechnen. Nur ein Thread hat dabei Zugriff auf die Welt. Der nächste Zugriff wartet auf das Ergebnis. Nach einem abgebrochenen Schritt darf die beschädigte Welt weder weiterlaufen noch einen intakten Spielstand überschreiben.

## Regeln ändern

Eine neue Handlung des Spielers bekommt einen [Befehl](../spiel/regeln/src/befehl.rs). Halte die Prüfung in den Regeln, damit Vorschau und Ausführung dieselbe Antwort geben. Über [Zuschauer](../spiel/regeln/src/zuschauer.rs) erfahren die Regeln etwa, ob gerade gebaut wird. Den direkten Zugriff über `probenhand` lässt du den Prüfwerkzeugen.

Ändere den Vorrat über die [Methoden des Gebäudes](../spiel/regeln/src/bauen/bau/vorrat.rs), den Geldbeutel über den [Haushalt](../spiel/regeln/src/haushalt/beutel.rs) und die Gesundheit über den [Menschen](../spiel/regeln/src/leute/mensch/gesundheit.rs). Was mehrere Bereiche angeht, gibt `Welt::geschehen` als [Ereignis](../spiel/regeln/src/ereignis.rs) weiter. Die Reihenfolge der Aufrufe kann den Zufallsverlauf verändern. Vergleiche bei einem Umbau den [Abdruck](../spiel/regeln/examples/abdruck.rs) derselben Partie vorher und nachher.

## Spielstände erweitern

Die [Ablage](../spiel/bild/src/ablage.rs) verwaltet die Dateien. Beim [Laden](../spiel/regeln/src/welt/laden.rs) prüft das Spiel die [Fassung und den Inhalt](../spiel/regeln/src/welt/pruefung.rs). Neuere Fassungen lehnt es ab.

* Gib neuen Feldern mit `#[serde(default)]` einen passenden Wert für alte Dörfer. Mit `#[serde(alias = "alter_name")]` lässt sich ein alter Feldname weiter einlesen.
* Behalte die Reihenfolge gespeicherter Waren bei. Berechne abgeleitete Werte in `nach_dem_laden` neu. Umstellungen alter Stände gehören in `stand_umstellen`.
* Ergänze die [Proben für Spielstände](../spiel/regeln/tests/stand.rs). Lade einen alten Stand, speichere ihn erneut und vergleiche den nächsten Tag mit denselben Befehlen.

## Eine Frage anmelden

1. Wähle in [gelegenheit.rs](../spiel/regeln/src/gelegenheit.rs) einen `Fall`. Behalte bestehende Nummern für alte Spielstände bei. Beispiele für Streit im Dorf stehen in [faelle.rs](../spiel/regeln/src/faelle.rs).
2. Lege eine `Gelegenheit` mit der fragenden Person und den möglichen Antworten an. Ordne die [Texte](../spiel/bild/src/texte/gelegenheit.rs) in derselben Reihenfolge an. Lege auch fest, was bei Schweigen geschieht.
3. Übergib die Frage mit [Welt::anmelden](../spiel/regeln/src/regisseur.rs). Fehlt die Person oder gibt es keine Antwortmöglichkeiten, lehnt der Regisseur ab. Derselbe Fall darf für dieselbe Person nur einmal offen sein oder warten.
4. Prüfe vor dem Ausführen erneut, ob die Antwort möglich ist. [vollzug.rs](../spiel/regeln/src/vollzug.rs) begleitet die Handlung, [nachspiel.rs](../spiel/regeln/src/nachspiel.rs) die späteren Folgen. Mit `frage_zurueck` entfernst du offene und wartende Einträge eines Falls.
