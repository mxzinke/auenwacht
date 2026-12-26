# Wie Auenwacht gebaut ist

```
spiel/regeln      Rust ohne Bild: Tal, Leute, Waren, Bauten, Zeit. Rechnet in festen Schritten.
spiel/zimmerei    Rust ohne Bild: Häuser aus einzelnen Hölzern, in der Reihenfolge, in der man sie baut.
spiel/bild        Rust in Godot (gdext): zeichnet den Zustand, nimmt Klicks entgegen, schickt Befehle.
spiel/landschaft  Rust in Godot: Boden, Bäume, Wasser, Licht, Wetter.
spiel/bewegung    Python: rechnet Körper und Bewegungen von Leuten und Tieren.
spiel/klangwerk   Python: schneidet Klänge, spielt die Musik ein.
spiel/godot       Das Godot-Projekt: Shader, Bilder, Formen.
```

Die Regeln kennen Godot nicht. Das Bild ändert den Zustand nie selbst, es schickt Befehle.

**Warum Godot:** Dieselbe Dorfszene lief auf einem MacBook Air M2 am Netzteil in 2940 × 1846 Punkten:

| Bilder je Sekunde | weit | Dorf | Gasse | Leute | Burg abends | See | Nacht |
|---|---|---|---|---|---|---|---|
| Bevy 0.20 | 27,6 | 22,4 | 28,4 | 27,0 | 20,5 | 23,4 | 23,6 |
| Godot 4.8 | 31,2 | 32,3 | 37,9 | 42,9 | 15,9 | 19,1 | 18,1 |

- Tagsüber ist Godot schneller und gleichmäßiger: Im Dorf brauchen 99 von 100 Bildern unter 31 ms, bei Bevy unter 84 ms.
- Der Prozessor hat bei Godot je Bild rund 3 ms Arbeit, bei Bevy 12 ms.
- Oberfläche, Ton, Teilchen und Bewegungen bringt Godot fertig mit.
- **Dagegen spricht:** Abends und nachts ist Godot langsamer, weil 90 Lampen einzeln gerechnet werden. Der Start dauert zu lang. Beides ist noch offen.

Was bisher half: Das Gelände und die feinen Formen werfen keinen Schatten mehr, grobe Formen übernehmen das. Auf dem Entwicklungsrechner sank die Zeit je Bild im Dorf von 68 auf 59 ms, an der Burg von 131 auf 106 ms.

## Der Weg des Lichts

Alles Licht fängt in `landschaft/src/licht.rs` an, `zeige()` rechnet es aus Uhrzeit, Jahr und Wetter. Es rechnet durchgehend linear, nur an den Grenzen zu Godot (`set_color`, Nebelfarbe) wandelt `farbe()` nach sRGB. Farbbilder tragen im Shader `source_color`, Zahlenbilder nie.

1. **Sonne oder Mond** ist eine einzige Lampe. Sie allein wirft Schatten: zwei Stufen, 78 m weit aus der Nähe, bis 248 m aus der Höhe. Was auf eine Fläche fällt, ist Farbe mal Energie mal Kosinus. Regen nimmt ihr das Gold, die Kraft und die scharfen Schatten.
2. **Himmelslicht** steht im Schatten. `Himmel` beschreibt den Himmel in vier Farben (Scheitel, Rand, Boden, Schein um die Sonne), `auf_flaechen` faltet ihn mit einer matten Fläche und legt drei Matrizen ab. Dazu kommt das schwache Licht gegenüber der Sonne, das keinen Schatten wirft. `himmelslicht_stimmt` prüft das gegen die Summe über den ganzen Himmel: An den Anteilen 1, 2/3, 1/4 wird nie gedreht. Wer den Schatten heller will, ändert die Farben des Himmels.
3. **Im Shader** setzt `HIMMELSLICHT` das Licht im Schatten, `SPIEGELLICHT` dasselbe entlang des gespiegelten Blicks für alles Glatte. Beides kommt nach der endgültigen `NORMAL`. Ein Relief gehört deshalb mit `erhaben()` in die `NORMAL` und nicht in `NORMAL_MAP`: Die kennt nur die Lampen, im Schatten bliebe die Fläche glatt.
4. **Laternen, Kerzen, Fenster:** Echte Lampen macht `formen::lampe`. Die Lachen unter den Fenstern malt `fensterlicht()` (`wiese.gdshaderinc`) aus der Lichtkarte, mit derselben Farbe. Den Hof um eine Flamme zeichnet `schein.rs`, das Überstrahlen macht das Glühen.
5. **Gemalte Zugaben** sind Kantenlicht (`kante.gdshaderinc`), Fugenschatten (`fugen.rs`), der Gegenlichtsaum der Dächer am Abend und der Blick des Auges bei Nacht: `mond()` nimmt der Natur Farbe. Haus, Ding, Kleid und Fell bekommen `mond()` nicht, sie stehen im Laternenlicht und behalten ihre Farbe.
6. **Wasser, Bach und Pfützen** spiegeln denselben gemalten Himmel, `himmelsbild()` in `spiegel.gdshaderinc`. **Schnee** nimmt überall `schneeton()` aus `schnee.gdshaderinc`.
7. **Nebel** rechnet Godot nach Tiefe. Boden, Haus, Halm, Kraut und Baum rechnen ihn mit `dunstig()` selbst, gleiche Formel, weil sie so bis 96 m gar nichts rechnen müssen. Einer von beiden, nie beide: Wer `FOG` setzt, schaltet Godots Nebel für sich ab.
8. **Am Ende** Belichtung (1,05 nachts, 1,11 am Tag), AgX, Glühen, Sättigung und Kontrast, zuletzt die Farbkurve `tonung()`: am Tag tiefe, leicht warme Schatten, nachts offene blaue.

