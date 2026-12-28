# Elemente

Jedes sichtbare Ding im Spiel hat hier ein Blatt: `NAME.md`, klein geschrieben, ohne Umlaut (`muehle.md`, `vogelscheuche.md`). Es ist für jemanden, der das Element in einem Jahr ändern will. Eine Bildschirmseite reicht.
Vorlage zum Abschreiben: [vogelscheuche.md](vogelscheuche.md). Werkzeug: `werkzeug/element`, ohne alles zeigt es seine Hilfe.

## Aufbau

Die Überschriften heißen genau so, das Werkzeug sucht danach.

| Überschrift | Was darunter steht |
|---|---|
| `# Name` | |
| `## Was es ist` | Erster Satz: was man sieht (den zeigt `element liste`). Letzte Zeile: `Umfasst:` mit den Namen aus dem Code, siehe unten |
| `## Wo im Code` | Je Datei eine Zeile: Form, Shader, Bewegung, Regeln. Funktionsnamen statt Zeilennummern, die verrutschen |
| `## Weitere Art hinzufügen` | Die Zeile in der Tabelle, die man ergänzt, und was man danach ansieht |
| `## Ansichten` | Ein Codeblock, Zeilen wie in `werkzeug/ansichten.txt`: `name \| stand \| befehle` |
| `## Bewegung` | Was sich bewegt, wodurch, wie schnell. Was absichtlich still steht |
| `## Zusammenspiel` | Tabelle mit den Zeilen Wetter, Wind, Jahreszeit, Uhrzeit, Nachbarn. Daneben die Antwort des Elements und die Ansicht, die sie zeigt |
| `## Offen` | Je Punkt ein Strich: Ort, was falsch ist, Vorschlag. Sonst »nichts« |

**Umfasst** nennt alles, was das Blatt abdeckt, so wie es im Code heißt: `Art::Muehle`, `Zier::{Fass, Kiste}`, `Haltung::*`, `Geraet::sense`, `rauch.gdshader`. Daran merkt `element luecken`, was noch kein Blatt hat. Es zählt jede Nennung im Blatt: Was nur nebenbei vorkommt, schreibt man ohne den Vorsatz (»neben der Mühle«).

## Ansichten

```
nah     | hand | uhr 1 11 1; trocken; warte 12; am 616 3.35 2.47 20 5 .3
sturm   | hand | uhr 1 8 1; gewitter; wind 2.2 90; warte 12; am 616 3.35 2.47 20 5 .3
```

- Jede Zeile beginnt frisch mit ihrem Stand. `ohne` und `tempo 1` kommen von selbst davor, `raeder` und `foto` dahinter. Gleiche Stände beieinander gehen schneller.
- `sicht X Z DREH WEIT NEIG` stellt die Kamera im Tal auf. `am HAUS X Z DREH WEIT NEIG` rechnet vom Haus aus: HAUS ist eine Nummer oder ein Name (`muehle`, dann die erste), X und Z sind die Meter aus dem Bauplan in `zimmerei`, DREH 0 blickt auf die Front. Es sagt auch, welche `sicht` das ist. Die Nummern nennt `live 'bau muehle'`. Eine siebte Zahl hinter NEIG ist die Höhe, auf die man blickt, für Türme und Dächer. Dann steht die Kamera genau dort und weicht nicht aus.
- `rohbau HAUS ANTEIL [weg|leer]` macht aus jedem Haus eine Baustelle, `weg` einen Abriss, siehe [baustelle.md](baustelle.md).
- `burg STUFE [ANTEIL]` macht die Burg so groß (0 bis 4), mit ANTEIL (0 bis 1) sind die Steinmetze so weit mit dem nächsten Teil.
- `kirche STUFE [ANTEIL] [hoch] [krumm] [vogt|meister] [geruest]` ebenso für die Stadtkirche (0 bis 6).
- Steht ein Haus im Weg, steigt die Kamera darüber. Dann eine andere Seite nehmen oder ein Haus, das frei steht.
- Drei bis acht Ansichten reichen: nah, Spielhöhe, und je eine für alles, worauf das Element antwortet.
- Eigene Stände gehören nach `~/.cache/auenwacht-ablage/briefe/staende/`. Ins Blatt kommt der Befehl, der sie macht.

