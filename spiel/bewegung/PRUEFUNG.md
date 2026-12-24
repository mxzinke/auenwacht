# Bewegungsprobe vom 24.12.2026

Geprüft mit Godot 4.8, Vulkan Forward+, Intel HD Graphics P530 und Xvfb. Die [Anleitung](README.md) beschreibt den Aufruf. Unter `schau/ausgabe/` liegen je Name der Kontaktbogen, das MP4 und ein Ordner mit Einzelbildern. Links sieht man die Figur von vorn, rechts von der Seite. Das Bild beim Fällen ist etwas gedreht, damit der Baum die Hände freigibt.

Die erste Runde umfasste 49 Clips mit 4.093 Einzelbildern und je zwei Ansichten. Die Erweiterung um 41 Figurenclips und 31 Tierclips ist unten dokumentiert. Ich habe die Bewegungen als Bildstreifen und die Filme über daraus decodierte Bildfolgen gesichtet. Kritische Phasen habe ich in den großen Einzelbildern geprüft. Die Übersichtsstreifen sind verkleinert. Die Hauptprobe verwendet Tracht 0 und Detailstufe 0. Die anderen Trachten und Detailstufen sind nur stichprobenartig geprüft. Die Einsatzorte in der Tabelle bezeichnen die vorgesehene Verwendung. Die Prüfung umfasst die separate Szene. Die Einbindung und Übergänge im laufenden Dorf bleiben offen.

## Messungen

`bauen.sh` prüft die vorbereitete GLB vor dem Ersetzen der Zieldatei. Aus den lokalen Spuren berechnet das Werkzeug mit linearer Interpolation und Quaternion-Slerp rund 120 Weltposen je Sekunde. Alle 90 Figurenclips bestehen diese Prüfung.

| Messung | Größter Wert | Grenze |
|---|---:|---:|
| Standfuß mit zurückgerechneter Wegstrecke | 5,54 mm | 20 mm |
| Griffpunkt zu Stielachse, zweitem Tragegriff oder Stützpunkt | 9,02 mm | 20 mm |
| Schleifenlücke bei Position und Drehmatrix | unter 0,00001 | 0,00001 |
| Kniebeugung | 139,04° | 150° |
| Ellenbogenbeugung | 148,40° | 150° |
| Abknicken Hand gegenüber Unterarm | 75,74° | 80° |
| Drehung eines Knochens je Prüfschritt | 11,64° | 25° |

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
