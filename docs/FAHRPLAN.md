# Fahrplan zur ersten spielbaren Version

**Stand: 24.12.2026.** Was mit „Vorschlag“ markiert ist, wartet noch auf ein Ja (siehe unten). Waren, Gebäude, Markt und Zufriedenheit stehen im [Spielkonzept](SPIELKONZEPT.md), Maus und Baumenü unter [Bedienung](BEDIENUNG.md).

Auenwacht 0.6 läuft und kann viel, macht aber noch keinen Spaß: Es ruckelt auf dem MacBook Air, die Zeit rast, die Bedienung ist uneinheitlich, die Oberfläche hat keinen Charme und die Leute bewegen sich hölzern. Deshalb geht es ab jetzt in die Tiefe statt in die Breite.

## Regeln

1. Eine Etappe nach der anderen. Die nächste beginnt erst, wenn alle Punkte der vorigen erfüllt sind.
2. Jede Etappe endet mit einer Fassung, die der Auftraggeber auf seinem MacBook Air spielt. Erst sein Ja schließt sie ab.
3. Zahlen werden auf dem MacBook Air gemessen (M2 von 2022, 16 GB, 2560 × 1664 Punkte, kein Lüfter), nicht auf dem Entwicklungsrechner.
4. Neue Ideen kommen in die Liste „Später“ und nicht in die laufende Etappe.

### Was in jeder Etappe gilt

Diese Punkte prüft jede Etappe für alles, was in ihr neu dazukommt. Fehlt einer, ist die Etappe nicht fertig.

- [ ] **Bewegungen:** Jede verwendete Bewegung wurde einzeln aus der Nähe geprüft, als Film und Bild für Bild: Gewicht, Griff, Füße, Werkzeug, Wirkung, Übergang. Vorbild ist, wie Menschen und Tiere es wirklich tun. Eine Liste im Repo nennt jede Bewegung, wo sie vorkommt und wann sie bestanden hat. Was dort fehlt, kommt nicht ins Spiel
- [ ] **Look:** leicht gezeichnet wie in Siedler, mit Charme, aber viel höher aufgelöst. Kein Hyperrealismus, kein Plastik. Geprüft wird jede neue Sache neben denselben drei Musterbildern
- [ ] **Farben, Licht, Teilchen:** Rauch, Funken, Staub, Laub, Regen und Licht sehen aus der Nähe und von weitem so gut aus wie in den besten Aufbauspielen auf Steam. Verglichen wird Bild neben Bild
- [ ] **Grafikchip:** Das Spiel nutzt Metal auf dem Mac und Vulkan unter Linux direkt. Was der Chip besser kann (viele gleiche Dinge zeichnen, Aussortieren, Teilchen, Verformen der Figuren), macht der Chip
- [ ] **Prozessor:** Spielregeln und Vorbereitung des Bildes brauchen zusammen höchstens 6 ms je Bild und verteilen sich auf mehrere Kerne. In Pause und Menü sinkt die Last deutlich

### Wie parallel gearbeitet wird

Innerhalb einer Etappe laufen die Teile nebeneinander. Damit sich niemand in die Quere kommt, hat jeder Bereich eigene Dateien und eine eigene Prüfung:

| Bereich | Eigene Dateien | Prüft sich selbst mit |
|---|---|---|
| Regeln | Rust ohne Bild | Rechenlauf über Jahre |
| Bewegungen | ein Ordner je Beruf und Tier | Film und Bildfolge einer Bewegung |
| Häuser und Anbauten | eine Datei je Gebäude | Bild aus vier Richtungen, Tag und Nacht |
| Texturen und Materialien | eine Datei je Material | Bild auf einer Musterwand. Entwürfe kann auch Astra liefern |
| Oberfläche | ein Ordner je Tafel | Bild und Klickprüfung |
| Klang | eine Liste mit Ort und Lautstärke | Anhören ohne Spiel |

