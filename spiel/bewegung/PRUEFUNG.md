# Bewegungsprobe vom 24.12.2026

Geprüft mit Godot 4.8, Vulkan Forward+, Intel HD Graphics P530 und Xvfb. Die [Anleitung](README.md) beschreibt den Aufruf. Unter `schau/ausgabe/` liegen je Name der Kontaktbogen, das MP4 und ein Ordner mit Einzelbildern. Links sieht man die Figur von vorn, rechts von der Seite. Das Bild beim Fällen ist etwas gedreht, damit der Baum die Hände freigibt.

Die erste Runde umfasste 49 Clips mit 4.093 Einzelbildern und je zwei Ansichten. Die Erweiterung um 41 Figurenclips und 31 Tierclips ist unten dokumentiert. Ich habe die Bewegungen als Bildstreifen und die Filme über daraus decodierte Bildfolgen gesichtet. Kritische Phasen habe ich in den großen Einzelbildern geprüft. Die Übersichtsstreifen sind verkleinert. Die Hauptprobe verwendet Tracht 0 und Detailstufe 0. Die anderen Trachten und Detailstufen sind nur stichprobenartig geprüft. Die Einsatzorte in der Tabelle bezeichnen die vorgesehene Verwendung. Die Prüfung umfasst die separate Szene. Die dritte Runde ersetzt die älteren Befunde zu Kampf, Händen und Schöpfen. Sie prüft auch die importierten Übergänge im Godot-Spieler. Der Test im laufenden Dorf mit Geländehöhen und Richtungswechseln bleibt offen.

Aktueller Stand mit 120 Figurenclips und 31 Tierclips. Die Prüfung per ffmpeg konnte alle 151 Einzelclipfilme dekodieren. Dazu gehören 11.841 gespeicherte Bildpaare. Acht zusätzliche Kampffilme zeigen beide Figuren zusammen.

## Messungen

`bauen.sh` prüft die vorbereitete GLB vor dem Ersetzen der Zieldatei. Aus den lokalen Spuren berechnet das Werkzeug mit linearer Interpolation und Quaternion-Slerp rund 120 Weltposen je Sekunde. Alle 120 Figurenclips bestehen diese Prüfung.

| Messung | Größter Wert | Grenze |
|---|---:|---:|
| Standfuß mit zurückgerechneter Wegstrecke | 5,54 mm | 20 mm |
| Griffpunkt zu Stielachse, zweitem Tragegriff oder Stützpunkt | 14,96 mm | 20 mm |
| Schleifenlücke bei Position und Drehmatrix | unter 0,00001 | 0,00001 |
| Kniebeugung | 139,04° | 150° |
| Ellenbogenbeugung | 148,40° | 150° |
| Abknicken Hand gegenüber Unterarm | 77,14° | 80° |
| Drehung eines Knochens je Prüfschritt | 14,90° | 25° |

Die Fußmessung wechselt beim Abrollen von der Ferse über die Sohle zum Ballen. Beim Greifen prüft der Erzeuger zusätzlich die Reichweite der Arme. Der Anbaupunkt der führenden Hand ist fest mit dem Gerät verbunden. Die zweite Hand wird unabhängig über die Gelenke rekonstruiert. Die Winkel sind geometrische Beugungen. Verdrehungen um die Längsachse, einzelne Fingerkuppen, die Stoffoberfläche und Überschneidungen mit der Umgebung brauchen weiterhin eine Sichtprüfung.

## Sichtprüfung

M und F stehen für die Präfixe `mann_` und `frau_`, K für `kind_`. „Bestanden“ bezieht sich auf die Bewegungsprobe vom 24.12.2026. „Offen“ hält die konkrete Schwäche fest. In allen Zeilen wurden Fußkontakt, Gewicht und Übergang am Schleifenende beziehungsweise die Endposen geprüft. Bei Werkzeugen gehören Griff und Kontakt zum Prüfpunkt.