Teuer sind, der Reihe nach: der Boden (bis 30 Bildzugriffe je Punkt, fast alles hinter Verzweigungen), Haus mit Kantenlicht, Wasser mit der Suche nach Spiegelbildern (18 Schritte), Laub wegen der Überdeckung.

Für Metal gilt: kein `normalize` auf etwas, das null sein kann, sondern durch `max(length(v), …)` teilen. Kein `pow` und kein `sqrt` aus Negativem. Ein einziger ungültiger Punkt wird im Glühen zum Fleck.

## Woran das Bild spart

- **Häuser haben Stufen.** `formen::rohnetz_haus` legt zu jeder Form drei kürzere Eckenlisten an, Godot wechselt, wenn der Unterschied unter einen Bildpunkt fällt. Die erste lässt weg, was von außen nie zu sehen ist: `zimmerei/src/blick.rs` schaut dafür aus 45 Richtungen auf das fertige Haus.
- **Himmelslicht wird gerechnet.** `licht.rs` fasst Himmel und Gegenlicht in drei Matrizen zusammen, `natur/luftlicht.gdshaderinc` macht daraus Licht im Schatten und Dunst. Jeder beleuchtete Shader muss die Datei einbinden und `IRRADIANCE` setzen, sonst bekommt er nur eine einzige Farbe.
- **Der Himmel gehört zum festen Durchgang.** Er ist ein Dreieck hinter allem (`licht.rs`, `himmel.gdshader`), nur eingeschaltet, wenn welcher zu sehen ist. Der Hintergrund steht auf `CAMERA_FEED`, weil Godot nur dort gar nichts zeichnet: Bei einer Farbe mit Dunst legt es einen eigenen Durchgang an, der alle vierfachen Bilder lädt und speichert.
- **Tiefe und Bild nur einmal.** Wasser und Regen lesen über `natur/vorab.gdshaderinc`, was der erste Durchgang schon hat (`vorab.rs`). `hint_depth_texture` und `hint_screen_texture` in einem sichtbaren Shader lösen eine zweite Auflösung und eine Kopie aus, das kostet auf dem Entwicklungsrechner 3 bis 5 ms.
- **Der Fugenschatten kommt aus der Tiefe allein.** `fugen.rs` rechnet ihn vor allem Festen, mit demselben Verfahren wie Godot. Godots eigener lässt jedes Ding vorher seine Normale malen, mit allen Bildern, und löst sie viermal auf: Das kostete dreimal so viel wie der Schatten selbst. Jeder feste, beleuchtete Shader bindet deshalb `natur/fuge.gdshaderinc` ein und setzt `AO=FUGE;` (oder `min(FUGE, …)`), sonst fehlt ihm der Schatten.
- **Das Kantenlicht malen Haus, Ding und Fels selbst.** `natur/kante.gdshaderinc` sucht scharfe Kanten in den Normalen aus `fugen.rs`, Rundungen und Maserung kennt der Stoff selbst. `KANTEN(…)` steht am Ende von `fragment()`, wenn Farbe und Glut fertig sind.
- **Kein sichtbarer Shader darf `hint_normal_roughness_texture` benutzen.** Er brächte Godots teuren Normalenvorlauf zurück.
- **Das Glühen beginnt eine Stufe kleiner.** Godot füllt zuerst ein halb so großes Bild, von dem nie etwas zu sehen ist. `vorab.rs` legt die Zwischenbilder vorher an, das erste in einem Viertel der Breite, die Stärken in `licht.rs` sind dafür um eins verschoben.
- **Eigene Tiefenschärfe.** `linse.rs` rechnet nur die oberen Zeilen, in denen etwas weit genug weg ist. Godots Linse geht viermal über das ganze Bild und löst die Tiefe noch einmal auf.
- **Fels hat eine eigene Fläche.** Derselbe Shader wie am Haus, mit `#define FELS` davor (`formen.rs`). Als Zweig im Haus-Shader bezahlte ihn jede Wand mit.
- **Die Haken laufen auch im Zeichenfaden (»Mehr Kerne«).** Godot ruft `vorab.rs`, `fugen.rs` und `linse.rs` dann von dort auf. In `render_callback` darf deshalb nichts stehen, was einen Knoten fragt oder etwas aus `thread_local!` des Hauptfadens liest: Was der Haken wissen muss, legt der Hauptfaden vorher in eine `static` (`NASS`, `KRAFT`, `WEITE`). Speicher des Chips gibt nur `linse::gib_frei` zurück.
- **Die Regeln rechnen neben dem Zeichnen.** Ist mit dem nächsten Bild ein Schritt fällig, rechnet ihn `nebenan.rs` auf einem eigenen Kern, während Godot dieses Bild zeichnet. Wer inzwischen nach der Welt fragt, wartet, bis der Schritt fertig ist. Niemand sieht einen halben.
- **Ein Netz für die ganze Wiese.** Gras, Rispen und Blumen teilen sich zwei Karten, `kraut.gdshader` schneidet sie je Pflanze zu. Alles außer den Halmen steht in Kacheln von 32 m. Eine neue Wiesenart kommt in `WIESENARTEN` in `kraut.rs` und braucht keinen eigenen Aufruf.
- **Ferne Halme sind nur ein Dreieck.** Wer außer Reichweite ist, fragt im Shader keine einzige Karte ab.
- **Stoffe sind BC7,** Normalen RGTC. Nicht verdichtet sind Bilder, deren Zahlen etwas bedeuten (`pflasterlage`, `streu`, `windbild`, `feld`).