Was zwei Bereiche verbindet (Namen der Waren, Berufe, Gebäude und Bewegungen), steht in einer gemeinsamen Datei. Sie wird zu Beginn jeder Etappe festgelegt, erst danach fangen die Bereiche an.

## Was für ein Spiel es wird

Ihr baut ein Dorf unter einer Burg auf und seht ihm beim Leben zu. **Das Aufbauen steht in der Mitte:** Waren hängen voneinander ab, Bewohner haben Bedürfnisse, und nur wer zufrieden ist, bleibt, arbeitet gut und holt andere nach. Alle satt und zufrieden zu machen und trotzdem zu wachsen, ist die eigentliche Aufgabe.

- **Waren wie in den alten Siedler-Spielen:** Jede Ware ist zu sehen. Der Stamm liegt im Wald, dann auf der Schulter, dann im Lager. Wege, Entfernungen und Träger entscheiden, ob es läuft.
- **Zusammenhänge, die man nachvollziehen kann:** Fehlt Holz, wird es im Winter kalt. Ist die Mühle weit weg, steht der Bäcker. Jeder Mangel hat eine sichtbare Ursache im Dorf.
- **Markt und Händler:** An Markttagen kommen Händler mit eigenen Waren und eigenen Preisen. Was das Tal nicht hergibt, muss man tauschen, und was man übrig hat, wird etwas wert.
- **Kampf ist Nebensache mit Grund:** Er kommt vor, wenn man mehr Land haben will oder sich gegen Diebe und Räuber wehren muss.
- **Wenige Leute, die man kennt:** rund 100 bis 150 Bewohner mit Haus, Beruf und Tagesablauf statt namenloser Mengen.

## Etappe 0: Technik entscheiden

Dieselbe Probeszene zweimal, einmal mit Bevy (ganz in Rust) und einmal mit Godot, dessen Spielregeln in Rust laufen: 40 Häuser, 150 bewegte Leute, 2000 Bäume, Wasser, Schatten, Tag und Nacht. Beide laufen auf dem MacBook Air und schreiben einen Messbericht.

- [ ] Der Bericht nennt, was das heutige Ruckeln auf dem MacBook Air verursacht (Grafikchip, Prozessor oder Hitze)
- [ ] Mindestens eine Probe hält 60 Bilder je Sekunde in voller Schärfe des Bildschirms, 99 von 100 Bildern unter 20 ms
- [ ] Nach 20 Minuten Dauerlauf sinkt die Bildrate um höchstens 10 % (das Air hat keinen Lüfter)
- [ ] Neben einem Bild aus 0.6 sieht die Probe mindestens gleich gut aus
- [ ] Beide laufen auch unter Linux
- [ ] Wahl und Gründe stehen in `docs/ARCHITEKTUR.md`

Schafft es keine der beiden, wird die Szene verkleinert oder der Plan geändert, bevor weitergebaut wird.

## Etappe 1: Schnelle Werkstatt

- [ ] Eine Änderung am Code ist in höchstens 10 Sekunden im laufenden Spiel zu sehen, eine an Werten, Texten oder Materialien in höchstens 2
- [ ] Ein Befehl liefert in höchstens 10 Sekunden ein Bild einer beliebigen Stelle, zu beliebiger Tageszeit
- [ ] Ein Befehl zeigt eine einzelne Bewegung als Film und als Bildfolge, ohne das ganze Spiel zu laden
- [ ] Die schnellen Prüfungen dauern höchstens eine Minute, die vollständigen höchstens zehn
- [ ] Eine Prüfung schlägt Alarm, wenn ein Bild mehr als 10 % langsamer wird
- [ ] Ein Befehl baut die Fassungen für Mac und Linux
- [ ] Die alte Fassung aus HTML ist aus dem Repo entfernt, ihre Formen und Bilder sind vorher übernommen. Im Stand `v0.6.0` bleibt sie auffindbar
- [ ] Die Bereiche aus „Wie parallel gearbeitet wird“ sind angelegt, und drei Änderungen aus drei Bereichen lassen sich gleichzeitig bauen und prüfen

## Etappe 2: Land, Zeit und Maus