| Clip | Figuren | Einsatz | Befund |
|---|---|---|---|
| `gehen` | M F K | Dorfwege | Bestanden. Ferse setzt zuerst auf, Becken wechselt zur Stützseite, Arme schwingen gegenläufig. Der lange Saum folgt jetzt auch dem hinteren Fuß. |
| `gehen_schulter` | M F | Wald zum Holzlager | Offen. Kurze Schritte, seitliches Gegengewicht und Hand oben am Stamm sind erkennbar. Stamm und Kopfbedeckung liegen bei der Seitenneigung sehr dicht zusammen. Die Schulter federt noch wenig nach. |
| `gehen_arme` | M F | Korbtransport zum Lager | Bestanden mit Korb. Beide Hände bleiben am Rand und der Oberkörper lehnt leicht zurück. Andere Waren brauchen die Prüfung im Spiel. |
| `rennen` | M F K | Eilige Wege | M und K bestanden. Wechsel von Abdruck, Flug und Landung sichtbar. F offen wegen des steifen langen Saums beim hohen Kniehub. |
| `faellen` | M F | Baum im Wald | Offen. Zwei unterschiedlich lange Schwünge mit Rumpfdrehung und Rückstoß. Die Führungshand sitzt beim Treffer sehr nah an der Schlaghand. Die Finger wirken noch wie eine Gruppe. |
| `hacken` | M F | Spaltklotz | Offen. Schneide trifft die Oberseite, Knie und Rücken geben nach. Nach dem Rückprall bleibt die Axt zu lange in ähnlicher Höhe. Die Probe spaltet kein Holz. |
| `saegen` | M F | Sägebock | Bestanden für den Hub. Die rechte Hand führt das Blatt waagerecht, die linke bleibt neben der Schnittstelle am Stamm. Der Stamm ist ein unbewegter Prüfkörper. |
| `haemmern` | M F | Wand am Bau | Offen. Drei ungleich verteilte Schläge und Rückprall. Die Bahn trifft nach der Winkelkorrektur fast gerade. Der freie Arm wirkt noch passiv. |
| `graben` | M F | Beet | Offen. Beide Hände am Spaten, Blatt dringt ein. Beim Herausheben fehlt der Eindruck einer schweren Schaufel Erde. |
| `angeln` | M F | Steg | Offen. Warten und Anziehen unterscheiden sich deutlich. Die linke Hand deutet das Einholen nur an. Schnur, Wasser und Fang fehlen in der Probe. |
| `heben` | M F | Brennholz aufnehmen | M bestanden für das Anheben des gegriffenen Bündels. F offen wegen der Schürzenfalte an den Knien. Die Aufnahme setzt in der Hocke mit geschlossenen Händen ein. |
| `ablegen` | M F | Brennholz absetzen | Offen. Das Bündel erreicht den Boden, die Figur endet noch im Griff. Das Lösen und Aufrichten sind im Übergang zu prüfen. |
| `jaeten` | M F | Gemüsegarten | Offen. Tiefe Hocke und wechselnder Griff sind sichtbar. Die Finger bleiben über dem nackten Boden, Pflanzen fehlen. Der lange Rock knickt in der Hocke kantig ein. |
| `sitzen` | M F K | Bank im Haus | Offen. Sitzhöhe und Fußstellung stimmen mit den Probebänken überein. Die Unterarme schweben zu steif über den Oberschenkeln. |
| `essen` | M F K | Mahlzeit im Haus | Offen. Schüssel links, rechte Hand führt zum Mund. Der Ellenbogen klappt nicht mehr nach oben. Der Kontakt an Lippen und Schüssel ist noch ungenau. |
| `liegen` | M F K | Schlafplatz | Offen. Kopf liegt seitlich, Brustkorb bewegt sich leicht. Arme und Beine wirken zu symmetrisch. |
| `frieren` | M F | Haus ohne Brennstoff | Offen. Arme kreuzen sich, Schultern zittern. Die Hände reiben die Oberarme in einem noch gleichförmigen Takt. |
| `krank` | M F | Weg bei Krankheit | Bestanden. Kurze schleppende Schritte, gesenkter Kopf, einseitiges Absinken und gedämpfter Armschwung. |
| `stehen` | M F K | Warten | Bestanden. Gewichtswechsel, kleine Kopfbewegung und Atmung bei festem Stand. |
| `reden` | M F | Gespräch im Dorf | Offen. Blick und Gesten wechseln. Die Hände bewegen sich noch zu regelmäßig im Wechsel. |
| `spielen` | K M F | Hüpfen im Freien | Offen. Beugen, Absprung und Landung sind lesbar. Beide Arme steigen sehr gleichmäßig. M und F sind zusätzliche Varianten. |

## Grenzen der Probe

