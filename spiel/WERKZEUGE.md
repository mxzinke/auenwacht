# Werkzeuge für schnelle Prüfrunden

Alles liegt in `spiel/werkzeug/`, läuft aus jedem Ordner und stellt sich selbst hinten an (`dran`).

| Befehl | Was er tut |
|---|---|
| `live an [STAND]` | Öffnet ein Spiel ohne Bildschirm, das offen bleibt, je Zweig eines |
| `live 'stand ring; sicht 0 -10 210 90 .6; foto a.png'` | Führt Spurbefehle sofort aus, Bild und Antworten kommen gleich |
| `live 'tal 5003; ohne; sicht 0 0 25 195 1.05; foto a.png'` | Frisches Tal zu einer Saat. Unter 1000 die drei alten Täler (Saat % 3), darüber gewürfelt: Saat % 5 = Auental, Weiherfeld, Steingrund, Flusstal, Moor. Nennt Gebiete, Einfahrt, Furten, Felsen, die tiefsten Stellen im Wasser und die Bachmündungen |
| `live DATEI.txt [STAND]` | Spielt eine vorhandene Spur im offenen Spiel |
| `live bau` | Baut Rust, startet neu und macht bei gleichem Stand und gleicher Kamera weiter |
| `live bilder` | Liest geänderte Bilder und glb ein und baut das Bild neu auf, ohne Neustart |
| `runde [WORT …]`, `runde gut` | Feste Ansichten als Bogen, verglichen mit dem letzten guten Stand |
| `gleich [WORT …]` | Prüft unser [eigenes Godot](eigenes-godot/LIESMICH.md): malt feste Ansichten im angehaltenen Spiel auf beide Arten und vergleicht Punkt für Punkt. Braucht `GODOT=…` mit dem Patch |
| `durchgaenge 'BEFEHL; …'` | Zählt, was die Durchgänge eines Bildes zwischen Chip und Hauptspeicher bewegen. `GROESSE=2560x1664` wie auf dem MacBook |
| `element NAME [WORT]` | Stellt die Ansichten eines Blattes aus `spiel/elemente` nach: Bogen, und nach `element merke NAME` auch vorher \| jetzt. Aufbau und Ablauf: `elemente/README.md` |
| `element rund NAME STAND X Z WEIT` | Acht Seiten, von oben und zweimal aus Spielhöhe, alle in derselben Minute |
| `element zustaende NAME STAND "sicht …"` | Derselbe Blick in vier Jahreszeiten, zu vier Tageszeiten, bei Regen, Sturm, Nebel und Schneefall |
| `element liste`, `offen`, `luecken` | Alle Blätter, alle offenen Punkte, und was im Code steht, aber in keinem Blatt. `FERN=1 element …` rechnet auf dem Leihserver |
| `fehler [STAND] [SEKUNDEN]` | Sucht Durchdringung, Sprünge, Schwebendes, rutschende Füße, Ware ohne Ort |
| `glieder NAME [STAND] [SEKUNDEN] [BEFEHLE]` | Misst Füße, Hände und Gelenke aller Leute und Tiere im Tal, Schritt für Schritt: rutschender Fuß, Knick im Gelenk, Sprung eines Gliedes. `TIEF=8` davor nennt die häufigsten Fälle |
| `bau`, `bau check` | Baut oder prüft das Spiel |
| `proben`, `proben voll`, `proben WORT` | Regeltests: die schnellen, alle, oder nach Namen |
| `fern BEFEHL …` | Rechnet auf dem Leihserver, falls einer eingerichtet ist (`fern einrichten`, `fern weg`). `proben` nimmt ihn von selbst |
| `fern cargo run --release -p regeln --example taeler -- mass 5000 40` | Würfelt je Art 40 Täler und zählt Baugrund, Äcker, Stege, Holz, Erz und Fehlwürfe. `bild AUS.ppm SAAT…` malt Karten nebeneinander, `hash 0 30` prüft, dass die alten Täler gleich bleiben |
| `jahreslauf TAGE ARTEN [STAND]` | Mehrere Spieler führen einen Stand auf dem Leihserver Jahre weiter: `nichts` rührt keinen Finger, `vogt` tut, was Wendelin rät, `fleiss` baut und handelt. `NAME=x` trennt Läufe. Tagebücher in `~/.cache/auenwacht-ablage/jahre/NAME/`, Zeile `D` je Tag mit Kasse je Posten |
| `fernlive NAME …` | Wie `live`, aber auf dem Leihserver, viele Spiele zugleich, jedes unter eigenem Namen. Ohne Grafikchip: Start und erstes Bild rund 15 s, danach 4 bis 10 s je Bild (27.12.). Fugenschatten, Kantenlicht, Blut und Abdrücke fehlen dort (`textureSize` stimmt ohne Grafikchip nicht, damit schlägt `DABEI` in `fuge.gdshaderinc` fehl), die prüft man hier. Bilder landen in `~/.cache/auenwacht-ablage/fern/NAME/`, mit `WEG=1` danach nur noch dort. `FRISCH=1` startet neu, wenn das Spiel älter ist als die Bibliothek (auch bei `live`) |
| `fern werkzeug/kirchenlauf TAGE SAAT …` | Mehrere Täler über Jahre bis zur fertigen Kirche: Dauer je Teil, Wartezeit auf Taler, Müßiggang. `ZEILE=1` davor (`fern env ZEILE=1 …`) schreibt eine Zeile je Tag |
| `figuren` | Wie `bewegung/bauen.sh`, rechnet aber nur, was eine Änderung trifft |
| `../bewegung/trachten.sh AUS.jpg …` | Kleider aus der Nähe in jeder Bewegung, mit Wind, Nässe oder Schnee, ohne Einlesen und ohne Spiel. Aufruf steht im Kopf |
| `bildnisse.py` | Leitet aus jedem gemalten Gesicht drei verwandte ab (andere Kleidung, Haut, Kopfform) |
| `wappen.py` | Malt die drei Wappen der Herren für die Tafel, dieselben Formen wie `zimmerei/src/wappen.rs` |
| `freigabe` | Baut die Bibliothek so, wie Spieler sie bekommen, neben das Projekt. `ladezeit` misst mit ihr |
| `ladezeit [neu\|klein\|gross\|titel]` | Startet wie ein Doppelklick, klickt sich ins Dorf und sagt je Abschnitt Wanduhr, Prozessorzeit und längstes Bild, mit leerem und vollem Shadervorrat |
| `shaderbacken Mac\|Linux ZIEL.zip` | Übersetzt alle Shader des Spiels voraus, mit dem offiziellen Editor. `packen.sh` ruft es für Linux selbst, sobald sich ein Shader geändert hat, und legt sie mit `godot/addons/farben` ins Paket. Für den Mac geht es nur auf einem Mac: Ablauf „Shaders“ in unserem Godot-Fork, das Ergebnis gehört nach `~/.cache/auenwacht-farben/Mac.zip` |
| `shadertraeger`, `shaderstand` | Gehören zu `shaderbacken`: für jeden Shader ein gespeichertes Material, sonst findet Godot ihn beim Backen nicht, und woraus sie gemacht sind |
| `titelbild [ORDNER]` | Malt den Titelblick bei Nacht, in der Dämmerung und am Tag, samt Tiefe und Lampen. Neu rufen, wenn die Titelstadt anders aussieht, sonst springt es beim Überblenden |
| `waechterbild.py stand ORDNER`, dann `bild ORDNER` | Nimmt den Nachtwächter des Auftritts aus dem Spiel auf und setzt die Bildfolge zusammen. Neu rufen, wenn sich die Wachen ändern |
| `anfangsbild` | Malt die dunkle Gasse, die man vor dem ersten Bild sieht, aus den Zahlen in bild/src/dunkel.rs |
| `auftrittfilm AUS.mp4 [lang\|kurz] [SEK]` | Nimmt den Auftritt beim Start auf, Bild für Bild mit Ton, dazu ein Bogen alle halbe Sekunde. Mit `--titel --spur DATEI` dahinter auch alles, was danach kommt |
| `schild.py`, `vogtfenster.py`, `buchsiegel.py` | Schnitzen das Schild mit dem Namen, Wendelins Fenster samt Gans, das Buch mit dem Siegel (Python mit numpy, scipy, Pillow) |
| `schliessen [PHASE …]` | Schließt das Fenster mitten im Laden, je Phase einmal, und prüft: endet sauber, richtiges Dorf in richtigem Alter im richtigen Fach, das alte im Fach davor. Den Abbruch der Leistungsmessung prüft `sichern`. `ZUGLEICH=n`, `FREI=0` wie bei `ladezeit` |
| `sichern [FALL …]` | Spielt nach, wo ein Dorf verloren gehen könnte: Messung abgebrochen, Schlussblatt geschlossen, Ordner gesperrt, Fach zerrissen. Je Fall ein eigener Datenordner |
| `dran wer` | Wer baut, prüft und spielt gerade, wer wartet |
| `dran bau\|probe\|figur\|spiel BEFEHL …` | Stellt irgendeinen schweren Befehl hinten an |

