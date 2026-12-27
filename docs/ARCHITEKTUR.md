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

1. **Sonne oder Mond** ist eine einzige Lampe. Sie allein wirft Schatten: zwei Stufen, 78 m weit aus der Nähe, bis 248 m aus der Höhe. Was auf eine Fläche fällt, ist Farbe mal Energie mal Kosinus. Regen und Schneefall nehmen ihr das Gold, die Kraft und die scharfen Schatten. Ihre Richtung kommt in jedem Bild aus der Zeit zwischen zwei Schritten der Regeln (`Gestirne::um`), Farben und Dunst nur mit jedem Schritt. Das Raster der Schattenkarten dreht sich mit ihr: `Raster` neigt das Licht um höchstens 0,3 Grad, damit es dort, wohin man blickt, nur um ganze Kartenpunkte weiterrückt. Sonst krabbeln die Kanten, je weiter von der Talmitte, desto mehr. Dafür ist die ferne Karte genau doppelt so grob wie die nahe. Wo Sonne und Mond am gemalten Himmel stehen, weiß nur `himmel.gdshader` (Blatt `spiel/elemente/himmel-licht.md`).
2. **Himmelslicht** steht im Schatten. `Himmel` beschreibt den Himmel in vier Farben (Scheitel, Rand, Boden, Schein um die Sonne), `auf_flaechen` faltet ihn mit einer matten Fläche und legt drei Matrizen ab. Dazu kommt das schwache Licht gegenüber der Sonne, das keinen Schatten wirft. `himmelslicht_stimmt` prüft das gegen die Summe über den ganzen Himmel: An den Anteilen 1, 2/3, 1/4 wird nie gedreht. Wer den Schatten heller will, ändert die Farben des Himmels.
3. **Im Shader** rechnet jede feste Fläche ihr Licht selbst (`sonne.gdshaderinc`). Godot bringt nur noch den Schatten: `SONNENWAERTS` dreht in `vertex()` jede Ecke zur Sonne, was ankommt, ist also Sonne mal Schatten. `SEITE` steht zuerst in `fragment()` und holt die wahre Richtung zurück. Zuletzt, wenn `ALBEDO`, `AO` und `NORMAL` feststehen, kommt genau eines von `BELICHTE` (matt), `BELICHTE_LAUB` (Licht dringt durch) oder `BELICHTE_BLANK` (glänzt). Dazu gehört `render_mode vertex_lighting, ambient_light_disabled, specular_disabled`. Was klein, klar oder gläsern ist, lässt Sonne und Schatten bei Godot und setzt nur `HIMMELSLICHT` und `SPIEGELLICHT`. Ein Relief gehört mit `erhaben()` in die `NORMAL`, nicht in `NORMAL_MAP`.
4. **Laternen, Kerzen, Fenster:** Lampen macht `formen::lampe`, wer selbst eine baut, meldet sie mit `lampen::melde` an. `lampen.rs` legt sie je Bild in eine Karte, je Zelle von 4 m bis zu acht, die hellsten zuerst, `lampenlicht()` schlägt dort nach. Eine nicht angemeldete Lampe leuchtet auf nichts Festes, und etwas in Godots eigenem Stoff braucht `lampen::bescheint`. Am hellen Tag nimmt der Boden kein Lampenlicht an. Die Lachen unter den Fenstern malt `fensterlicht()` (`wiese.gdshaderinc`) aus der Lichtkarte, mit derselben Farbe. Den Hof um eine Flamme zeichnet `schein.rs`, das Überstrahlen macht das Glühen. **Blitze** kommen als kurzer Zuschlag ins Himmelslicht (`Licht::blitz`).
5. **Gemalte Zugaben** sind Kantenlicht (`kante.gdshaderinc`), Fugenschatten (`fugen.rs`), der Gegenlichtsaum der Dächer am Abend und der Blick des Auges bei Nacht: `mond()` nimmt der Natur Farbe. Haus, Ding, Kleid und Fell bekommen `mond()` nicht, sie stehen im Laternenlicht und behalten ihre Farbe.
6. **Wasser, Bach und Pfützen** spiegeln denselben gemalten Himmel, `himmelsbild()` in `spiegel.gdshaderinc`. Die Ringe der Tropfen kommen überall aus `ringe()` in `tropfen.gdshaderinc`. Wo Regen aufhört, steht in der Karte `ufer` (Boden, Traufe und First je Meter, auch von Burg und Kirche, `boden.rs`). Seine Spritzer suchen die Stelle in der Tiefe des ersten Durchgangs. **Schnee** nimmt überall `schneeton()` aus `schnee.gdshaderinc`.
7. **Nebel** rechnet Godot nach Tiefe. Boden, Haus, Halm, Kraut und Baum rechnen ihn mit `dunstig()` selbst, gleiche Formel, weil sie so in der Nähe gar nichts rechnen müssen (bis 96 m, aus der Höhe bei Tag ab 71 m, `luftig` in `licht.rs`, das auch die Wiese heller macht). Einer von beiden, nie beide: Wer `FOG` setzt, schaltet Godots Nebel für sich ab.
8. **Am Ende** Belichtung (1,05 nachts, 1,11 am Tag), AgX, Glühen, Sättigung und Kontrast, zuletzt die Farbkurve `tonung()`: am Tag tiefe, leicht warme Schatten, nachts offene blaue.

