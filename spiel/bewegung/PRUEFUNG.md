# Bewegungsprobe vom 24.12.2026

Geprüft mit Godot 4.8, Vulkan Forward+, Intel HD Graphics P530 und Xvfb. Die [Anleitung](README.md) beschreibt den Aufruf. Unter `schau/ausgabe/` liegen je Name der Kontaktbogen, das MP4 und ein Ordner mit Einzelbildern. Links sieht man die Figur von vorn, rechts von der Seite. Das Bild beim Fällen ist etwas gedreht, damit der Baum die Hände freigibt.

49 Clips, 49 Kontaktbögen, 49 vollständig decodierte MP4-Dateien, zusammen 4.093 Einzelbilder mit je zwei Ansichten. Ich habe die Bewegungen als Bildstreifen und die Filme über daraus decodierte Bildfolgen gesichtet. Kritische Phasen habe ich in den großen Einzelbildern geprüft. Die Übersichtsstreifen sind verkleinert. Die Hauptprobe verwendet Tracht 0 und Detailstufe 0. Die anderen Trachten und Detailstufen sind nur stichprobenartig geprüft. Die Einsatzorte in der Tabelle bezeichnen die vorgesehene Verwendung. Die Prüfung umfasst die separate Szene. Die Einbindung und Übergänge im laufenden Dorf bleiben offen.

## Messungen

`bauen.sh` prüft die vorbereitete GLB vor dem Ersetzen der Zieldatei. Aus den lokalen Spuren berechnet das Werkzeug mit linearer Interpolation und Quaternion-Slerp rund 120 Weltposen je Sekunde. Alle 49 Clips bestehen diese Prüfung.

| Messung | Größter Wert | Grenze |
|---|---:|---:|
| Standfuß mit zurückgerechneter Wegstrecke | 5,54 mm | 20 mm |
| Griffpunkt zu Stielachse, zweitem Tragegriff oder Stützpunkt | 9,02 mm | 20 mm |
| Schleifenlücke bei Position und Drehmatrix | unter 0,00001 | 0,00001 |
| Kniebeugung | 139,04° | 150° |
| Ellenbogenbeugung | 132,51° | 150° |
| Abknicken Hand gegenüber Unterarm | 67,33° | 80° |
| Drehung eines Knochens je Prüfschritt | 9,51° | 25° |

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