## Im offenen Spiel

- Geänderte Shader (`godot/shader`, `godot/natur`) gelten beim nächsten Befehl von selbst. Fehler im Shader stehen in der Ausgabe.
- Zwischen zwei Aufrufen steht die Welt still und kostet keine Rechenzeit. Zeit vergeht nur durch `warte`, `lauf`, `bis`, `suche`.
- `foto` wartet, bis Häuser, Wege, Beete und Schnee fertig sind, hält die Welt dafür an und schreibt dann. Kein `warte 70` mehr davor.
- `titel` zeigt den ersten Bildschirm.
- `auftritt SEK [WIND NASS SCHNEE NACHT]` hält diese Sekunde des langen Auftritts an, ohne Zahl oder mit einem neuen `stand` ist er wieder fort. Vorher `titel; ohne`.
- `sicht X Z DREH WEIT NEIG` ist `blick`, nur kommt die Kamera sofort zur Ruhe. Nur in `live`, in einer Spurdatei für `passe` tut es nichts, dort `blick` nehmen.
- `am HAUS X Z DREH WEIT NEIG` ist `sicht` vom Haus aus: X und Z wie im Bauplan, DREH 0 blickt auf die Front. Bei beiden geht dahinter noch eine Höhe, auf die geblickt wird: Dann weicht die Kamera nicht aus.
- `leg NAME,NAME… X Z DREH [LÜCKE] [HÖHE]` legt Formen aus geraete.glb und waren.glb nebeneinander hin, mit der Vorderseite zur Kamera, die bei DREH steht. HÖHE 0.9 stellt sie auf einen Tisch, genau dorthin blickt `sicht X Z DREH WEIT NEIG`. Ab HÖHE 2 schweben sie, für die Unterseite. `leg` allein räumt sie weg. Mit großem Anfangsbuchstaben sind es Dinge aus dem Hof (`Zier`, `Spur`): `Bank`, `Waescheleine:2` mit anderer Saat, `Kuebel(1)`, `Stockrosen(1-1)`, `Holz(6)!` für die Form aus der Ferne.
- `rohbau HAUS ANTEIL [weg|leer]` baut ein Haus so weit (0 bis 1). `weg`: Es wird abgerissen. `leer`: Es liegt nichts da, also baut niemand weiter.
- `acker NUMMER|alle WUCHS [UNGESCHNITTEN GARBEN]` stellt ein Feld auf jeden Stand des Jahres, mit der Nummer eines Wohnhauses sein Beet.
- `burg STUFE [ANTEIL]` stellt die Burg in jede Ausbaustufe (0 bis 4), mit ANTEIL mitten in den Umbau zur nächsten.
- `musterbogen [N]` zeigt alle Wappen und Rottenzeichen in den Größen, in denen das Spiel sie benutzt, N von 0 bis 5 mischt andere Tücher. `wappen FIGUR TEILUNG TUCH TUCH` (für den nächsten Nachbarn vier Zahlen mehr) legt fest, was auf ihren Fahnen ist, `mast NACHBAR X Z DREH [HOCH]` stellt Fahne und Wandtuch auf, `rottenfahne wache|spiess|bogen|landsturm|herr X Z [NACHBAR]` das Feldzeichen einer Rotte, `roecke TUCH|aus` zieht allen Röcke in dieser Farbe an. `ablegen` räumt alles wieder weg. Zählung wie in den Regeln: Figur 0 Hirsch bis 7 Turm, Teilung 0 ganz bis 3 schräg, Tuch 0 rot, grün, gelb, violett, schwarz, 5 weiß.
- `fremddorf PLAN STUFE STRICH X Z [SAAT] [NACHBAR]` stellt eine fremde Burg mit zwölf Häusern darum auf, `fremdburg PLAN STUFE X Z DREH [STRICH] [SAAT] [NACHBAR] [GEMÜT]` nur die Burg, `dorfhaus ART STRICH X Z DREH [SAAT]` ein Haus. PLAN ist `turmhuegel`, `rundling`, `wasserburg`, `hoehenburg` oder `gutshof`, STUFE 0 Hecke bis 3 Wehrgang, GEMÜT 0 ruhig, 1 wehrhaft, 2 prunkvoll. STRICH: 0 Auwald, Heide, Moor, Nadelwald, Hügel, Flussaue, Hochalm, Eichenhain, Karst, 9 Rodung. Die Konsole sagt, wie viele Flächen das nah und fern sind. Einen flachen, freien Platz nehmen, `ablegen` räumt weg.
- `nachbar [NR] [MAUER] [ANTEIL]` nennt zu jedem echten Nachbardorf Herrn, Plan, Landstrich und die fertige `sicht` auf seine Burg, dazu die Zeichenaufrufe. MAUER 0 bis 3 setzt die Stufe seiner Burg, ANTEIL 0 bis 1 macht sein letztes Wohnhaus wieder zum Bauplatz. Geht nur im großen Land (`gross 5003`).
- `rotte spiess|bogen|landsturm ZAHL [X Z]` legt die Waffen ins Lager, stellt die Rotte auf, wählt sie und schickt sie nach X Z. Mehrmals gerufen sind alle gewählt. Danach `warte 40`, bis sie bewaffnet am Sammelplatz stehen. `feind NR` macht diesen Herrn für vier Tage zum Feind und nennt die Aussicht mit allen Rotten. `modus heer` öffnet nur die Leiste. Den Zeiger setzt `ueber X Z`.
- `sturm NR` schickt alle Rotten gegen diese Burg, als hätte man auf ihr Tor geklickt, `sturm` allein sagt, wo sie sind und wie weit der Sieg ist.
- `wahl nachbar NR` öffnet das Blatt dieser Herrschaft. `gunst NR TAT [MASS]` schreibt ihr heute eine Tat von uns ins Gedächtnis und nennt danach Gunst und Grund, TAT heißt wie in den Regeln: `handel`, `geschenk`, `hilfe`, `heirat`, `wort`, `wortbruch`, `drohung`, `ueberfall`, `brand`, `tote`, `eroberung`, `unrecht`, `neid`, `erbfeind`.
- `bote NR geschenk|handel|frieden|bund|tribut|heirat` schickt uns einen Boten dieses Herrn, `bote NR forderung` lässt ihn nach einem Sieg Taler oder Land verlangen.
- `raub NR [HAUS]` öffnet das Blatt für einen Überfall auf diese Herrschaft, HAUS ist `lager`, `bauernhof`, `burg` … `raub NR HAUS los` ruft sechs Leute zusammen und schickt sie los, die Konsole nennt den Rat dazu. `raub frage` legt den letzten Zug vor das Dorf ins Gras, `raub hetze` setzt ihm auf dem Heimweg Verfolger nach: Dann stehen am linken Rand die Fragen. Vorher `tempo 0`, sonst entscheiden sie nach ein paar Sekunden selbst.
- Ohne Godot malt `cargo run --example wappen` in `zimmerei` dieselben Bögen als PNG, `cargo run --release --example ansicht -- burg|haus|dorf|fremd|ring [SAAT]` (`ring`: fremde Burgen mit den Mauerstücken der Regeln) Bauten aus drei Richtungen.
- `kirche STUFE [ANTEIL] [hoch] [krumm] [vogt|meister] [geruest]` macht dasselbe mit der Stadtkirche (0 bis 6), Stand mit Kirche: `kirche-frei`.
- Wetter: `trocken`, `regen`, `gewitter`, `schneefall`, `regenbogen` springen zu echtem, `wind STÄRKE WOHIN`, `nebel 0–1`, `schnee LIEGT FÄLLT`, `licht STUNDE` (Himmel dieser Stunde, das Dorf lebt weiter in seiner) stellen nur das Bild um, ohne Zahl entscheidet wieder die Uhr. Ein neuer `stand` nimmt alles zurück.
- Nach einem Sprung der Uhr oder einem neuen Stand kurz `warte 12`, damit die Leute ihre Haltung einnehmen.
- Fragen: `mensch WER` und `bau NAME|NUMMER` (alles, was die Regeln wissen, als JSON), `wer METER`, `lager`, `zeit`. WER wie bei `nah`: Nummer, Haltung, Beruf, `erzaehler`.
- `wann SEK` rechnet auf einer Kopie voraus und sagt je Haltung, wann, wo und wer zuerst. Danach mit `bis jemand HALTUNG SEK` hingehen. `bis paar Tanzen 900` wartet auf zwei nebeneinander.
- `beobachte nochmal SEK ALLE WEIT NEIG PFAD [DREH [HOCH]]` schreibt eine Bildreihe `PFAD-0.png`. DREH zählt vom Gesicht aus (0 vorn, 90 Seite), ohne DREH sucht die Kamera eine freie Seite. HOCH sind Meter über dem Gürtel, 0,7 ist das Gesicht. Ebenso `nah WER WEIT DREH NEIG [HOCH]`. Tut es gerade niemand, laufen bis zu zwei Stunden ohne Bild ab, bis es jemand tut (`beobachte Gabeln …`).
- `zusehen SEK ALLE PFAD [TIERART]` macht dieselben Bögen von dem, was vor der Kamera vorbeikommt, mit TIERART vom nächsten Tier dieser Art (vorher `tier ART …`, damit eins im Bild ist).
- In solchen Bildreihen stehen Atem, Staub, Funken und Blut still in der Luft, sobald die Leute weitergehen. Das macht nur die Aufnahme. Mit `zeichne 1` davor wird jedes Bild gezeichnet, dann fliegen sie wie im Spiel (dauert dreimal so lang, bis zum nächsten `stand`).
- Einzelne Zweikämpfe auf freier Wiese stellt `cargo run --profile schnell -p regeln --example duelle -- hand.json duelle.json [SAAT] [PAARE]` auf und sagt je Paar, was es wann tut.
- `uhr` springt, ohne zu durchleben: Buden und Tannengirlanden vom Tag davor bleiben stehen. Für Bilder einer anderen Jahreszeit einen Stand nehmen, der sie erlebt hat.
- `BILDRATE=60 live …` rechnet mit 60 statt 30 Bildern je Sekunde Spielzeit.
- `bis @HAUS HALTUNG SEK` wartet, bis dort jemand genau diesen Handgriff beginnt, und versorgt das Haus mit allem. Danach `zusehen SEK ALLE PFAD` für die Bildreihe aus der eigenen Kamera (so entstehen die im Blatt `handwerksgriffe`).
- `werkstatt HAUS SEK ALLE WEIT NEIG PFAD [DREH] [X Z|bei]` wartet, bis dort jemand einen Griff des Handwerks beginnt, und schreibt die Bildreihe `PFAD-0.png`. DREH zählt von der Hausfront aus, X Z verschiebt die Mitte im Haus, `bei` geht zum Arbeitenden (Förster, Weide). Einen Stand mit jedem Betrieb einmal, frei und mit Vorrat, macht `cargo run --profile schnell -p regeln --example werkstaetten -- hand.json werk.json`.
- Betriebe mit Leuten, Waren und freier Sicht stellt `cargo run --profile schnell -p regeln --example werkstaetten -- STAND.json AUS.json [ART …]` auf, mit ART nur diese, etwa `Holzfaeller Foerster`. Danach im Spiel `neu`, sonst behält ein Haus mit alter Nummer die alte Form.
- Eine Straße, die halb fertig ist, macht `cargo run --profile schnell -p regeln --example wegbau -- IN.json AUS.json X Z X Z kies|pflaster ANTEIL`. `Err(Luecke)` heißt nur, dass sie um etwas herum eine Lücke lässt.
- Ein Fest an jedem Tag des Jahres stellt `cargo run --profile schnell -p regeln --example festbild -- STAND.json TAG STUNDE AUS.json` auf (TAG 1 bis 24, gezählt vom 3. März an). `SCHLEPPT=6` hält an, sobald die Tanne sechs Sekunden unterwegs ist. Ein Stand, in dem das Fest schon läuft, geht von dort weiter: So kommt man zum Abbau (`festbild AUS.json 15 8.3 AB.json`).
- `tu NUMMER HALTUNG SEK X Z DREH` stellt jemanden hin. Freie Wiese ohne Bäume: -70 -4.
- `trachten mann3,frau:wirt,kind2 X Z DREH [WORT …]` stellt Leute in einer Reihe auf: Art und Kopf, hinter dem Doppelpunkt das Kleid aus `tracht.py`. WORT: `winter`, `regen`, `arm`, `barhaupt`, `rang`, `verband`, `buendel`, `kind` oder eine Haltung wie `Fegen`. Nach `uhr` rufen, `ablegen` gibt ihnen ihre Kleider zurück.
- `BREIT=5000 live 'mensch 177'` kürzt lange Antworten nicht.
- `spuren` sagt, wie viele Plätze im Ring der Abdrücke schon vergeben waren (24576 sind es), wo die letzten zwölf sind und wo die Fährte der Wölfe läuft.
- Was die Maus zeigt, ohne zu klicken: `wahl haus ID|mensch WER|platz X Z|gebiet X Z|nichts` wählt aus, `modus bau ART|reihe ART|mauer|wache|abriss|revier HAUS|karte|ware NAME|schau` nimmt etwas in die Hand, `ueber X Z` legt den Zeiger auf diese Stelle, `hand ART` auf den nächsten Platz, der geht. `posten WER X Z` schickt eine Wache hin. Hinter `modus` erst `warte 2`, dann `wahl`.
- Alle Befehle: Kopf von `bild/src/live.rs` und `bild/src/spur.rs`.
- Der Anschluss ist eine Datei des Benutzers (Unix-Socket), kein Netzwerk. Der Code steckt nur im Profil `schnell`, nie in `packen.sh`.

