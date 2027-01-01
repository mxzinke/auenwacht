# Bewegungen für Auenwacht

`spiel/bewegung/bauen.sh` erzeugt und prüft das Paket in `spiel/godot/leute/`. Das Skript verwendet uv, Python 3.12, NumPy und SciPy. uv lädt die festgelegten Versionen beim ersten Aufruf. Mit den passenden Python-Paketen geht auch `python3 spiel/bewegung/bewegung.py`.

## Gehen und Rennen

Die Kurven in `Pose.schritt` und `Pose.pendeln` sind von Hand gesetzt. Als Maßstab dienen beim Gehen das [fast gestreckte Standknie und gut 60° Beugung im Schwung](https://pmc.ncbi.nlm.nih.gov/articles/PMC8361578/) und die [geringe Bodenfreiheit der Spitze beim Durchschwingen](https://pmc.ncbi.nlm.nih.gov/articles/PMC4021142/). Beim Rennen orientieren sich Abstoß, Flug und Beugung unter Last an [Novacheck, The biomechanics of running, Abb. 6 und 7](https://www.niccostiff.co.uk/wp-content/uploads/2020/02/Biomechanics-of-running-gait.pdf#page=6). Die Werte sind Richtgrößen. Für die Spielfiguren sind die Bahnen an Beinlänge und Schuhe angepasst.

Ein Durchlauf umfasst zwei Schritte. Links steht der Schuh ab Beginn für 59 % der Zeit, beim Rennen für 36 %. Rechts ist die Phase um einen halben Durchlauf versetzt. Bei Änderungen auch `Standfuss` und die Gangwahl in `bild/src/leute/ablauf.rs` prüfen. Die Höhe allein unterscheidet den flachen Schwung nicht zuverlässig vom Stand. Die Personennummer und das Alter ändern den Bildtakt bei gleichem Weg. Träger einer gemeinsamen Last und Kind und Erwachsener an der Hand behalten ihren gemeinsamen Takt.

`bauen.sh` liest die exportierten Gelenke zwischen den Schlüsselbildern zurück. Die Ausgabe nennt die Höhe der Schuhspitze in der Schwungmitte, die Kniebeugung bei Aufsatz, Standmitte und größter Beugung im Schwung (0° ist gestreckt) sowie den kleinsten und größten Innenwinkel am Ellenbogen (180° ist gestreckt). Im Spiel meldet `suche 10 alle` unter `GANG` den größten horizontalen Abstand zwischen zwei Positionen desselben Standfußes in Weltkoordinaten, einschließlich des ersten und letzten Bilds der Standphase.

## Spieß und Bergung

Der Stoß geht mit der rechten Hand allein, der Schild bleibt links vor dem Körper. Die Hand sitzt um `VOR` (0,28 m, `kampf.py`) weiter vorn am Schaft als bei der Wache.

`schau.sh mann_stoss_mit_abwehr_stoss frau_aufrappeln mann_bahre` zeigt den Stoß im Paar, den Übergang vom Boden und die ganze Trage. Der Abstand im Kampf beträgt 1,35 m. Stoß und Abwehr beginnen gemeinsam und treffen sich nach 0,55 s. Das Aufrappeln beginnt in der Endpose von `sturz_2` und endet nach 1,70 s in der ersten Pose von `krank`.

Im Spiel bilden zwei Träger und eine Bahre eine Gruppe. Beide Träger schauen nach +Z und stehen bei Z ±1,15 m. Der Gang `bahre` läuft bei 0,95 m/s mit 1,18 s je Doppelschritt. Das Gerät `bahre` und die Figur mit `bahre_liegen` stehen zusammen bei Y = 0,80 m über der Gruppenmitte. Der Kopf zeigt nach −Z. Die Bahre wird einmal für die Gruppe erzeugt, die Hände greifen links und rechts bei X ±0,35 m. Die Nahprobe hält die Gruppe in der Bildmitte.

## Nahprobe

```bash
spiel/bewegung/schau.sh mann_hacken frau_gehen_schulter kind_spielen
FIGUR=1_0 BOGEN=1 spiel/bewegung/schau.sh kind_gehen
```

Die Probe läuft unter Linux mit Bash, Python 3, Godot 4.8, Xvfb und ImageMagick (`montage`). Sie nutzt die Vulkan-GPU wie die Technikprobe. Der Pfad zum Godot-Programm lässt sich mit `GODOT` setzen. Die GLBs werden direkt über GLTFDocument geladen. Der Prüfer braucht keinen Import des Spielprojekts.

In `schau/ausgabe/` entstehen je Clip Einzelbilder, ein JPG-Kontaktbogen mit zehn Bildpaaren und bei vorhandenem ffmpeg ein stummes MP4 mit 30 Bildern/s. Je Paar steht links die Vorderansicht und rechts das Profil. Treffer liegen auf dem jeweils nächsten Bild. `BOGEN=1` rendert nur die zehn Bildpaare. `FIGUR=1_0` wählt die zweite Tracht in höchster Detailstufe und schreibt in einen eigenen Unterordner. Die erste Ziffer reicht bei Erwachsenen von 0 bis 3 und bei Kindern von 0 bis 1. Die zweite Ziffer bezeichnet die Detailstufe 0 bis 2. `schau/streifen.py BLATT.jpg 1_0 clip …` setzt danach viele Bewegungen untereinander auf ein Blatt. Was im Verzeichnis der [Prüfliste](PRUEFUNG.md) fehlt, lässt der Bau nicht durch.

## Begegnungen und Arbeit

```bash
./schau.sh mann_umarmen_mit_kind frau_umarmen_mit_kind kind_weinen frau_suchen mann_verbeugen
python3 schau/stellen.py /pfad/zu/hand.json umarmung traum nacht fund ruf griff feld beil schur fang bier brot schmiede tanz
```

Die Umarmung beginnt im Abstand 0,53 m, der Paartanz bei 0,85 m. Beide Personen blicken einander an und starten gleichzeitig. Eine Schrittfolge dauert 2,4 Sekunden. Die Spielszene ordnet erwachsene Tanzende im Abstand 0,64 bis 1,07 m auf annähernd ebenem Boden paarweise zu. Wer allein tanzt, stemmt eine Faust in die Hüfte und schwingt den anderen Arm über dem Kopf. Die Haltungen für Fang, Schafschur und Schlafwandeln kommen aus den Regeln.

Die Spuren für `ladung` und `eimer_r` tragen auch Werkstücke. Ihre Skalierung gehört zur Animation. Saat, Kraut, Garbe, Erdscholle und Scheithälften setzen zwischen zwei sichtbaren Bewegungen in verkleinertem Zustand zurück. Auf dem Amboss berührt die Bahn des Hammers die Oberseite des Eisens bei Y 0,781. Die Zange hält das andere Ende. Beim Hacken holt die linke Hand das nächste Scheit vom Stapel, die Hälften bleiben neben dem Klotz liegen. `abschlagen` (nur Kind, 1 s, Berührung bei 0,42 s) setzt 0,7 m hinter dem gefangenen Kind an. Beim Handel wechselt die Ware aus dem Auftrag des Käufers bei 2,38 s den Besitzer.

## Stand und Schlag prüfen

Beim Bau misst `pruefen.py` den Abstand zwischen den Griffen des Tanzpaars sowie die Bewegung von Ferse und Ballen in den Standphasen. Die Probe rechnet die Drehung der ganzen Figur samt Weg um den Partner oder den Maibaum ein. Im laufenden Spiel liefert `werkzeug/live 'stand /pfad/zum/fest.json; tempo 1; warte 12; suche 9 alle'` die Zeilen `TANZ`. Die Messung erfasst die größte waagerechte Entfernung zwischen zwei Positionen desselben Zehengelenks in einer Standphase, einschließlich der Korrekturen am Skelett. Wechsel zwischen Bewegungen stehen gesondert im Bericht.

Ein Schnitt dauert im Clip 2,2 Sekunden. Bei 0,90 s erreicht die Schneide das untere Ende des Büschels. Die Faust hält die 79 cm langen Halme rund 34 cm über dem Schnitt und lässt sie bei 1,64 s los. Die Büschel liegen schräg zur Laufrichtung flach auf den Stoppeln. Für die nächsten vier Schnitte bleiben sie als Schwad sichtbar. Während es fällt, rückt der Schnitter in zwei Schritten um 18 cm nach. Die Regeln passen das Tempo an die Zeit bis zum nächsten Standort an. Die Probe erfasst auch über die Schleifengrenze hinweg jede Spanne von 0,3 s. Kopf, Hand oder Klinge müssen dabei mindestens 3 cm zurücklegen. Der Dreschflegel trifft bei 1,20 s mit dem ganzen Klöppel, der zweite Drescher ist um 0,90 s versetzt. Beim Bau werden Klinge, Büschel, Griffe, Gelenk des Flegels und beide Enden des Schlagholzes geprüft.

## Aufnahme im laufenden Dorf

Zuerst das Spiel bauen und das Godot-Projekt importieren. Aus dem Projektstamm lassen sich einzelne Einstellungen oder ganze Gruppen aufnehmen.

```bash
spiel/bauen.sh --schnell
"${GODOT:-$HOME/.cache/auenwacht-godot/linux/Godot_v4.8-stable_linux.x86_64}" --headless --path spiel/godot --import
python3 spiel/bewegung/schau/stellen.py /pfad/zu/hand.json weg holz brett werk probe verkauf gefecht wache blutfrei
spiel/bewegung/dorf.sh /pfad/zu/stand1.json wald '[["baum","frau_faellen",71.58,-19.85,0.13,0.29,4.12,47,0.88,0.51,0]]'
```

`schau/stellen.py` kennt die Figuren und Bauten der Prüfdörfer vom 24.12.2026. Neben `hand.json` brauchen `hieb` und `wald` die Datei `stand1.json`, `hof` braucht `stand2.json`. Die Gruppen `weg`, `hafen`, `hof`, `wald`, `hieb` und `flug2` laden unveränderte Spielstände. Die übrigen verwenden Kopien mit gezielten Arbeitsaufträgen oder Figurenstellungen. `blutfrei` schaltet Blut in einem eigenen Benutzerverzeichnis ab. Die Aufnahmen liegen unter `schau/ausgabe/dorf/GRUPPE/`. Pro Einstellung entstehen Einzelbilder, Kontaktbogen und stummes MP4. `bilder.tsv` enthält Name, Bildnummer, abgespielten Clip, Clipzeit, Weltposition und Kameraabstand zum Bildziel.

Für beliebige Dörfer nimmt `dorf.sh` eine JSON-Liste mit je einem Eintrag pro Einstellung. In Reihenfolge sind das Ausgabename, Clipmuster, Suchzentrum X und Z, Drehung und Neigung in Radiant, Abstand in Metern, Bildzahl, Zielhöhe und optional ein Versatz in X und Z. Das Skript startet über `spiel.sh` und eine Spurdatei die Spielszene. Eine eigene Spurdatei kann als viertes Argument mitgegeben werden. Die Kamera folgt der nächsten sichtbaren passenden Figur. Sie bewegt weder die Figur noch den Abspielkopf. `FPS` setzt den festen Zeitschritt, bei den gespeicherten Gruppen sind es 12 Bilder pro Sekunde. Für diese Probe werden ffmpeg und ImageMagick benötigt.

## Anbau im Spiel

Eine Einheit entspricht einem Meter. +Y weist nach oben, +Z in Blickrichtung und +X zur linken Körperseite. Nur ein Netz der gewünschten Figur und Stufe einblenden. Alle Trachten einer Körperform teilen ihr Skelett. Die ersten 31 Knochen sind bei allen gleich benannt. Für die Erwachsenen kommen drei Ballknochen und die Anbaupunkte für die hängenden Eimer, die Schindel, die Beute und die Last hinzu. Der Clipname beginnt mit `mann_`, `frau_` oder `kind_`.

`clips.json` enthält unter `clips` die Metadaten je Animation. `dauer` und `treffer` sind Sekunden. Treffer beim Überschreiten des Zeitpunkts auslösen und beim Schleifenwechsel beide Teilintervalle prüfen. `schleife` am AnimationPlayer setzen. `heben` und `ablegen` laufen einmal. Die Fortbewegung steckt im Spiel. Auf ebenem Grund verschiebt das Spiel die Figur pro Sekunde Clipzeit um `tempo` Meter nach +Z. Bei vorgegebener Weggeschwindigkeit die Abspielrate mit Weggeschwindigkeit geteilt durch `tempo` skalieren. Ruhende Clips haben Tempo null.

Für Gegenstände bestimmt `geraet` den Mesh-Namen in `geraete.glb`. `hand` beschreibt die Trageweise. Maßgeblich für die Befestigung ist `knochen`. Für Lasten gelten die jeweiligen Anbaupunkte. Stamm, Bretter, Korb und Brennholz folgen dem Knochen `ladung`. Dadurch können sich beide Hände vor dem Aufrichten lösen. Der Schindelbund sitzt am Brustkorb. Das Gerät erhält die globale Transformation des Skeletts, multipliziert mit `get_bone_global_pose(index)` und anschließend mit dem lokalen Transform aus `ort` und `drehung` (Quaternion in der Reihenfolge x, y, z, w). Die Geräteachsen stehen unter `geraete`. Der Korb kann durch den Fischkorb oder ein Bündel mit gleichem Griffabstand ersetzt werden. Die Schüssel sitzt links. Die Angel endet lokal bei ungefähr (0, 1,848, 0,242). `seil.gd` verbindet die Rutenspitze mit dem Wasser oder dem Haken, den Eimer über die Winde mit beiden Händen und das Joch mit der führenden Hand.

Die Arbeitsziele in `schau/schau.gd` sind einfache Messkörper. Die Baumachse liegt bei X 0 und Z 0,95. Die Klotzoberkante liegt bei Y 0,601 und Z 1,055. Der gesägte Stamm liegt quer bei Y 0,866 und Z 0,68. Der Werkbalken beim Hämmern liegt quer bei Y 0,695 und Z 0,62, das Stemmeisen sitzt bei X 0,07. Die Orte stehen in `arbeit.py` (`KLOTZ`, `STAPEL`, `MEISSEL`). Die Hilfsgeometrie gehört zur Probe.

## Herkunft

Die gepackten Körper in `vorlage/` und die vier PNGs sind Kopien der Auenwacht-Modelldaten und Atlanten. Die Trachten enthalten die Auswahl von Kleidungsstücken, Farben und Gesichtsformen der bisherigen Figuren und zwei Kindertrachten. Das Werkzeug benötigt weder Browsercode noch die alte Technikprobe. Die Körper basieren auf dem CC0-Grundmodell von MakeHuman aus [MPFB2](https://github.com/makehumancommunity/mpfb2) in der Fassung 30c159e. Kleidung, Haare und Bemalung stammen aus Auenwacht, siehe [Herkunft der Spielgrafik](../../docs/ASSETS.md). Die Kinder verwenden kürzere Beine, schmalere Schultern, einen größeren Kopf und ein verkürztes Untergesicht. Alle Bewegungen und Geräte entstehen hier aus eigenen Formeln. Es gibt keine fremden Animationsdateien.

## Zusätzliche Proben

```bash
spiel/bewegung/importtest.sh
spiel/bewegung/schau.sh tafel
FIGUR=_wache_0 spiel/bewegung/schau.sh mann_schlag mann_abwehr
spiel/bewegung/schau.sh ochse_gehen huhn_picken kraehe_auffliegen
```

Der Importtest kopiert die Dateien in ein separates Godot-Projekt unter `schau/ausgabe/import/`. Er lädt die importierten Szenen und prüft Spuren, Laufzeiten, Anbaupunkte, Netzzahl, Warenursprung und Dreiecksgrenze. Das Spielprojekt bleibt dabei geschlossen. Die GLBs enthalten pro Animation nur Spuren für das zugehörige Gestell. Godot ergänzt beim Import weitere Spuren. Deshalb gehört `spuren.gd` mit der Einstellung `import_script/path` in den beiden Importdateien zu den gelieferten Daten. Der direkte GLTFDocument-Lader der Nahprobe braucht diesen Schritt nicht.

`tafel` zeigt alle 15 Traglasten in `waren.jpg`, die Stammtrachten in `mann0.jpg` und `frau0.jpg` sowie die zusätzlichen Rollen in `mann_wache.jpg`. Die neuen Rollen verwenden `mann_wache`, `mann_raeuber`, `mann_haendler` und `frau_haendler` jeweils mit dem üblichen Stufensuffix. Die Knoten in `waren.glb` haben den Ursprung mittig unter der Last. Die Geräte in `geraete.glb` verwenden den jeweiligen Anbaupunkt. `ausruestung.jpg` zeigt die zehn neuen Geräte, das Wasserjoch verkleinert.

Waren und Geräte entstehen mit `werk.py` und tragen das gemeinsame Material `stoffe/ding.tres`. `oberflaeche.py` malt dessen 21 Lagen und läuft nur bei Bedarf, `bauen.sh` ruft es nicht auf. `schau/dinge.gd` zeigt alles unter dem Spielshader nebeneinander, auch bei Nacht, Nässe und Schnee. Die Marktstände legen einzelne Formen aus `AUSLAGE` in `geraete.py` aus.

Bei `schmieden` und den bewaffneten Kampfszenen beschreibt das optionale Objekt `zusatz` den zweiten Anbau an der linken Hand mit denselben Feldern wie beim Hauptgerät. Die Zange bleibt über dem Amboss, die Hammerbahn trifft bei Y 0,781 und Z 1,00. Der Tisch beim Kneten ist 0,85 m hoch. Die Griffe des Handkarrens liegen bei X ±0,245 m und Y 0,90 m, beim Mann bei Z 0,418 m und bei der Frau bei Z 0,372 m. Der Strick beim Führen gehört zur Spielszene. Beim Paar- und Alleintanz dauern sechs Schritte 2,4 Sekunden. Das Paar dreht sich in 7,2 Sekunden einmal um seine Mitte. Die Schuhe gleichen den Bogen um 42,5 cm Radius aus, beim Reigen den Bogen um 2,30 m Radius. `schlag`, `schlag_2` und `abwehr` laufen je 1,5 Sekunden mit einem Kontakt bei 0,55 Sekunden. `getroffen` und die beiden Stürze laufen ebenfalls einmalig. Beim Sturz lösen sich die Geräte vom Modell. Die Endpose bei 1,1 Sekunden stehen lassen.

## Paarprobe und Übergänge

```bash
spiel/bewegung/schau.sh mann_schlag_mit_abwehr mann_schlag_2_mit_getroffen_2
spiel/bewegung/importtest.sh mann_stehen_zu_gehen frau_gehen_zu_fegen mann_getroffen_2_zu_sturz
```

Die Paarprobe stellt Wache und Räuber im Abstand von 1,35 m einander gegenüber. Beide Clips bei null starten und gleich schnell abspielen. Die Schwertlänge ab der Griffmitte beträgt 0,59 m. Der schräge Hieb `schlag` und der Querhieb `schlag_2` treffen nach 0,55 s. Die Reaktionen `getroffen` und `getroffen_2` enthalten die Zeit vor dem Kontakt und dauern insgesamt 1,26 s. Beide enden im Rückschritt. Anschließend `kampf_stehen` oder einen Sturz überblenden. Beim Spießstoß gilt ein anderer Abstand.

`rammen` und `rammen_2` tragen den Rammbalken links und rechts (`ramme.py`). Beide dauern 2 s, der Stoß sitzt bei 1,24 s, der Stamm liegt 0,72 m hoch. Der Schwung steht gleichlautend in `bild/src/wehr.rs`.

Bei `schuss` hält die linke Hand den Bogen über `zusatz`, die rechte die Pfeilnocke. Die Sehne verläuft von den Bogenenden bei (0, ±0,67, −0,193) zur Nocke. Nach dem Lösen bei 1,51 s geht sie auf die gerade Verbindung zurück. Die Probe zeigt die Sehne und lässt den Pfeil los. Das Spiel muss den Pfeil zu diesem Zeitpunkt von der Hand lösen und den Flug übernehmen. Für leere Hände bleibt `geraet` leer. Die Einträge in `treffer` markieren bei Gesten den Akzent, etwa den Ruf oder die Übergabe der Münze.

Beim Godot-Import hängt `spuren.gd` den Modifikator `boden.gd` als `Standbein` an die drei Figurengestelle. Nach Änderungen am Importskript die Szene neu importieren. Der Modifikator führt die Füße während der 0,28 s langen Überblendung nacheinander an ihre neuen Ziele. Er verwendet die Bewegung des Figurenknotens in der Welt und die Abspielgeschwindigkeit. Die übrigen Clips behalten ihre gebackenen Schritte.

Der Importtest misst die Übergänge auch ohne Argumente. Mit den optionalen Namen `<art>_<von>_zu_<nach>` rendert er zusätzlich je 19 Einzelbilder bei 60 Hz und einen Kontaktbogen unter `schau/ausgabe/`. Die Probe verwendet die importierte Szene mit AnimationPlayer und Standbein. Die neue Ausrüstung erscheint ab dem ersten Bild nach dem Wechsel.

## Tiere

Die Namen der neun Gestelle entsprechen dem Präfix der Clips in `tiere.json`. Je Tier gibt es die Stufen `_0`, `_1`, `_2` ohne Trachtenziffer. Für die Nahprobe kann man die Stufe mit `FIGUR=_1` wählen. Das Joch bei `ochse_gehen` hängt am Halsknochen. Die Tiere nutzen dieselben Ortsachsen und Temporegeln wie die Leute.

Die Krähe geht die letzten Schritte am Boden und hüpft auf längeren freien Strecken mit beiden Füßen zugleich. Bei `kraehe_auffliegen` hebt sie nach einem Fünftel der 0,92 s ab. Der Höhengewinn von 0,716 m steckt in der Bewegung. Darüber setzt die Spielszene die Flughöhe. `kraehe_fliegen` und `kraehe_gleiten` beginnen und enden in derselben Haltung. `kraehe_landen` bremst in 0,60 s bis zum Aufsetzen, nach 0,96 s sind die Flügel angelegt. Diese Zeiten stehen auch in `bild/src/tiere/kraehe.rs`.

`tiere.sh` prüft die Füße während der Standphase gegen den zurückgelegten Weg, auch zwischen den Einzelbildern. Am nahen Netz misst es die Unterseiten der Pfoten, Hufe und Krallen. Bei den Vögeln prüft es auch die Schnabelspitze beim Picken und die Lage der Schwungfedern beim Falten. Hahn und Huhn teilen sich das Gestell und werden getrennt gemessen.

Die Tiere entstehen ganz in diesem Verzeichnis. `tierwesen.py` beschreibt Knochen, Körper, Kopf, Ohren, Hörner und Federn je Art und malt Fell, Wolle und Gefieder. `tierform.py` macht daraus drei Stufen (nah höchstens 6000 Dreiecke, dann rund 1500 und 300) mit Gewichten und backt Farbe und Relief, `tierkern.py` rechnet die Abstände. Dazu kommen Lamm, Ferkel, Küken, Hahn und Rehbock am selben Skelett.

- `./tierwesen.sh schaf hund` formt und malt einzelne Arten neu, ohne Namen setzt es nur `vorlage/tiere.npz` und die drei Bögen `hof`, `klein` und `wild` (je 2048 × 1024) zusammen. `ENTWURF=1` rechnet nur die nahe Stufe mit halber Farbdichte, `ALLEIN=1` lässt das Zusammensetzen weg.
- `./tiere.sh` rechnet `tiere.glb` und alle Bewegungen neu und prüft sie, das dauert Sekunden.
- `./tierblatt.sh BILD.jpg SPALTEN BREITE HÖHE schaf_gehen:0.25:90:3 …` zeigt Tier, Zeitpunkt, Drehung und Abstand nebeneinander, mit dem Shader des Spiels. Für eine Überblendung folgen nach Neigung, Stufe, Variante, Zielhöhe und Versatz noch Ausgangsclip, dessen Zeitanteil und Blenddauer in Sekunden, etwa `kraehe_landen:0.04:65:2:0.25:0::0.9:0:kraehe_gleiten:0.8:0.075`.

Im Bild trennt Alpha das Fell (nimmt die Farbe `fell` an) von der Zeichnung (nimmt `zeichnung` an), so hat jedes Tier seine eigene Farbe. `COLOR_0` markiert die Augen, sie blinzeln und spiegeln im Shader `fell.gdshader`. Vorderbeine und Rumpf bleiben in jedem Gang im Gelenk: Schulterblatt und Ferse gehen mit, und der Rumpf senkt sich nur so weit wie nötig. Beim Weiden sucht `Vierbeiner` die Halsbeuge, mit der die Schnauze den Boden erreicht.

## Nachtwache, Markt und Fest

```bash
spiel/bewegung/schau.sh mann_wachgang frau_jonglieren mann_decken
spiel/bewegung/schau.sh mann_anstossen_mit_anstossen frau_kind_an_hand_mit_kind
spiel/bewegung/importtest.sh frau_bogen_stehen_zu_schuss hund_gehen_zu_liegen
DREI=1 spiel/bewegung/schau.sh katze_liegen reh_gehen ochse_grasen
```

Der Zusatz `_mit_anstossen` stellt Mann und Frau im Abstand von 1,10 m gegeneinander. Beide Clips gleichzeitig beginnen. Die Krüge treffen nach 1,08 s zusammen. Bei `kind_an_hand` geht das Kind links neben dem Erwachsenen, von Wurzel zu Wurzel bei X +0,585 m und Z 0 m. Beide starten gleich ausgerichtet mit der gleichen Phase. Für alle drei Körperformen dauert der Schrittzyklus 1,03 s bei 1,02 m/s. An Kurven müssen die beiden Figuren als Paar gedreht werden.

Beim Räuber kann `schild_alt` das Gerät `schild` am selben Griff ersetzen. Die Paarprobe verwendet den geflickten Holzschild. In beiden Laternenclips sitzt der Spieß rechts, die Laterne links. Der Lichtpunkt liegt 0,28 m unter dem Ring. Die Hand greift den Spieß 0,49 m über dem üblichen Stoßgriff. Dieser Versatz steckt im Anbau. `koecher` und `horn` stehen als separate Geräte zur Verfügung. Beim Wechsel von `bogen_stehen` zu `schuss` beide Geräte bis zum Lösen am jeweiligen Handknochen lassen. Die Pfeilachse liegt 19 mm rechts vom Bogengriff und 50 mm darüber.

Die drei Bälle in `jonglieren` verwenden die gewöhnlichen Anbaufelder sowie `zusatz` und `dritter`. Die Knochen heißen etwa `frau_ball_rot`, `frau_ball_blau` und `frau_ball_gelb`. Sie führen die Bälle während der ganzen Kaskade, auch im Flug. Die sechs Einträge in `treffer` bezeichnen die Fänge. Bei `musizieren` bewegen sich beide Hände mit der Flöte. Die Probe ist stumm.

Für `hinsetzen` und `aufstehen` bleibt die Figur an derselben Stelle wie bei `sitzen`. Der Übergang beginnt jeweils am Clipanfang.

`DREI=1` rendert die beiden Blickrichtungen nacheinander mit perspektivischer Kamera in drei Metern Entfernung zur Figurenebene. Das Bildfeld passt sich dem Tier an. `spuren.gd` hängt beim Import außerdem `tierboden.gd` an die Tiergestelle. Der Modifikator führt Pfoten und Hufe zurück auf den Boden, wenn sie beim Überblenden darunter geraten. Nach einer Änderung am Importskript beide GLBs neu importieren. Der Importtest verwendet eine eigene Kopie der Szenen und baut deren Importdaten neu auf.

## Leiter, Dach und Nacht

```bash
spiel/bewegung/schau.sh mann_steigen frau_absteigen mann_steigen_last frau_decken_2
FIGUR=_raeuber_0 spiel/bewegung/schau.sh mann_schleichen mann_schleichen_last mann_erwischt
```

Auf der Leiter bleibt die Figur aufrecht ausgerichtet. Die Wurzel startet in der Mitte einer Sprosse und folgt der Leiterlinie. Die Steigung beträgt 72° gegen die Waagerechte. Die lokale Richtung ist (0, sin 72°, cos 72°). `tempo` ist der positive Betrag entlang der Leiter. Bei `absteigen` die Richtung umkehren. Ein Zyklus umfasst zwei Sprossen zu jeweils 0,30 m. `steigen` und `absteigen` dauern je 4/3 s bei 0,45 m/s, `steigen_last` 1,60 s bei 0,375 m/s. Die Probe verwendet Sprossen mit 18 mm Radius und Holme bei X ±0,282 m. Die linke Ansicht zeigt Leiter und Dach schräg von hinten, damit die Arbeitsfläche die Figur nicht verdeckt.

Bei `decken` und `decken_2` liegt die Wurzel unter den Knien auf der 45°-Fläche Y = Z. +Z zeigt zum First, +Y bleibt senkrecht. Die Figur nicht mit dem Dach kippen. Die Schindel ist 19 mm dick. Die Hammerbahn trifft bei 0,69 / 1,21 / 1,85 s bzw. 2,41 / 3,04 s. Bei `decken_2` hängt die Tasche am Becken. Der bewegliche Anbau `schindel` folgt dem Griff und bleibt nach dem zweiten Schlag auf dem Dach, bis er kurz vor Schleifenende in die Dachfläche einsinkt. Dauerhafte Schindeln legt die Baustelle an.

Bei `tragen_eimer` hängen die zwei `haengeeimer` als `zusatz` und `dritter` an den Knochen `eimer_r` und `eimer_l`. Bei einem Clipwechsel alle drei Geräte samt Anbaupunkt und Lage austauschen. `sitzen_reden` wendet sich dem Nachbarn links zu. `sitzen_trinken` verwendet dieselbe Bankhöhe wie `sitzen`. `lachen` ist einmalig, `zeigen` wiederholbar.

`mann_schleichen` und `mann_schleichen_last` dauern je 1,22 s bei 0,95 m/s. `mann_erwischt` beginnt in der Anfangspose von `mann_schleichen_last` und endet nach 1,20 s in der Anfangspose von `mann_rennen`. Den Sack bei 0,35 s am Knochen `mann_beute` lassen. Dieser führt ihn während des Falls bis zum Aufprall und Nachfedern. Falls die Beute dauerhaft liegen bleiben soll, ihre Weltlage vor dem Wechsel zu `mann_rennen` übernehmen.

## Handkarren und Bestaunen

`kippen` (1,2 s) hebt die Holme an, bis die Ladung vorn herausrutscht, und setzt sie wieder ab. Der Winkel steht in `folgen.py` und noch einmal in `bild/src/hof.rs` (`gekippt`): beide immer zusammen ändern. Das erste Bild dient auch dem Stehen am Karren.

`staunen` beugt sich über einen Fund am Boden, `bestaunen` schaut nach oben oder in die Ferne. Welcher Clip läuft, entscheidet `bild/src/leute.rs` danach, ob in der Nähe etwas liegt.

## Arbeit in den Betrieben

- Die Griffe eines Umlaufs stehen in `regeln/src/werk.rs` (`griffe`), Haltung für Haltung, der letzte mit dem Ergebnis. Was Wege und kurze Griffe kosten, geht vom langen Griff ab. Danach mit einem Dorf nachmessen, ob je Umlauf gleich viel herauskommt.
- Was in der Hand liegt, gehört zum Clip (`werkstueck.py`, `geraete.py`). Was im Haus steht und sich dabei ändert (Glut, Blasebalg, Maische, Sack, Stein in der Wand), zeigt `bild/src/gewerk.rs` nach demselben Plan.
- `gewerk::entnommen` nimmt aus dem Vorrat, was schon in der Hand oder im Feuer ist. Sonst läge die Garbe zweimal da.
- Namen in `geraete.glb` und `waren.glb` dürfen sich nicht gleichen, die Ware gewinnt.

## Hände

`hand.py` formt die Hand des Grundkörpers um, bevor irgendetwas anderes sie anfasst: Knöchel und Mittelgelenk liegen dort,
wo die Finger knicken, jeder Finger hat eigene Gelenkhöhen (`FINGER`), das Endglied ist leicht gebeugt, die Finger liegen
beieinander. `GROESSE` stellt Breite und Länge je Figur ein, `BUND` das Ärmelende am Handgelenk. Der Griffpunkt (`GRIFF`,
`Figur.hand`) hängt nicht an der Größe: Werkzeuge und Lasten bleiben liegen, wo sie lagen. Wie weit die Finger in einer
Haltung zugehen, steht als `curl` am Ende von `Pose.arm`, dort auch der Daumen: offen, anliegend oder um den Stiel.