Das Muster der Forsthütte bleibt beim Gesichtsausdruck, den Fingern, den Stofffalten und der Oberflächenanmutung deutlich lebendiger. Die Kinder haben eigene Proportionen und zwei Trachten. Der erwachsene Ursprung der Gesichter ist in der Nahaufnahme noch erkennbar. Die Probe misst keine Kollision sämtlicher Dreiecke und keine Bildrate auf dem MacBook Air. Für die Wirkung im Dorf müssen Warenwechsel, Späne, Sägeschnitt, Wandtreffer und Angelzug mit den jeweiligen Spielobjekten geprüft werden.

Die zusätzliche Gehprobe mit Tracht 1 in den Stufen 1 und 2 zeigt in Nahaufnahme eckige Ärmel und Lücken an der Schürze. Besonders die Kinderkapuze und Schuhe der gröbsten Stufe bilden spitze Dreiecke. Diese vereinfachten Vorlagen sind nur für Entfernung gedacht. Die tatsächlichen Umschaltabstände im Spiel sind noch zu prüfen.

## Erweiterung vom 24.12.2026

Für alle 121 Namen liegen Kontaktbögen und Filme mit zusammen 9.502 Einzelbildern vor. ffmpeg konnte alle 121 Filme vollständig decodieren. Ich habe die Kontaktbögen der 41 zusätzlichen Figurenclips und der 31 Tierclips jeweils als zehn Bildpaare gesichtet, kritische Stellungen zusätzlich als Einzelbilder. Die Bögen stammen aus mehreren Durchgängen während der Arbeit. Manche zeigen frühere Farben, einzelne Tierproben die erste zeitliche Abtastung. Das sind Stichproben der Bewegung. Eine lückenlose Kollisionsprüfung, eine Prüfung jedes Filmbildes und eine Abnahme sämtlicher Trachten in allen Stufen stehen aus.

Der getrennte Godot-Import prüft alle 121 Namen und Laufzeiten, die Zugehörigkeit sämtlicher Spuren zum jeweiligen Gestell sowie die Anbaupunkte einschließlich der zweiten Hand. Bei den 15 Waren werden der Ursprung an der Unterseite und höchstens 500 Dreiecke kontrolliert. Alle 42 Figuren- und 24 Tiernetze sind im importierten Projekt verfügbar. Auf der Trachtentafel haben Wache, Räuber und beide Handelsleute unterscheidbare Silhouetten. An der Wache wurde ein durch den Gambeson tretender Oberschenkel beim Ausfallschritt korrigiert. Der Saum legt sich jetzt höher auf das Knie. Der lange Mantel des Händlers ist in tiefer Hocke weiterhin ungeprüft.

| Clip | Figuren | Einsatz und Befund |
|---|---|---|
| `kneten` | M F | Backtisch. Bestanden für den Rollhub. Die Hände führen das Holz parallel zur 85 cm hohen Fläche. Der Teig verformt sich in der Probe nicht. |
| `schmieden` | M F | Schmiede. Bestanden für die Kontakte. Drei Rückschläge, Zange seitlich versetzt. Alle drei Treffer liegen rechnerisch innerhalb von 3 mm an Höhe und Tiefe des Ambosses. Ein Werkstück fehlt. |
| `winken` | M F K | Begrüßung. Offen. Das Armheben ist gut sichtbar. Die Hand folgt dem Unterarm zu starr. |
| `tanzen`, `tanzen_2` | M F K | Fest. Offen. Beide Varianten setzen spiegelbildlich auf. Der Oberkörper wirkt noch steif. Keine Prüfung des ganzen Kreises oder eines Handkontakts im Paar. |
| `reden_2` | M F K | Gespräch. Bestanden als Gegenpart zur ersten Geste. Zeigen mit links und Blickwechsel heben sich vom anderen Rhythmus ab. |
| `stehen_2` | M F K | Warten. Bestanden. Blick und Gewicht wechseln mit zeitlichem Versatz. |
| `schieben` | M F | Karren. Bestanden mit Prüfstangen auf 90 cm. Beide Hände bleiben ruhig, während die Beine vorwärts arbeiten. Keine Lastprobe im Spiel. |
| `fuehren` | M F | Zugtier. Offen. Die rechte Hand bleibt vor dem Körper, die linke schwingt. Die Spannung am Strick ist ohne Tier und Seil nicht beurteilbar. |
| `schoepfen` | M F | Brunnen. Offen. Aufrichten aus der Kniebeuge erkennbar. Der Eimer pendelt beim Heben zu wenig. |
| `huepfen` | K | Spiel. Bestanden. Kniebeuge, sichtbare Flugphase, ungleich angezogene Beine und Abfedern. |
| `fangen` | K | Verfolgungsspiel. Offen. Die Hände greifen vor, der Blick folgt. Die Arme halten lange dieselbe Höhe. |
| `kampf_stehen` | M F | Bereitschaft. Offen. Beide Geräte bleiben am Griff. Die Schildhand bewegt sich kaum. |
| `schlag` | M F | Nahkampf. Offen. Ausfallschritt und Hüftdrehung tragen die Klinge bei 0,55 s nach vorn. Der seitliche Hieb wirkt im Profil eher wie ein Stoß. |
| `schlag_2` | M F | Nahkampf von oben. Bestanden für den Ablauf. Die Klinge geht hoch, beschleunigt zum Treffer und sinkt nach. Kontakt mit einem tatsächlichen Gegenüber bleibt offen. |
| `abwehr` | M F | Deckung. Bestanden für die Einzelpose. Schild vor dem Gesicht, nach 0,55 s knicken die Knie ein und der Arm gibt nach. |
| `getroffen` | M F | Trefferreaktion. Offen. Rückwärtiger Ausgleichsschritt und absinkende Deckung sichtbar. Das Zurücktaumeln endet recht abrupt. |
| `sturz`, `sturz_2` | M F | Niederlage. Offen. Beide Richtungen enden nach 1,1 s in einer ruhenden Bodenlage. Die Hände blieben zuerst in der Luft und folgen jetzt dem fallenden Becken. Arme noch zu symmetrisch, Knie und Schürze teils sehr dicht am Boden. Das Ablegen der Waffen hängt vom Spiel ab. |