## Laden

- Alles, was ein Dorf braucht, entsteht in einer Arbeit mit Atempausen (`landschaft/src/atem.rs`, `bild/src/umzug.rs`). Wer dort etwas Langes einbaut, ruft dazwischen `atme()` oder `genug()`, sonst ruckt der Vorhang.
- Mit `AUENWACHT_LADEZEIT=1` schreibt das Spiel, was wie lange dauert. `LANG 80 ms von a.rs:10 bis b.rs:20` heißt: zwischen diesen zwei Stellen fehlt eine Atempause.
- Eine Spur mit `eilig` als erster Zeile drückt Knöpfe und lädt Stände schon, während die Titelstadt noch entsteht. Spuren ohne `--titel` bauen weiter alles auf einmal und zählen dieselben Bilder wie früher.
- `godot/vorrat.sh` rechnet einmal aus, was man von den üblichen Häusern sieht (`haeuser.sicht`, 1,5 MB). `packen.sh` ruft es selbst.
- `packen.sh [linux|mac|windows]` baut ein Paket, ohne Angabe alle drei. Das für Windows entsteht mit zig und dem Godot von der Stange, starten lässt es sich hier nicht.
- `packen.sh linux` übersetzt die Shader vorab mit (braucht `xvfb-run`) und sagt „Shader gebacken“. Für den Mac kann das nur ein Godot auf einem Mac. `FERN=1` baut auf dem Leihserver.
- Wer den allerersten Start misst: `godot/.godot/shader_cache` vorher löschen, sonst sieht er zu schnell aus.