Uhr und Wetter:

| Befehl | Was er tut |
|---|---|
| `uhr JAHRESZEIT STUNDE TAG` | Springt dorthin, alle Zahlen ab 0. Was wächst oder aufgebaut wird, erlebt den Sprung nicht mit |
| `trocken` | Danach: gleicher Tag, gleiche Stunde, ein Jahr, in dem es dann trocken ist |
| `regen`, `gewitter`, `schneefall`, `regenbogen` | Weiter zum nächsten bei Tag, `regenbogen` eine halbe Stunde nach dem Schauer. Echt, auch die Leute ziehen die Kapuze auf |
| `wind STÄRKE [WOHIN]` | 0,6 ist ein Lüftchen, 2,2 Sturm. WOHIN in Grad wie DREH: bläst auf eine Kamera zu, die dort steht. Ohne Zahl entscheidet wieder die Uhr |
| `nebel 0–1`, `schnee LIEGT [FÄLLT]` | Ebenso. Im Spiel kommt höchstens 0,64 Nebel vor. Man sieht ihn erst in der Weite, dafür `sicht 0 0 0 100 .4`. Beides nur im Bild, die Regeln wissen nichts davon |
| `licht STUNDE` | Der Himmel dieser Stunde, die Regeln bleiben bei ihrer: ein Überfall bei Tageslicht. Ohne Zahl entscheidet wieder die Uhr |
| `blitz WEIT [SEK]` | Ein Blitz, der SEK lang steht |

Tage ohne Fest: `uhr 0 … 1`, `uhr 1 … 1`, `uhr 3 … 2`. Am Tag `uhr 2 … 2` ist Erntedank, ein gesprungener Stand baut ihn aber nicht auf. Feste: Beispiel `festbild`, siehe `WERKZEUGE.md`.

## Ablauf

```
werkzeug/element NAME                       alle Ansichten, Bogen
werkzeug/element zustaende NAME hand "am 616 3.35 2.47 20 7 .3"     vier Jahreszeiten, vier Tageszeiten, Regen, Sturm, Nebel, Schneefall
werkzeug/element rund NAME hand -48.5 22.8 6      acht Seiten, von oben, aus Spielhöhe
werkzeug/element merke NAME                 jetzt ist das Vorher
… ändern, werkzeug/bau …
werkzeug/element NAME                       vergleich-….jpg zeigt vorher | jetzt
```

- Bilder liegen in `~/.cache/auenwacht-ablage/elemente/NAME/`, einzeln in voller Größe und als Bogen. Den Bogen zuerst ansehen, dann jedes Auffällige einzeln.
- Steht ein Haus im Weg, weicht die Kamera nach oben aus (bei `rund` oft zwei, drei Seiten). Die fehlende Seite dann mit `am` oder kleinerem WEIT nachholen.
- Nach `werkzeug/bau` startet das Spiel von selbst neu. Geänderte Shader gelten sofort. Für geänderte Bilder und glb `live bilder`.
- `FERN=1` davor rechnet auf dem Leihserver, in einer eigenen Kopie je Baum. Zwölf Zustände dauern dort gut zwei Minuten, zwei Bilder samt Start 24 s. Vorher und Jetzt immer auf derselben Maschine machen. Am Schluss `FASSUNG=BAUM werkzeug/fernlive NAME aus`.
- Ein Bild zeigt keine Bewegung. Dafür `warte 6; foto …` mehrmals hintereinander, oder `beobachte`, `werkstatt`, `zusehen`.

## Tests vor dem Einfügen

```
werkzeug/proben                                                            Regeln, rund 3 min
werkzeug/fern cargo test --profile proben -p bild -- --skip gesperrter_ordner --skip wendelins_mienen
werkzeug/fern cargo test --release --manifest-path landschaft/Cargo.toml --lib
werkzeug/fern cargo test --release --manifest-path zimmerei/Cargo.toml
```

Nur die, deren Ordner man geändert hat. Die zwei übersprungenen brauchen Dateien und Rechte, die es auf dem Leihserver nicht gibt, sie laufen nur hier.