## Tiere

An den rekonstruierten Stützpunkten der laufenden Tiere lag der größte Versatz bei 6,86 mm, die Schleifenlücke unter 0,00001. Gemessen wird am Zehen- beziehungsweise Hufgelenk. Die Grenze von 2 cm gilt für die Standphase. Der Test umfasst weder die Felloberfläche noch den Übergang der Hufe zu unebenem Gelände. Für die Krähe vergleicht der Erzeuger zusätzlich sämtliche Gelenke an beiden Übergängen zwischen Sitzen, Start und Flug.

| Tier | Clips | Einsatz und Befund |
|---|---|---|
| Hund | `stehen`, `gehen`, `rennen`, `sitzen`, `bellen`, `liegen` | Hof. Stehen und Gehen bestanden. Beim Bellen sind die zwei Kopfstöße sichtbar. Offen bleiben der knappe Bodenkontakt der Hinterläufe im Liegen, der etwas starre Sitz und der wenig elastische Rücken im Galopp. |
| Katze | `sitzen`, `gehen`, `liegen` | Hof. Gehen bestanden. Offen sind die eng eingezogenen Vorderpfoten im Liegen und die steife Schwanzspitze beim Sitzen. |
| Schaf | `grasen`, `gehen`, `stehen` | Weide. Stehen und Gehen bestanden. Beim gesenkten Kopf bleibt der Hals im Wollkragen schwer lesbar. |
| Ochse | `stehen`, `gehen`, `grasen` | Feld und Zug. Stand und langsame Schritte mit Joch bestanden. Unterer Bügel im Halsfell und der Abstand zum Futter bleiben zu prüfen. |
| Schwein | `stehen`, `gehen`, `wuehlen`, `grasen` | Gehege. Stehen und Gehen bestanden. Wühlen und Fressen unterscheiden sich zu wenig, Erde fehlt. |
| Reh | `stehen`, `gehen`, `aesen`, `aufmerken`, `fliehen` | Waldrand. Gehen, Stand und Aufmerken bestanden. Beim Äsen ist die Schulter stark abgesenkt, beim Fliehen knicken die Hinterläufe sehr weit ein. |
| Huhn | `stehen`, `picken`, `gehen`, `flattern` | Hof. Schnabel nach Korrektur über dem Boden, Schritte lesbar. Offen wegen kantiger Federn und gleichmäßiger Flügelschläge. |
| Krähe | `sitzen`, `auffliegen`, `fliegen` | First und Feld. Anschluss der Posen bestanden. Offen wegen der wenig angelegten Zehen im Flug und der sichtbar vereinfachten Flügelform. |

## Dritte Runde · Kampf, Hände und Dorfleben