- [ ] Alles lässt sich nur mit der Maus spielen. Die Tastatur braucht man nur für Namen
- [ ] Linksklick wählt und bestätigt, Rechtsklick befiehlt oder bricht ab. Das gilt überall
- [ ] Bildschirmrand oder Ziehen verschiebt, das Rad zoomt auf den Mauszeiger, rechts ziehen dreht
- [ ] Nichts verlangt eine mittlere Maustaste, und alles geht auch mit dem Trackpad des MacBook Air
- [ ] Jeder Klick wirkt im nächsten Bild: unter 20 ms vom Eintreffen des Klicks bis zum fertigen Bild, in 99 von 100 Fällen
- [ ] Klick auf freien Boden, Wald, Fels oder Weg bietet nur an, was dort passt
- [ ] Ein Neuling verschiebt, dreht, wählt und baut in fünf Minuten ohne Erklärung von außen
- [ ] Morgen, Mittag, Abend und Nacht sind auf einem Bild sofort zu unterscheiden, und nachts bleibt alles lesbar
- [ ] Kalender und Sonne gehen gleich. Ein Tag dauert 18 Minuten, davon je nach Jahreszeit 6 bis 10 Minuten Nacht. Eine Jahreszeit hat vier Tage, ein Jahr knapp fünf Stunden (heute: ein Kalendertag 2,6 Sekunden, ein Jahr 16 Minuten)
- [ ] Pause und zwei schnellere Stufen (doppelt, vierfach), umschaltbar mit einem Klick
- [ ] Vorschlag: Ein Klick auf den Mond lässt die Nacht in höchstens 50 Sekunden vergehen

## Etappe 3: Ein Hof, der lebt

Ein kleiner Ausschnitt in der Qualität, die später das ganze Spiel hat: Bauer, Holzfäller, Trägerin, Kind, Ochse, Hühner, Hund, ein Bauernhof, ein Forsthaus, zwei Wohnhäuser.

- [ ] Jeder Bewohner hat einen ganzen Tag: aufstehen, Weg, Arbeit, Essen, Schwatz, Heimweg, Schlaf
- [ ] Holz und Korn sind von der Quelle bis ins Lager durchgehend zu sehen
- [ ] Jede Arbeit hat Anfang, Schwung, Wirkung und Ende. Der Baum fällt dort, wo die Axt trifft
- [ ] Füße rutschen beim Gehen höchstens 2 cm, Hände liegen am Griff, niemand läuft durch Leute, Tiere oder Dinge
- [ ] Übergänge zwischen Bewegungen springen nicht
- [ ] Alle Bewegungen sind selbst gemacht oder aus freien Quellen, die offen im Repo liegen dürfen
- [ ] Tiere haben Gründe: Hunger, Ruhe, Scheu, Neugier. Das Huhn weicht aus, der Hund läuft mit
- [ ] Zehn Minuten Zusehen aus 6 bis 10 m Abstand, ohne dass etwas unsinnig wirkt
- [ ] Der Auftraggeber sagt: So soll das ganze Spiel aussehen

## Etappe 4: Oberfläche mit Charme

- [ ] Drei gemalte Entwürfe liegen vor, einer ist ausgewählt, bevor programmiert wird
- [ ] Vorschlag: Bauen läuft über eine Leiste am unteren Rand mit gemalten Gebäuden
- [ ] Jeder häufige Befehl ist in höchstens zwei Klicks erreichbar
- [ ] Bei jedem Gebäude sieht man ohne Text, ob es arbeitet, wartet oder was ihm fehlt
- [ ] Schrift und Knöpfe sind auf 13 Zoll ohne Vorbeugen lesbar

## Etappe 5: Das Dorf wirtschaftet