Teuer sind, der Reihe nach: der Boden (sein Muster allein gut ein Drittel der festen Flächen), Haus mit Kantenlicht, Wasser mit der Suche nach Spiegelbildern (18 Schritte), Laub wegen der Überdeckung.

Für Metal gilt: kein `normalize` auf etwas, das null sein kann, sondern durch `max(length(v), …)` teilen. Kein `pow` und kein `sqrt` aus Negativem. Ein einziger ungültiger Punkt wird im Glühen zum Fleck.

## Woran das Bild spart

- **Häuser haben Stufen.** `formen::rohnetz_haus` legt zu jeder Form drei kürzere Eckenlisten an, Godot wechselt, wenn der Unterschied unter einen Bildpunkt fällt. Die erste lässt weg, was von außen nie zu sehen ist: `zimmerei/src/blick.rs` schaut dafür aus 45 Richtungen auf das fertige Haus.
- **Himmelslicht wird gerechnet.** `licht.rs` fasst Himmel und Gegenlicht in drei Matrizen zusammen, `natur/luftlicht.gdshaderinc` macht daraus Licht im Schatten und Dunst.
- **Der Boden hat Zuschnitte.** `boden.gdshaderinc` ist der Text, `boden`, `boden_trocken`, `boden_heiter` und `boden_gemalt` (alte Täler mit gemalten Bächen) schalten daraus Teile ab, `Licht::schnitt` wählt. Schnee und Pfützen kosten auch dort, wo ihr Zweig nie läuft, weil der Chip den Platz dafür freihält.
- **Längs der Schräge wird nur Farbe nachgeschlagen.** Schräge Filterung kostet je Zugriff etwa das Vierfache. Relief und große weiche Muster des Bodens nehmen `textureLod` mit `stufe`.
- **Blut, Wasser, Kerben und Abdrücke sind Kästen** (`fleck.rs`, `abdruck.rs` und die Shader dazu), keine Godot-Decals. Sohlen, Pfoten und Räder liegen zu Tausenden in einem MultiMesh (`abdruck.rs`), Flecken einzeln. Nur der Lichthof unter Fackeln und Wachen ist noch eines. Auf Laub und Rinde brauchen sie `auf_rinde()`, weil Bäume später gezeichnet werden.
- **Der Himmel gehört zum festen Durchgang.** Er ist ein Dreieck hinter allem (`licht.rs`, `himmel.gdshader`), nur eingeschaltet, wenn welcher zu sehen ist. Der Hintergrund steht auf `CAMERA_FEED`, weil Godot nur dort gar nichts zeichnet: Bei einer Farbe mit Dunst legt es einen eigenen Durchgang an, der alle vierfachen Bilder lädt und speichert.
- **Der Mac malt weniger Punkte und vergrößert sie.** Dort malt das Spiel zwei Drittel der Breite und Höhe mit MSAA 2x, und MetalFX Spatial macht aus jedem Bild für sich das volle (`vorab::raeumlich`). Auf dem M2 Air sinkt die Zeit je Bild gegen MSAA 4x in voller Größe um 5 bis 10 ms: Dorf 21,8 → 15,4, Wasser 29,9 → 19,5, Winter 25,0 → 16,9. In Bewegung flimmern Ziegelfugen etwas mehr. Die zeitliche Fassung (`zeitlich 1`) glättet ruhiger, verschluckt aber Regen und Schnee fast ganz und spart weniger. Wer jeden Punkt gemalt haben will, wählt in den Einstellungen „Kanten: Fein“. Linux und Windows nehmen als „Kanten: Flink“ MSAA 2x in voller Größe. Folgen für neue Shader und Durchgänge: `VIEWPORT_SIZE` und `get_internal_size` sind das kleine Bild, Tafeln und Schrift liegen immer im großen. `raeumlich 0.67 1` zeigt dasselbe hier mit FSR 1.
- **Tiefe und Bild nur einmal.** Wasser und Regen lesen über `natur/vorab.gdshaderinc`, was der erste Durchgang schon hat (`vorab.rs`). `hint_depth_texture` und `hint_screen_texture` in einem sichtbaren Shader lösen eine zweite Auflösung und eine Kopie aus, das kostet auf dem Entwicklungsrechner 3 bis 5 ms.
- **Der Fugenschatten kommt aus der Tiefe allein.** `fugen.rs` rechnet ihn vor allem Festen, mit demselben Verfahren wie Godot. Godots eigener lässt jedes Ding vorher seine Normale malen, mit allen Bildern, und löst sie viermal auf: Das kostete dreimal so viel wie der Schatten selbst. Jeder feste, beleuchtete Shader bindet deshalb `natur/fuge.gdshaderinc` ein und setzt `AO=FUGE;` (oder `min(FUGE, …)`), sonst fehlt ihm der Schatten.
- **Das Kantenlicht malen Haus, Ding und Fels selbst.** `natur/kante.gdshaderinc` sucht scharfe Kanten in den Normalen aus `fugen.rs`, Rundungen und Maserung kennt der Stoff selbst. `KANTEN(…)` steht am Ende von `fragment()`, wenn Farbe und Glut fertig sind.
- **Kein sichtbarer Shader darf `hint_normal_roughness_texture` benutzen.** Er brächte Godots teuren Normalenvorlauf zurück.
- **Das Glühen beginnt eine Stufe kleiner.** Godot füllt zuerst ein halb so großes Bild, von dem nie etwas zu sehen ist. `vorab.rs` legt die Zwischenbilder vorher an, das erste in einem Viertel der Breite, die Stärken in `licht.rs` sind dafür um eins verschoben.
- **Eigene Tiefenschärfe.** `linse.rs` rechnet nur die oberen Zeilen, in denen etwas weit genug weg ist. Godots Linse geht viermal über das ganze Bild und löst die Tiefe noch einmal auf.
- **Fels und blankes Metall haben eine eigene Fläche.** Derselbe Shader wie am Haus, mit `#define FELS` oder `BLANK` davor (`formen.rs`, dazu je eine Zeile in `werkzeug/shadertraeger`). Als Zweig im Haus-Shader bezahlte sie jede Wand mit.
- **Vor dem Vergrößern wird das Bild ruhig.** Wo der Chip ein kleineres Bild vergrößert, nimmt in `ruhe.rs` jeder Punkt vorher zwei Fünftel von seinen vier Nachbarn. Sonst springt jede dünne Kante und jeder einzelne Glanz bei einer Kamerafahrt von Punkt zu Punkt, und das Vergrößern schärft den Sprung noch. Wer jeden Punkt malen lässt, zahlt dafür nichts. Unser eigenes Godot erledigt es beim Umrechnen der Tonwerte für ein Fünftel der Kosten und zeigt das mit der Einstellung `rendering/scaling_3d/calm_before_upscaling`, dann bleibt `ruhe.rs` weg. Die Formstufen zählen dort gemalte Punkte, nicht die des Bildschirms (`feinheit`).
- **Die Haken laufen auch im Zeichenfaden (»Mehr Kerne«).** Godot ruft `vorab.rs`, `fugen.rs`, `linse.rs` und `ruhe.rs` dann von dort auf. In `render_callback` darf deshalb nichts stehen, was einen Knoten fragt oder etwas aus `thread_local!` des Hauptfadens liest: Was der Haken wissen muss, legt der Hauptfaden vorher in eine `static` (`NASS`, `KRAFT`, `WEITE`). Speicher des Chips gibt nur `linse::gib_frei` zurück.
- **Die Regeln rechnen neben dem Zeichnen.** Ist mit dem nächsten Bild ein Schritt fällig, rechnet ihn `nebenan.rs` auf einem eigenen Kern, während Godot dieses Bild zeichnet. Wer inzwischen nach der Welt fragt, wartet, bis der Schritt fertig ist. Niemand sieht einen halben.
- **Ein Netz für die ganze Wiese.** Gras, Rispen und Blumen teilen sich zwei Karten, `kraut.gdshader` schneidet sie je Pflanze zu. Alles außer den Halmen steht in Kacheln von 32 m. Eine neue Wiesenart kommt in `WIESENARTEN` in `kraut.rs` und braucht keinen eigenen Aufruf.
- **Ferne Halme sind nur ein Dreieck.** Wer außer Reichweite ist, fragt im Shader keine einzige Karte ab.
- **Stoffe sind BC7,** Normalen RGTC. Nicht verdichtet sind Bilder, deren Zahlen etwas bedeuten (`pflasterlage`, `streu`, `windbild`, `feld`).