Die folgenden Zeilen ersetzen frühere Befunde zu den gleichen Namen. Beide Hiebe, beide Reaktionen, der Schild und die Stürze sind neu abgestimmt. Die Nahprobe zeigt Wache und Räuber im Abstand von 1,35 m von schräg vorn und von der Seite. Vier Bögen zeigen die Wache und den Räuber, vier weitere zwei Frauen. Die Namen beginnen mit `mann_schlag_mit_`, `mann_schlag_2_mit_` oder dem entsprechenden Namen mit `frau_`. Beide Spieler beginnen bei null. Die Probe setzt das Kontaktbild genau auf 0,55 s.

### Kontakt zwischen zwei Figuren

`pruefen.py` rekonstruiert aus den GLB-Spuren die Schwertspitze und die Oberfläche des bewegten Gegenübers. Ein Strahl entlang der Klinge trifft das erste Dreieck der bekleideten Figur bei `getroffen`. Beide Trefferreaktionen haben bei 0,55 s dieselbe Pose. Bei `abwehr` prüft derselbe Strahl das gedrehte Schildnetz einschließlich der Beschläge. Nach der Korrektur der Schildneigung treffen beide Hiebe die Querleiste. Positive Werte bedeuten Restabstand, negative ein Eindringen.

| Paar und Hieb | Rumpf | Schild |
|---|---:|---:|
| Wache gegen Räuber, `schlag` | +0,12 mm | −0,01 mm |
| Wache gegen Räuber, `schlag_2` | −1,15 mm | −0,01 mm |
| Frau gegen Frau, `schlag` | +1,07 mm | +0,06 mm |
| Frau gegen Frau, `schlag_2` | −1,42 mm | +0,07 mm |
| Grenze für den Betrag | 5 mm | 5 mm |

Die Prüfung gilt für den Trefferzeitpunkt, gleich große Gestelle und Stufe 0. Die Klinge kann im Nachschwung hinter die Schildfläche geraten. Eine dynamische Kollision oder ein Abgleiten am Schild fehlt. Verschiedene Startzeiten, Ganghöhen oder Abspielgeschwindigkeiten ändern den Kontakt.

| Clip | Figuren | Einsatz und Sichtbefund |
|---|---|---|
| `kampf_stehen` | M F | Wache. Deckung und Atembewegung sichtbar. Offen bleibt die geringe Bewegung am linken Handgelenk. |
| `schlag` | M F | Nahkampf. Ausholen über der Schulter, belastetes hinteres Bein, Hüftdrehung, Ausfall und schneller Schräghieb sind im Profil erkennbar. Kontaktprobe bestanden. |
| `schlag_2` | M F | Nahkampf. Die Hand geht tief und zur Seite, die Klinge zieht quer vor dem Körper durch. Kontaktprobe bestanden. |
| `abwehr` | M F | Schildkampf. Rückschritt vor dem Kontakt, Arm gibt nach, Knie federn und Deckung kehrt zurück. Kontaktprobe bestanden. |
| `getroffen`, `getroffen_2` | M F | Treffer. Bei beiden öffnet sich die Deckung vor dem Schlag. Der zweite Clip hat einen zusätzlichen seitlichen Ausgleichsschritt. Als Reaktion bestanden. |
| `stoss` | M F | Spieß. Zweiter Griff hält, Körper und Schritt gehen mit der Spitze vor. Offen bleibt die Wirkung an einem Gegner in Spießreichweite. |
| `schuss` | M F | Bogenschützen. Anheben, Auszug bis zur Wange, Halten und Lösen bei 1,51 s lesbar. Die Probe führt Sehne und Pfeil. Die Wurfarme biegen sich nicht und der Flug im Spiel bleibt offen. |
| `sturz`, `sturz_2` | M F | Niederlage. Knie knicken ein, Rumpf dreht, Bodenlage federt nach und bleibt ruhig. Beim Vorwärtssturz gehen die Knie zuerst zum Boden, rückwärts sinkt das Gesäß zuerst. Rocksaum am Boden und der recht breite Armabstand bleiben offen. |
| `stehen`, `stehen_2` | M F K | Ruhe. Die Arme hängen seitlich, die Hände sind locker eingerollt. Bestanden für die Silhouette. Einzelne Finger bewegen sich weiterhin gemeinsam. |
| `gehen`, `rennen` | M F K | Wege. Lockerer Pendelarm beim Gehen und enger gekrümmte Hände beim Rennen. Schritt und Griffhaltung bestanden. Der Kindersaum hebt sich im Laufschritt stark. |
| `schoepfen` | M F | Brunnen. Eimer am Bügel, Knie geben nach und der Eimer pendelt beim Aufrichten. Offen bleiben der Zug an einem Seil und die Wasseroberfläche. |
| `trinken` | M F K | Tisch und Schenke. Zwei kleine Kippbewegungen mit Kopf und Krug. Offen bleibt der große Becher vor dem Kindergesicht. |
| `saeen` | M F | Feld. Die Hand holt aus dem Saattuch und streut im Bogen. Der Beutel wirkt noch steif, fliegende Körner fehlen. |
| `sicheln` | M F | Ernte. Hand greift vor, Rumpf dreht und Sichel zieht quer. Offen bleibt das tatsächlich abgeschnittene Korn. |
| `fegen` | M F | Hof. Zwei gegenläufige Kehrbewegungen, beide Hände am Stiel. Linker Ellenbogen nach außen korrigiert. Borsten federn noch nicht. |
| `trauern` | M F K | Trauer. Kopf und Schultern sinken, beide Hände liegen zusammen. Offen bleibt die grobe Fingerstellung der gefalteten Hände. |
| `jubeln` | M F K | Fest. Doppelte Aufwärtsbewegung aus den Knien. Offen bleibt die sehr ähnliche Höhe der Hände. |
| `klopfen` | M F K | Haustür. Drei ungleich verteilte Bewegungen zur Messwand mit sichtbarem Rückzug. Ablauf bestanden. |
| `rufen` | M F K | Fäller und Markt. Beide Hände am Mund, Kopf hebt sich beim Ruf. Lesbar, die Lippen bleiben unbewegt. |
| `kaufen` | M F K | Markt. Reichen und Zurücknehmen der Münze lesbar. Die Übergabe an eine zweite Figur fehlt. |