Vorschlag: 28 Bauten in der ersten Version, 12 Grundhäuser und 16 Anbauten, im fertigen Spiel 47. In dieser Etappe entstehen die Stufen 1 bis 3 aus dem [Spielkonzept](SPIELKONZEPT.md#gebäude), nacheinander und jeweils spielbar. Marktplatz, Weide und Gästekammer folgen in Etappe 6, Wachturm und Eisenmine in Etappe 7.

- [ ] Alle Betriebe haben die Qualität aus Etappe 3
- [ ] Jede Ware verlangt etwas anderes vom Spieler: Haltbarkeit, Platz, Last oder Jahreszeit. Man erkennt sie ohne Text
- [ ] Hände sind knapp: Ein neuer Betrieb lässt sichtbar woanders jemanden fehlen. Umbesetzen geht in zwei Klicks
- [ ] Ein Betrieb in 150 m Entfernung stockt sichtbar, ein Karren behebt es
- [ ] Ein Krämer am Burgtor tauscht zu festen Preisen, damit Eisen und Salz schon vor dem Markt ins Dorf kommen
- [ ] Abends wollen bis zu drei Bewohner etwas am Burgtor, und das Versprechen wird zur Aufgabe des nächsten Tages
- [ ] In zwei Stunden Spiel vergehen nie mehr als drei Minuten ohne sinnvolle Entscheidung
- [ ] Vorschlag: Ziel ist das Stadtrecht mit 120 Leuten, drei Vierteln froher Haushalte und einem Winter ohne Mangel, erreichbar in drei bis vier Spieljahren
- [ ] Jeder Haushalt braucht Essen, Wärme, Werkzeug und Geselligkeit. Was fehlt, sieht man am Haus und an den Leuten
- [ ] Zufriedenheit wirkt nachvollziehbar: Zuzug, Arbeitslust, Wegzug. Ein Klick auf den Bewohner nennt die Gründe
- [ ] Mit dem Wachsen kommen neue Wünsche, nicht nur mehr vom selben
- [ ] Jeder Engpass ist im Dorf zu sehen, bevor er in einer Zahl steht
- [ ] Es gibt mindestens drei sinnvolle Wege, ein Dorf aufzubauen
- [ ] Ein Rechenlauf ohne Bild spielt zehn Dorfjahre in höchstens einer Minute durch und zeigt, ob die Wirtschaft im Gleichgewicht ist
- [ ] 150 Bewohner halten auf dem MacBook Air 60 Bilder je Sekunde
- [ ] Ein leeres Lager zu Winterbeginn ist kein Ende: Im Rechenlauf erholt sich das Dorf binnen eines Jahres
- [ ] Ein ganzes Spieljahr mit Winter ohne Absturz und ohne steckengebliebene Leute, Speichern und Laden inbegriffen

## Etappe 6: Markt und Händler

- [ ] Alle vier Tage ist Wochenmarkt. Stände werden aufgebaut, Bewohner kaufen ein, abends ist der Platz leer
- [ ] Auf dem Markt verkaufen auch die eigenen Leute: Höfe und Werkstätten bringen, was sie übrig haben
- [ ] Der Herbstmarkt ist ein großer Jahrmarkt mit allen Händlern und einem Fest
- [ ] Mindestens drei fahrende Händler mit eigener Ware, eigenen Vorlieben und eigenem Humor
- [ ] Preise folgen aus Vorrat, Jahreszeit und Entfernung. Man versteht ohne Tabelle, warum etwas teuer ist
- [ ] Mindestens zwei Waren gibt es nur durch Handel, zum Beispiel Salz und Tuch, und beide verändern das Dorf
- [ ] Ein Dorf, das vom Handel lebt, ist genauso spielbar wie eines, das alles selbst macht

## Etappe 7: Mehr Land und seine Gefahren

- [ ] Neues Land bringt, was vorher fehlte: Wald, Erz, guten Boden oder eine Handelsstraße
- [ ] Um Land kann man handeln, es besiedeln oder darum kämpfen
- [ ] Diebe und Räuber kommen aus Gründen, die man sieht: volle Lager, dunkle Wege, keine Wache
- [ ] Mauer, Tor und Turm sind mit der Maus schnell gezogen und schließen immer sauber
- [ ] Die begonnene Arbeit an den Truppen aus 0.6 (Waffen in der Hand, Kampfpaare, Treffer, Stürze) ist übernommen und nach den Regeln oben neu geprüft
- [ ] Schwert und Schild, Spieß und Bogen kämpfen als echte Paare: Schlag, Abwehr, Treffer, Sturz
- [ ] Treffer sitzen im Bild genau dann, wenn die Regeln Schaden zählen
- [ ] Blut und Tote gehören dazu und lassen sich abschalten
- [ ] Ein Gefallener fehlt dem Dorf: Fällt der Bäcker, bleibt der Ofen kalt
- [ ] Ein Überfall legt höchstens drei Betriebe lahm. Im Spiel kämpfen 8 bis 12 Wachen, 30 gegen 30 ist nur die Belastungsprobe und hält auf dem MacBook Air 60 Bilder je Sekunde

## Etappe 8: Die erste Stunde

- [ ] Vom Start bis zum ersten Markttag führt ein roter Faden, ohne Textwände
- [ ] Der erste Tausch mit dem Krämer passiert vor Minute 35
- [ ] Ein Neuling ohne Vorwissen bringt das Dorf bis zur ersten Ernte
- [ ] Alle Gespräche sind als Text da. Vertont sind höchstens der Vogt und ein paar wichtige Stellen
- [ ] Der Auftraggeber und zwei weitere Leute spielen eine Stunde und wollen danach weiterspielen
- [ ] Kein bekannter Fehler, der das Spielen stört
- [ ] Laden dauert auf dem MacBook Air höchstens fünf Sekunden

**Sind alle Punkte abgehakt, ist das die erste spielbare Version.**

## Was bleibt, was geht

- **Bleibt:** Regeln in Rust (werden vereinfacht), Musik, Geräusche, Bildnisse, Wendelin, Texte. Häuser und Figuren aus 0.6 dienen als Vorlage und werden übernommen, wo sie gut genug sind.
- **Geht:** Browser, iPad, die eigene Grafikmaschine, die Oberfläche aus HTML. 0.6 bekommt nichts Neues mehr und verschwindet mit Etappe 1 aus dem Repo.

## Später

Zweikampf im Netz, große Belagerungen, Nachbarn mit eigener Burg, weitere Länder, Landtag und Siegel, Linde und Zünfte, Fehden mit mehreren Häusern, Kirche und Pilger, Büchsen und Pulver, Wetter mit Folgen, Stimmen der Bewohner, Trailer, Steam.

## Entschieden

- **Richtung** (23.12.2026): Aufbauen in der Mitte, Zusammenhänge wie in den alten Siedler-Spielen, Kampf als Nebensache, neu dazu Märkte und Händler
- **Technik** (23.12.2026): nur Mac und Linux, Rust, fertige Engine. Welche, entscheiden die Probeszenen
- **Bewegungen** (23.12.2026): nur freie oder selbst gemachte
- **Zeit** (23.12.2026): ein Tag 18 Minuten, davon 6 bis 10 Minuten Nacht
- **Zielgerät** (23.12.2026): MacBook Air M2 von 2022 mit 16 GB
- **Look** (24.12.2026): leicht gezeichnet wie Siedler, hoch aufgelöst, mit Charme, nicht hyperrealistisch
- **Truppen** (24.12.2026): Die begonnene Arbeit an Waffen und Kampf wird übernommen
- **Klicks** (24.12.2026): Wirkung unter 20 ms
- **Markttag** (24.12.2026): alle vier Tage
- **Alte Fassung aus HTML** (24.12.2026): kommt weg
- **Gebäude** (24.12.2026): mehr als zwölf, nach und nach freigeschaltet

## Offene Entscheidungen

- [ ] Zahl der Gebäude: 28 in der ersten Version, 47 im fertigen Spiel?
- [ ] Ziel der ersten Version: Stadtrecht mit 120 Leuten?
- [ ] Eisenmine erst auf neuem Land, vorher kommt Eisen nur vom Händler?
- [ ] Nachtsprung mit einem Klick auf den Mond?