## Was der Grafikchip braucht

`passe SPUR.txt STAND [BREITExHÖHE]` zeigt je Zeichenschritt die Millisekunden, je Abschnitt zählt das schnellste Bild. Es belegt einen Spielplatz und sagt am Ende, wie viele andere Spiele liefen. Dann sind die Zeiten der Schritte verrauscht. Die Spalte »Chip« zählt nur, was der Chip für dieses eine Spiel gearbeitet hat: Sie schwankt auch neben acht anderen Spielen kaum um mehr als 2 ms, damit vergleicht man. Am besten beide Fassungen in einem Lauf, jede mit eigenem `fort NAME`, dazwischen `fort pause`. `ALLES=1` zählt auf, was im Rest steckt. Maß ist seit dem 26.12. 2560x1664, so zeigt es der Mac des Auftraggebers.

- `fort WORT` beginnt einen Abschnitt und blendet aus, dessen Shader so heißt, `zurueck WORT` holt es wieder, beides ohne WORT meint alles. Häuser gehen dabei mit ihren Fenstern, nur die Scheiben nimmt `leer glas` weg, `voll glas` bringt sie wieder. `einfarbig 1` malt alles grau und ohne Licht: Was dann noch bleibt, sind Ecken, Durchgänge und Glättung. Ein Wort ohne Shader ist nur ein Name (`fort mittag`), `fort pause` zählt nicht.
- `ecken` listet, welche Shader gerade wie viele Dreiecke zeichnen (feinste Stufe), mit `Schatten` davor noch einmal, was bis 110 m Schatten wirft. `ecken ding` zählt die einzelnen Stücke auf. Die letzte Zeile nennt, was wirklich gezeichnet wurde. `lampen -1` löscht alle Lampen.
- `guete blende|gluehen|ssao|stufen|schatten …` stellt Tiefenschärfe, Glühen, Fugenschatten, Formstufen und Schatten um. `guete linse 1` nimmt Godots Tiefenschärfe statt der eigenen. `guete stufen 0` zeigt immer die feinste Form, damit prüft man, ob eine Stufe auffällt. `guete ruhe 0` lässt ein vergrößertes Bild so hart, wie es gemalt ist, `guete ruhe 40` ist wie im Spiel (nur im amtlichen Godot, unser eigenes macht es immer).
- `baeume 22 58` legt fest, bis zu wie vielen Metern eine Baumgruppe ihre nahe und bis wohin sie ihre mittlere Fassung zeigt. Der Shader hat sie bis dahin schon ineinander übergeführt, größere Zahlen (`baeume 40 90`) müssen also dasselbe Bild geben. Tun sie es nicht, springt der Baum beim Zoomen.
- `durchgang 0|1 0|1` schaltet im eigenen Godot das Auflösen am Ende des Durchgangs und den gemeinsamen Durchgang, ohne Zahlen sagt es nur, ob Wasser im Blick ist.
- `starr 1` hält alles an, auch Wasser und Rauch, damit zwei Bilder Punkt für Punkt vergleichbar sind. `starr 0` löst es.
- `zeitlich 1` malt nur zwei Drittel der Breite und Höhe und lässt den Chip das Bild aus mehreren zusammensetzen (Mac MetalFX, hier FSR 2). `raeumlich 0.67 1` malt genauso klein und vergrößert jedes Bild für sich, so macht es der Mac von Haus aus. Zurück geht es mit `msaa 2`.
- `msaa 0|1|2` stellt die Kantenglättung. `msaa 2 1` lässt Godot dabei Tiefe und Bild selbst kopieren, wie ohne `vorab.rs`.
- `shader natur/boden DATEI` malt ab jetzt mit diesem Text: zwei Fassungen vom selben Fleck.
- `grenze 88 60`: Was bei 88 m seine Form wechselt, tut es bei 60 m.
- `wert x_sonne SEK` stellt nur Sonne, Mond und Sterne um so viele Sekunden vor, auch bei `starr 1`: So sieht man, ob Schatten krabbeln. `wert x_raster 0` lässt ihr Raster dabei laufen, `wert x_weich 1.6` ist die Weichheit der Schattenkante, `wert x_abstand 1.3` ihr Abstand vom Werfenden.
- `ausschnitt X Y BREIT HOCH DATEI` schreibt ein Stück des zuletzt gemalten Bildes, schnell genug für Reihen. Vorher `zeichne 1`, dazwischen `warte 3`.
- `wert x_ssao 0`, ebenso `x_glow`, `x_schatten`, `x_kanten` schalten Teile des Lichts. `x_gross 1` und danach `msaa 1`, `msaa 2` zeigt Godots großes Glühen, `x_kuppel 1` nimmt Godots eigenen Durchgang für Himmel und Dunst dazu.
- Die Karte taktet herunter, wenn wenig zu tun ist: Zahlen aus kleinen Fenstern sind zu hoch.