### Überblendungen im Godot-Spieler

`importtest.sh` lädt die neu importierten PackedScenes. `schau/blende.gd` verwendet den AnimationPlayer, 0,28 s Überblendzeit, 60 Hz und das Signal des Skelettmodifikators. Die Tests versetzen die Figur um die im Zielclip zurückgelegte Strecke. Vorher glitten bei großen Posewechseln beide Füße gleichzeitig. Jetzt führt `boden.gd` die Beine nacheinander an ihre Ziele. Bei kurzen Wegen verringert sich die Schritthöhe.

- Gehen in beide Richtungen mit `stehen`, `stehen_2`, `faellen`, `hacken`, `saegen`, `haemmern`, `schmieden`, `graben`, `angeln`, `heben`, `ablegen`, `jaeten`, `kneten`, `schoepfen`, `saeen`, `sicheln` und `fegen`. Kinder nur für die zwei Ruhehaltungen. Zwölf Startphasen bei 0,8-, 1- und 1,2-facher Geschwindigkeit.
- `kampf_stehen` in beide Richtungen mit beiden Hieben, `abwehr` und beiden Trefferreaktionen. Von beiden Trefferreaktionen in beide Stürze. Normaltempo, Start bei 31 % der Bereitschaft und 98 % der jeweiligen Einzelaktion.
- 2.620 Übergänge mit 46.268 Messpunkten. Größte horizontale Abweichung des stützenden Fußgelenks **8,68 mm** bei `mann_kampf_stehen` zu `mann_schlag`. Grenze 20 mm. Den angehobenen Fuß misst der Test erst nach dem Stützwechsel.
- Kleinster Abstand der Armachse zum Prüfkörper **4,03 mm** bei `frau_graben` zu `frau_gehen`. Untergrenze null. Je Arm neun Proben von der Oberarmmitte zum Handgelenk gegen eine Kapsel zwischen Becken und Schultermitte mit 145 mm Radius, skaliert auf das Gestell. Beim Wechsel zum Fegen lag der Oberarm vor der Korrektur um 0,46 mm im Prüfkörper.
- Zusätzlich sechs Bildfolgen mit je 19 Bildern. Gehen und Stehen in beiden Richtungen, Gehen zum Fegen, Graben zum Gehen, Bereitschaft zum Schräghieb und Taumeln zum Vorwärtssturz. Beim Fegen erscheint der Besen bereits vor dem zweiten Griff und streift im Übergang den Rock. Die Spielszene kann das Gerät erst gegen Ende der Überblendung einblenden.

Die Messung erfasst weder die komplette Oberfläche von Kleidung, Händen und Geräten noch Drehungen auf unebenem Gelände oder einen weiteren Clipwechsel während der Überblendung. Die Armprobe prüft das Durchqueren des Rumpfkerns. Sie ist kein Nachweis kollisionsfreier Ärmel.
