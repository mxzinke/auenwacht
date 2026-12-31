# Wie Auenwacht gebaut ist

Alle Pfade gehen von [spiel/](../spiel/) aus. Die [Bauanleitung](../CONTRIBUTING.md#up-and-running) beschreibt den Start mit Godot. Die [Messungen](messungen/README.md) begründen die Entscheidungen zu Ladezeit und Bildrate.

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
| [werkzeug](../spiel/WERKZEUGE.md) und [elemente](../spiel/elemente/README.md) | Hier stehen Hilfen für Bau und Prüfung sowie die Blätter zu einzelnen Motiven. |

## Vom Klick zum nächsten Bild

1. Godot lädt über `auenwacht.gdextension` die Bibliothek und öffnet [spiel.tscn](../spiel/godot/spiel.tscn). Der Wurzelknoten ist die Rust-Klasse `Spiel` in [lib.rs](../spiel/bild/src/lib.rs). Beim Laden verteilen `bild/src/umzug.rs` und `landschaft/src/atem.rs` längere Arbeiten auf mehrere Bilder.
2. `input` und `unhandled_input` leiten Ereignisse an [eingabe.rs](../spiel/bild/src/spiel/eingabe.rs). Die Kamera verarbeitet Gesten. Tafeln liefern einen `Wunsch`. [wuensche.rs](../spiel/bild/src/spiel/wuensche.rs) trennt Bedienung wie das Öffnen einer Tafel von Spielbefehlen.
3. [Welt::befehl](../spiel/regeln/src/befehl.rs) prüft einen Auftrag und kann ihn mit `Nein` ablehnen. Auch die Bauvorschau fragt die Regeln. Die Tafel selbst verbucht keine Ware.
4. Godot ruft `process` auf. In [naechstes_bild](../spiel/bild/src/spiel/ablauf.rs) bestimmen vergangene Zeit, Pause und Tempo, wie viele feste [Regelschritte](../spiel/regeln/src/welt/takt.rs) fällig sind. Die Darstellung nutzt die Restzeit für Bewegungen zwischen den Schritten.
5. Die Szene aktualisiert Landschaft, Häuser, Menschen, Tiere, Geräusche und Kamera. [zeichnen.rs](../spiel/bild/src/spiel/zeichnen.rs) ergänzt Vorschau, Markierungen und Auswahl. Godot zeichnet die Szene und die Oberfläche.
6. [Nebenan](../spiel/bild/src/nebenan.rs) kann während des Zeichnens schon den nächsten Schritt rechnen. Nur ein Thread hat dabei Zugriff auf die Welt. Der nächste Zugriff wartet auf das Ergebnis. Nach einem abgebrochenen Schritt darf die beschädigte Welt weder weiterlaufen noch einen intakten Spielstand überschreiben.

## Die Grenze zwischen Regeln und Bild

`regeln` kennt weder Godot noch Dateien. `bild` hält die Welt nur in [Nebenan](../spiel/bild/src/nebenan.rs) und darf sie dort lesen, aber nicht verändern. Ein direkter Schreibzugriff wird nicht übersetzt. Hinein führen diese Wege:

* **Befehle.** `befehl` nimmt an, was der Spieler anordnet. Dazu kommen wenige einzelne Aufrufe wie `anbau_klick` und `mahne_fels`.
* **Schritte.** `weiter` rechnet einen Schritt sofort, `voran` neben dem Zeichnen.
* **Der Zuschauer.** `sieht_zu` übergibt je Bild [Tempo, gelesene Karte, Blickort und ob gerade gebaut wird](../spiel/regeln/src/zuschauer.rs). Davon steht nichts im Spielstand.
* **Ein anderes Dorf.** `uebernimm` tauscht die ganze Welt aus, etwa beim Laden oder nach dem Planen einer Mauer auf einer Kopie.

Prüfbefehle, Messung und Live-Werkzeug setzen Brände und füllen Lager über `probenhand`. Ein Test meldet jede andere Datei, die diesen Zugang benutzt. Eine neue Handlung des Spielers bekommt einen `Befehl`.

## Wem ein Wert gehört

Jeder Wert soll nur an einer Stelle geändert werden: bei dem Ding, zu dem er gehört. Der Umbau dahin läuft Stück für Stück.

* **Die Person** liegt in [mensch.rs](../spiel/regeln/src/leute/mensch.rs). Fertig ist die [Gesundheit](../spiel/regeln/src/leute/mensch/gesundheit.rs): `krank`, `wund`, `leben` und `tot` sind von außen nur lesbar, geändert werden sie über Methoden wie `erkranken`, `getroffen` oder `verscheiden`. Was die Person in den [Händen](../spiel/regeln/src/leute/mensch/haende.rs) trägt, ändert sie selbst über Methoden wie `aufnehmen`, `hergeben` und `eimer_abstellen`. Auf ihrem [Weg](../spiel/regeln/src/leute/mensch/weg.rs) merkt sie sich den Pfad, die letzte Suche, den Stau und die Seite, zu der sie ausweicht. Nur die Person ändert ihren [Plan](../spiel/regeln/src/leute/mensch/plan.rs). Die übrigen Felder sind noch offen.
* **Die Familie** in [haushalt.rs](../spiel/regeln/src/haushalt.rs) regelt selbst, wie [Essen und Feuer](../spiel/regeln/src/haushalt/not.rs) ihren Hunger und ihre Kälte verändern, und hält fest, wann sie [packt, auspackt oder fortzieht](../spiel/regeln/src/haushalt/aufbruch.rs). Sie führt ihren [Geldbeutel](../spiel/regeln/src/haushalt/beutel.rs) und hält ihre [Stimmung samt Gründen](../spiel/regeln/src/haushalt/stimmung.rs) fest.
* **Das Haus** in [bau.rs](../spiel/regeln/src/bauen/bau.rs) hält fest, wie weit [Bau und Abriss](../spiel/regeln/src/bauen/bau/baustelle.rs) sind und was schon in den Wänden steckt. Es weiß, ob es [brennt](../spiel/regeln/src/bauen/bau/feuer.rs), wie viel noch auszubessern ist und wie stark sein [Werkzeug](../spiel/regeln/src/bauen/bau/werkzeug.rs) abgenutzt ist. Nur das Haus ändert seinen [Vorrat](../spiel/regeln/src/bauen/bau/vorrat.rs).
* **Das Dorf** (`Welt`) regelt, was daraus für die anderen folgt: Meldung, freie Stelle, Grab, Trauer.
* **Entscheidungen** trifft eine Person, indem sie das Dorf ansieht und einen Plan bekommt. Gebucht wird im Dorf, damit nie zwei denselben Stamm holen.

Was schon geschehen ist und mehrere Bereiche betrifft, gibt das Dorf als [Ereignis](../spiel/regeln/src/ereignis.rs) weiter. Bei Tod und Fortgang bringt es den Menschen mit, wie er vorher war. Beim fertigen Haus ist der letzte Bauarbeiter dabei, denn er kann selbst Meister werden. Wenn Häuser verschwinden, räumt das Dorf zuerst Leute und Waren heraus. Erst wenn die Häuser aus der Liste gestrichen sind, gibt es ihre Nummern gemeinsam weiter. Wer eine Antwort braucht oder nur einen Bereich benachrichtigt, ruft die zuständige Methode direkt auf. So schickt `feuer_aus` nach dem letzten Brand die Löschkette heim. Ein neuer Zuhörer bekommt eine Methode wie `bitten_hoert` in seinem Bereich und einen Aufruf an der passenden Stelle in `Welt::geschehen`. Die Reihenfolge zählt auch für den Zufall.

Wer Code nur verschiebt, vergleicht vorher und nachher den [Abdruck](../spiel/regeln/examples/abdruck.rs) ganzer Dörfer. Jede Zeile muss gleich bleiben.

## Spielstände erweitern

[Welt](../spiel/regeln/src/welt.rs) und ihre Teilstrukturen sind zugleich das JSON-Format. [Die Ablage](../spiel/bild/src/ablage.rs) verwaltet die Plätze und den kurzen Zettel für die Liste.

* **Hinzufügen.** Gib einem gespeicherten Feld `#[serde(default)]` oder mit `#[serde(default = "startwert")]` einen passenden Wert für alte Dörfer. Initialisiere es auch bei der Gründung. Was sich eindeutig neu berechnen lässt, bekommt `#[serde(skip)]` und wird in [nach_dem_laden](../spiel/regeln/src/welt/laden.rs) aufgebaut.
* **Umbenennen und streichen.** Mit `#[serde(rename = "alter_name")]` bleibt der Name in der Datei erhalten. Mit `alias` liest Serde zusätzlich den alten Namen. Das gilt auch für Varianten. Unbekannte Felder überliest Serde, unbekannte Varianten führen gewöhnlich zum Lesefehler. Entferne ein Feld erst, wenn keine Umstellung es mehr braucht. Behalte Nummern und die Reihenfolge gespeicherter Waren bei.
* **Bedeutung ändern.** Könnte ein älteres Spiel den neuen Stand falsch lesen, erhöhe [pruefung::FASSUNG](../spiel/regeln/src/welt/pruefung.rs) unabhängig von der festen Kalendergrenze. Jüngere Stände lehnt `Welt::laden` ab. Wandle inkompatible JSON-Werte vor dem Einlesen als `Welt` um, wie beim [Kalender](../spiel/regeln/src/kalender/alt.rs). Ergänze in `Welt::stand_umstellen` je Fassung einen Schritt mit `if self.fassung < N`. Was die fertige Wegkarte braucht, kommt in `aufbauen` hinter `nach_dem_laden`. Bis zum Schluss bleibt die ursprüngliche Fassung erhalten.
* **Nachweisen.** Ergänze [stand.rs](../spiel/regeln/tests/stand.rs) um einen alten Stand und prüfe einmaliges Umstellen, erneutes Speichern und den nächsten Tag mit denselben Befehlen. Dafür gibt es `werkzeug/proben stand::`.

## Der Regisseur

[regisseur.rs](../spiel/regeln/src/regisseur.rs) verwaltet die Warteschlange. Die Fachmodule liefern Anlass und Folgen. Der Regisseur lässt eine offene Frage zu. Dabei zählen Bitten, Vorfälle und Fehden mit. Ein anreisender Fragesteller kann den Platz schon belegen. Für Fragen mit Frist zählen auch unerfüllte Zusagen.

### Eine Frage anmelden

1. Wähle in [gelegenheit.rs](../spiel/regeln/src/gelegenheit.rs) eine freie Nummer im passenden `Fall`. Bestehende Nummern bleiben für Spielstände erhalten. Dorfstreitigkeiten stehen in [faelle.rs](../spiel/regeln/src/faelle.rs).
2. Erzeuge `Gelegenheit::neu(fall, mensch)`. Ergänze mit `mit` die zweite Person, mit `bei` den Ort und mit `drang` die Dringlichkeit. Jeder Aufruf von `weg` fügt eine Antwort an. `Weg::kostet` und `gibt` legen den Preis in Talern und Waren fest. `sonst` beschreibt die Folge bei Schweigen.
3. `Welt::anmelden` lehnt eine fehlende Person, leere Antwortlisten und denselben Fall bei derselben Person in der Warteschlange oder auf dem Bildschirm ab. Ist die Schlange voll, weicht die am wenigsten dringende Frage. `frage_zurueck(fall)` entfernt offene und wartende Einträge.
4. Ordne in [texte/gelegenheit.rs](../spiel/bild/src/texte/gelegenheit.rs) dem Fall die Texte zu. Für Marktfälle steht der Eintrag in `ANDERE`. Auf Kurztext und Rede der Beteiligten folgen Knopf und Ergebnis je Antwort in derselben Reihenfolge wie die Wege, dann der Ausgang ohne Antwort. `{n}` und `{a}` stehen für die Beteiligten.
5. Prüfe bei der Antwort erneut, ob der Weg möglich ist. `Folge` beschreibt Waren, Taler, Dank, Beziehungen und Ruf. `Eigen` braucht einen passenden Zweig in `Welt::eigene_folge`. Für Dorfgeschichten gibt es `Spaeter`. [vollzug.rs](../spiel/regeln/src/vollzug.rs) begleitet die Handlung, [nachspiel.rs](../spiel/regeln/src/nachspiel.rs) spätere Folgen. `urteil(fall)` liefert die letzte Entscheidung. Bei Schweigen ist deren `weg` leer.

### Zeit und Fristen

`von_bis` begrenzt das Zeitfenster ab Anmeldung in `Welt::spielzeit()`. Diese Zeit folgt den Regelschritten. Für die Ruhe zwischen Fragen und die Antwortfrist gleicht der Regisseur das Spieltempo mit `eile` aus. Eine kurze Nacht kürzt die Bedenkzeit nicht.

Bei Alarm, Brand, während des Platzierens und zu Beginn der Einführung setzt `regie_ruht()` die Vergabe und die Antwortfristen aus. Wer eine beteiligte Person ausgewählt hat, hält die Frist ihrer Frage an. Ohne eigene `frist` gilt normalerweise eine Wartezeit von vier Minuten. Beim ersten Krämer und beim Gruß des Reiters läuft diese Uhr nicht.

### Handel und Steuer

[anlass.rs](../spiel/regeln/src/anlass.rs) berechnet Geschäft und Preis. [handelsfrage.rs](../spiel/regeln/src/handelsfrage.rs) ordnet dem Anlass die Person und die Antwortwege zu. `quelle` verweist auf den Anlass. Sowohl `Befehl::Urteil` als auch `Befehl::Anlass` führen zu `anlass_antwort`. Nur dort wird gebucht. Die angezeigten Folgen dürfen dieselbe Ware nicht noch einmal übertragen.

## Licht und Bildaufbau

[licht.rs](../spiel/landschaft/src/licht.rs) berechnet Sonne, Mond, Himmel und Dunst aus Uhrzeit, Wetter und Jahreslauf. Die Rechnung bleibt linear. Farbbilder tragen im Shader `source_color`, Datenkarten bleiben unverändert. `Raster` stabilisiert die Schatten bei wandernder Sonne. `Himmel::auf_flaechen` fasst das Himmelslicht für die Flächen zusammen.

* **Feste Flächen.** In `sonne.gdshaderinc` richtet `SONNENWAERTS` die Normale für Godots Schatten aus. `SEITE` stellt sie wieder her. Nach Farbe, Normale und Fugenschatten folgt je nach Stoff `BELICHTE`, `BELICHTE_LAUB` oder `BELICHTE_BLANK`. Relief gehört über `erhaben()` in `NORMAL`.
* **Lampen.** `formen::lampe` meldet Lichtquellen bei [lampen.rs](../spiel/bild/src/lampen.rs) an. Bei selbst erzeugten Lampen übernimmt das `lampen::melde`. Feste Flächen lesen die Lichtkarte. Für Godots eigene Materialien gibt es `lampen::bescheint`.
* **Wetter.** Wasser und Pfützen verwenden den Himmel aus `spiegel.gdshaderinc`. Tropfenringe und Schnee haben gemeinsame Funktionen in `tropfen.gdshaderinc` und `schnee.gdshaderinc`. Wer den Dunst selbst mit `dunstig()` berechnet, schaltet Godots Nebel für diese Fläche ab.
* **Entfernung.** Häuser verwenden je nach Bildgröße vereinfachte Netze. Die [Zimmerei](../spiel/zimmerei/src/blick.rs) ermittelt verdeckte Teile. Gräser und Blumen teilen sich Geometrie und Texturen. `Licht::schnitt` wählt die passende Variante des Bodens.
* **Bildtiefe.** [vorab.rs](../spiel/landschaft/src/vorab.rs) stellt Farbe und Tiefe für Wasser und Regen bereit. [fugen.rs](../spiel/landschaft/src/fugen.rs) gewinnt Normalen und Fugenschatten aus der Tiefe. Sichtbare Shader mit `hint_normal_roughness_texture`, `hint_screen_texture` oder `hint_depth_texture` können zusätzliche Durchgänge und Kopien auslösen. Nutze die gemeinsamen Funktionen in `godot/natur`.
* **Ausgabe.** `linse.rs` beschränkt die Tiefenschärfe auf den fernen Bildteil. Vor dem Vergrößern glättet `ruhe.rs` feine Kanten, sofern das [eigene Godot](../spiel/eigenes-godot/LIESMICH.md) das nicht übernimmt. Die interne Bildgröße kann kleiner sein als die Auflösung von Schrift und Tafeln.

Die Renderfunktionen können auf einem eigenen Thread laufen. In `render_callback` dürfen sie weder Szenenknoten abfragen noch lokale Daten des Hauptthreads lesen. Der Hauptthread stellt die nötigen Werte vorher bereit. Beispiele sind `NASS`, `KRAFT` und `WEITE`.

Vermeide in Shadern die Normalisierung eines Nullvektors sowie negative Argumente für Quadratwurzeln und nicht ganzzahlige Potenzen. Ein ungültiger Farbwert kann sich beim Glühen über eine große Fläche ausbreiten.