## Fotorunde

Ansichten stehen in `werkzeug/ansichten.txt`, eine je Zeile. Der gute Stand ist für alle Zweige derselbe und liegt mit den Bögen in `~/.cache/auenwacht-ablage/runde/`. Ein Stern heißt: über 1,5 % der Felder anders oder ein Helligkeitswert um mehr als 1 verschoben (p2 und p98 um mehr als 3). Dann zeigt `NAME-anders.jpg` gut, jetzt und wo. Ohne Änderung blieben es höchstens acht von 792 Feldern, meist Leute und Tiere. `runde gut` erst rufen, wenn man die Bilder angesehen hat.

## Fehlersuche

Hat das Wasser ein Muster aus kleinen Kacheln und keinen Grund, oder steht `named_textures.has(key)` im LOG, dann ist ein Shaderteil noch nicht eingelesen: `live aus; dran bau godot/einlesen.sh`.

`fehler` nennt je Art die Zahl, die häufigsten Fälle und je einen Ort mit Uhrzeit, den `live 'sicht X Z 200 12 .4; foto a.png'` zeigt. Zahlen immer mit dem Lauf vor der eigenen Änderung vergleichen, nicht mit null. Diese Arten sind auch ohne Fehler laut:

- `steht im Verbauten`: Musiker auf der Bühne, Angler auf dem Steg, Händler am Stand.
- `in der Hauswand`: Arbeitsplätze unter einem Vordach, etwa Kneten am Braukeller.
- `im Baum`: das Räuberlager.
- `steht 8 s nur da`: Feldarbeit und Räuber.

Sprünge und rutschende Füße zählt es nur nah an der Kamera, `ORT="X Z" WEIT=20 fehler` stellt sie woanders hin.

Ohne Bild und genauer sucht `cargo run --release -p regeln --example beobachte -- STAND.json` einen Tag ab. Davor als Umgebung: `ZEIGE=durch` druckt jeden Fall, dessen Name so beginnt, `KARTE="X Z R"` malt die Felder um einen Ort (`.` frei, `#` zu, `z` Zaun, `H` Haus), `DREHT=1` die letzten Schritte von jedem, der auf der Stelle tritt, `FOLGE="NUMMER STUNDE"` acht Sekunden einer Person Takt für Takt.

## Regeltests

Alle Tests sind ein Programm. Eine neue Datei in `regeln/tests` muss in `tests/alle.rs` stehen, sonst wird `keine_datei_fehlt` rot. Einzeln: `proben strasse::` oder `proben auf_dem_markt`. Was `proben` weglässt, steht in `werkzeug/langsam.txt`. Vor dem Zusammenführen `proben voll`.

## Figuren

`figuren` merkt sich je Clip, Gerät und Textur, welche Zeilen, Tabellenfächer und Dateien gebraucht wurden, und rechnet nur neu, was davon anders ist. Das Lager liegt in `~/.cache/auenwacht-werk/figuren`, `figuren ganz` leert es. Der erste Lauf rechnet alles und ist langsamer als `bauen.sh`.

## Warteschlange

Zwei Bauten, ein Probelauf, ein Figurenbau und zwei Spiele zugleich, der Reihe nach über alle Zweige. Wer stirbt, gibt seinen Platz frei. Ein offenes Spiel ohne Auftrag hält keinen Platz. Die Schlange hilft nur, wenn alle sie benutzen: eigene schwere Befehle mit `dran bau …` starten.

## Vorher und nachher

Gemessen am 24.12.2026 auf dem gemeinsamen Rechner, Last in Klammern.

| Was | Vorher | Jetzt |
|---|---|---|
| Andere Ansicht, Bild | 34 s, jedes Mal neuer Start (31) | 5 s (35) |
| Anderer Stand, Bild | 34 s (31) | 15 bis 18 s (25) |
| Shader geändert, Bild | 34 s (31) | 6 s (35) |
| Bild oder glb geändert, Bild | 32 s Einlesen + 34 s Start (31) | 27 s, dann 8 s (29) |
| Rust in `bild` geändert, bis das Spiel wieder steht | 2 bis 5 min laut Auftrag | 80 s (20) |
| Rust in `regeln` geändert, nur Bau | nicht gemessen | 77 s (41) |
| Neuer Zweig, erster Bau | über 500 s, abgebrochen (32–47) | 107 s (37) |
| Sechzehn Ansichten mit Vergleich | sechs Bilder 3 bis 10 min laut Auftrag | 3 min (38), 4,5 min neben drei fremden Spielen (38) |
| Regeltests nach einer Änderung, schnell (95 von 106) | gab es nicht | 42 bis 47 s (21) |
| Regeltests nach einer Änderung, alle | über 30 min, davon 26:36 Bauen; beim letzten Test vom Zeitlimit beendet (17–55) | 3:13 min (22) |
| Figuren ohne Änderung | 5:33 min, 126 s Rechenzeit (38) | 9 s, 2 s Rechenzeit (45) |
| Figuren, eine Textur geändert | 5:24 min, 124 s Rechenzeit (43–28) | 46 s, 12 s Rechenzeit (43) |
| Figuren, eine Bewegung geändert | 4:24 min, 117 s Rechenzeit (28–19) | 92 s, 32 s Rechenzeit (28) |
| Fehlersuche über einen Spieltag | eigenes Beispiel bauen und laufen lassen | 4 s, dazu 20 s mit Bild (22) |

Der alte Testlauf baute zusätzlich 22 Beispiele und lief zum Teil neben eigenen Bauten. Die Rechenzeiten bei den Figuren hängen kaum von der Last ab. Beide Figurenproben waren byteweise gleich mit dem vollen Bau.

## Was nicht geht

- Rust im laufenden Spiel nachladen: Godot sperrt das außerhalb des Editors („GDExtension reloading is disabled"). `live bau` baut und startet neu, Stand und Kamera bleiben.
- Bildrate messen: Das offene Spiel rechnet mit festem Takt und zeichnet nur für Fotos. Dafür weiter `messen.sh`.
- Ton prüfen: Das offene Spiel ist stumm.
- `live bilder` tauscht Bilder und glb aus. Für neue Clips, die Rust noch nicht kennt, braucht es `live bau`.
