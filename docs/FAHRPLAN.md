# Fahrplan zur ersten spielbaren Version

**Stand: 24.12.2026.** Was mit „Vorschlag“ markiert ist, wartet noch auf ein Ja (siehe unten). Waren, Gebäude, Markt und Zufriedenheit stehen im [Spielkonzept](SPIELKONZEPT.md), Maus und Baumenü unter [Bedienung](BEDIENUNG.md).

Auenwacht 0.6 läuft und kann viel, macht aber noch keinen Spaß: Es ruckelt auf dem MacBook Air, die Zeit rast, die Bedienung ist uneinheitlich, die Oberfläche hat keinen Charme und die Leute bewegen sich hölzern. Deshalb geht es ab jetzt in die Tiefe statt in die Breite.

## Regeln

1. **Erst das Spiel, dann der Glanz.** Regeln und Bedienung entstehen mit Platzhaltern. Tempo der Grafik, Häuser, Figuren und Bewegungen werden daneben fertig und einzeln ausgetauscht.
2. Jede Etappe endet mit einer Fassung, die der Auftraggeber auf seinem MacBook Air spielt. Erst sein Ja schließt sie ab.
3. Zahlen werden auf dem MacBook Air gemessen (M2 von 2022, 16 GB, 2560 × 1664 Punkte, kein Lüfter), nicht auf dem Entwicklungsrechner.
4. Neue Ideen kommen in die Liste „Später“ und nicht in die laufende Etappe.

### Was in jeder Etappe gilt

Diese Punkte prüft jede Etappe für alles, was in ihr neu dazukommt. Fehlt einer, ist die Etappe nicht fertig.

- [x] **Bewegungen:** Jede verwendete Bewegung wurde einzeln aus der Nähe geprüft, als Film und Bild für Bild: Gewicht, Griff, Füße, Werkzeug, Wirkung, Übergang. Vorbild ist, wie Menschen und Tiere es wirklich tun. Eine Liste im Repo nennt jede Bewegung, wo sie vorkommt und wann sie bestanden hat. Was dort fehlt, kommt nicht ins Spiel. Belegt: [Prüfliste](../spiel/bewegung/PRUEFUNG.md) mit allen 125 Bewegungen der Leute und 36 der Tiere, der Bau bricht ab, wenn eine fehlt
- [x] **Nichts wird gezaubert:** Jede Ware liegt immer an genau einem Ort, und jeder Transport ist eine Person oder ein Tier mit sichtbarem Weg und passender Zeit. Häuser wachsen nur aus dem, was angekommen ist. Eine Prüfung zählt mit: Keine Ware springt, keine entsteht oder verschwindet ohne Arbeit. Belegt: Proben `keine_ware_springt` (drei Täler, zehn Tage) und `keine_ware_springt_in_der_stadt` (acht Täler, je 26 Tage)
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

Ein Haken heißt: am laufenden Spiel oder mit einem Rechenlauf geprüft, von jemandem, der es nicht gebaut hat. Was nur der Auftraggeber beurteilen oder auf dem MacBook messen kann, bleibt offen, bis er es gesagt hat.

## Was für ein Spiel es wird

Ihr baut ein Dorf unter einer Burg auf und seht ihm beim Leben zu. **Das Aufbauen steht in der Mitte:** Waren hängen voneinander ab, Bewohner haben Bedürfnisse, und nur wer zufrieden ist, bleibt, arbeitet gut und holt andere nach. Alle satt und zufrieden zu machen und trotzdem zu wachsen, ist die eigentliche Aufgabe.

- **Waren wie in den alten Siedler-Spielen:** Jede Ware ist zu sehen. Der Stamm liegt im Wald, dann auf der Schulter, dann im Lager. Wege, Entfernungen und Träger entscheiden, ob es läuft.
- **Zusammenhänge, die man nachvollziehen kann:** Fehlt Holz, wird es im Winter kalt. Ist die Mühle weit weg, steht der Bäcker. Jeder Mangel hat eine sichtbare Ursache im Dorf.
- **Markt und Händler:** An Markttagen kommen Händler mit eigenen Waren und eigenen Preisen. Was das Tal nicht hergibt, muss man tauschen, und was man übrig hat, wird etwas wert.
- **Kampf ist Nebensache mit Grund:** Er kommt vor, wenn man mehr Land haben will oder sich gegen Diebe und Räuber wehren muss.
- **Wenige Leute, die man kennt:** rund 100 bis 150 Bewohner mit Haus, Beruf und Tagesablauf statt namenloser Mengen.

## Etappe 0: Technik entscheiden (erledigt am 24.12.2026)

**Godot 4.8, die Spielregeln in Rust.** Dieselbe Dorfszene lief mit Bevy und mit Godot auf dem MacBook Air. Die Zahlen und Gründe stehen in [ARCHITEKTUR.md](ARCHITEKTUR.md), die Messungen in [messungen](messungen).

Nicht erreicht sind 60 Bilder je Sekunde (gemessen wurden 16 bis 43) und ein kurzer Start. Beides wird später erledigt und bleibt Bedingung für die erste spielbare Version:

- [ ] 60 Bilder je Sekunde in voller Schärfe auf dem MacBook Air, 99 von 100 Bildern unter 20 ms. Stand 26.12., Build.3 auf dem M2: 40 Bilder, 99 von 100 unter 28 ms, der Grafikchip braucht 25 ms (Build.1: 23 Bilder und 43 ms, dort mit einem Viertel mehr Bildpunkten). Schwächste Stelle ist der Winteranfang mit 23 Bildern und 42 ms ([Messung](messungen/2026-12-26-m2-air-build3.txt))
- [ ] Nach 20 Minuten Dauerlauf sinkt die Bildrate um höchstens 10 %
- [ ] Vom Doppelklick bis zum Dorf höchstens fünf Sekunden. Stand 26.12. auf der P530: täglicher Start bis zum Auftritt 7 bis 13 s, einen großen Stand laden 7 bis 12 s, je nach Last ([Messung](messungen/2026-12-26-ladezeit.md)). Auf dem M2 zuletzt mit Build.1 gemessen

## Etappe 1: Spielbarer Kern

Das kleinste Paket A aus dem [Spielkonzept](SPIELKONZEPT.md#gebäude) als Spiel, mit einfachen Figuren und Häusern. Hier zeigt sich, ob es Spaß macht.

- [x] Tal, Kamera, Maus und Baumenü. Bauen geht überall, wo Platz ist
- [x] 24 Bewohner mit Haus, Arbeit und Tagesablauf. Sie verteilen sich selbst auf die Arbeit, umsetzen geht in zwei Klicks (Probe `in_den_vollen_betrieb_wird_getauscht`: ist alles besetzt, tauschen zwei die Plätze)
- [x] Holz und Fisch gehen sichtbar von der Quelle bis ins Haus. Häuser wachsen aus dem, was gebracht wurde (dritte Abnahme: Fisch vom Fang bis vors Haus verfolgt; Probe `vom_ersten_stamm`)
- [x] Wo viel gelaufen wird, entsteht ein Pfad. Pfade lassen sich zu Wegen ausbauen
- [x] Hunger und Kälte haben Folgen bis zum Tod, und man sieht sie kommen
- [x] Der Rechenlauf spielt ein Dorfjahr in unter einer Minute. Gemessen: 27 bis 44 s bei bis zu 270 Leuten, zehn Jahre in fünf bis sieben Minuten. Die alte Vorgabe, zehn Jahre in einer Minute, stammt aus der Zeit kleiner Dörfer. Im Spiel kostet ein Schritt der Regeln 0,12 bis 0,2 ms, zehnmal in der Sekunde
- [x] Ein Befehl baut die Fassungen für Mac, Linux und Windows, einer liefert ein Bild einer beliebigen Stelle
- [x] Die alte Fassung aus HTML ist aus dem Repo entfernt. Im Stand `v0.6.0` bleibt sie auffindbar
- [ ] Der Auftraggeber spielt eine Stunde und sagt, was fehlt

Daneben, ohne das Spiel aufzuhalten: Häuser mit richtigem Fachwerk, Bewegungen, Look nach dem Zielbild.

## Etappe 2: Land, Zeit und Maus

- [x] Alles lässt sich nur mit der Maus spielen. Die Tastatur braucht man nur für Namen
- [x] Linksklick wählt und bestätigt, Rechtsklick befiehlt oder bricht ab. Das gilt überall (Abnahme B, 25.12.: Wache wählen und Räuber rechts anklicken, Person wählen und Betrieb rechts anklicken setzt um, Rechtsklick schließt Tafeln)
- [x] Bildschirmrand oder Ziehen verschiebt, das Rad zoomt auf den Mauszeiger, rechts ziehen dreht (dritte Abnahme; mit einem Haus in der Hand schiebt der Rand oder die gedrückte mittlere Taste)
- [ ] Nichts verlangt eine mittlere Maustaste, und alles geht auch mit dem Trackpad des MacBook Air
- [ ] Jeder Klick wirkt im nächsten Bild: unter 20 ms vom Eintreffen des Klicks bis zum fertigen Bild, in 99 von 100 Fällen. Stand 26.12. auf der P530: Mitte 84 ms, 99 von 100 unter 182 ms, davon arbeitet der Prozessor 10 ms, der Rest wartet auf den Grafikchip. Auf dem M2 mit Build.3: 99 von 100 unter 45 ms, Mitte 21 ms bis das Bild an den Chip geht
- [x] Klick auf freien Boden, Wald, Fels oder Weg bietet nur an, was dort passt (25.12.: acht Stellen angeklickt, Unpassendes erscheint nicht mehr)
- [ ] Ein Neuling verschiebt, dreht, wählt und baut in fünf Minuten ohne Erklärung von außen
- [x] Morgen, Mittag, Abend und Nacht sind auf einem Bild sofort zu unterscheiden, und nachts bleibt alles lesbar (dritte Abnahme, alle Jahreszeiten nebeneinander)
- [x] Kalender und Sonne gehen gleich. Ein Tag dauert 18 Minuten, davon je nach Jahreszeit 6 bis 10 Minuten Nacht. Eine Jahreszeit hat vier Tage, ein Jahr knapp fünf Stunden (Probe `kalender_und_sonne_gehen_gleich`)
- [x] Tag und Nacht laufen immer von allein. Beschleunigen geht nur wenig: normal, anderthalbfach, doppelt, dazu Pause

## Etappe 3: Ein Hof, der lebt

Ein kleiner Ausschnitt in der Qualität, die später das ganze Spiel hat, und zugleich das kleinste Paket A aus dem [Spielkonzept](SPIELKONZEPT.md#gebäude): Holzfäller, Säger, Fischer, Trägerin, Bauleute, Kind, Hühner, Hund, dazu Burg, Lager, Wohnhäuser, Forsthütte und Uferhaus.

- [x] Jeder Bewohner hat einen ganzen Tag: aufstehen, Weg, Arbeit, Essen, Schwatz, Heimweg, Schlaf (Probe `ein_tag_im_dorf`; in der dritten Abnahme eine Person von 6:00 bis 22:10 begleitet)
- [x] Holz und Fisch sind von der Quelle bis ins Haus durchgehend zu sehen. Belegt am 26.12. in Bildreihen: Schläge, Kerbe, Fall, Stamm auf der Schulter, Hacken, Bündel ins Regal und zur Haustür; Angel, Korb am Steg, Lagerbrett, Korb durch den Regen bis ins Haus
- [x] Ein Wohnhaus entsteht vom Abstecken bis zum Dach Teil für Teil, aus Brettern und Stämmen, die Leute sichtbar bringen. Fehlt Holz, ruht der Bau
- [x] Jede Arbeit hat Anfang, Schwung, Wirkung und Ende. Der Baum fällt dort, wo die Axt trifft (26.12.: jede Bewegung einzeln geprüft, siehe `spiel/bewegung/PRUEFUNG.md`; Abstand nach Stammdicke, Kerbe unter der Schneide)
- [ ] Füße rutschen beim Gehen höchstens 2 cm, Hände liegen am Griff, niemand läuft durch Leute, Tiere oder Dinge. Als erledigt gilt der Punkt, wenn höchstens 0,4 % der Auftritte über 2 cm rutschen, keiner über 10 cm und im Film nichts auffällt. Stand 27.12. (`werkzeug/glieder`, sieben Stände, je 60 s, vorher und nachher): über 2 cm rutschen bei Leuten 0 bis 0,01 % der Auftritte (vorher 0,11 bis 0,40 %), höchstens 7 cm statt 77. Bei Tieren 0,01 bis 0,07 % (vorher 0,25 bis 0,54 %). **Offen:** Der Hund rutscht noch dreimal 11 bis 14 cm, wenn er aus dem Sitzen losläuft (Stand `b4`). Nicht mitgezählt werden Leiter und Tretrad, baumelnde Kinderbeine auf der Bank und Schritte, bei denen die Messung mittendrin beginnt. Im vollen Dorf (Stand `kirche`) kommen sich Leute noch 34 Mal in 60 s näher als 45 cm (vorher 80). Hände liegen in Ruhe 1 bis 3 cm am Griff, der Pfeil 5 cm. Karren fahren um die Stämme vor der Holzfällerhütte. Zur Bank am Webstuhl geht nur, wer hinkommt
- [ ] Übergänge zwischen Bewegungen springen nicht. Stand 27.12. (sieben Stände, vorher und nachher): Der Hund setzt sich fließend in 0,9 s. Niemand wird mehr im Gehen versetzt, auch die Wache nicht, die auf der Turmtreppe umkehrt (vorher 293 cm). Bei Leuten springt kein Glied weiter als 51 cm in einem Bild (vorher 307), über 10 cm in 0,08 bis 0,19 % der Bilder (vorher 0,05 bis 0,19 %). Gelenke springen über 25° bei Leuten in 0,12 bis 0,23 % der Bilder (vorher 0,10 bis 0,21 %), bei Tieren in 0,77 bis 3,27 % (vorher 0,71 bis 2,93 %, meist schnelle Hühnerbeine). **Offen:** Dieser Anteil ist nicht besser geworden, und in `strasse` springt ein Hund einmal 179 cm, vermutlich bei einem langen Bild
- [x] Alle Bewegungen sind selbst gemacht oder aus freien Quellen, die offen im Repo liegen dürfen
- [x] Tiere haben Gründe: Hunger, Ruhe, Scheu, Neugier. Das Huhn weicht aus, der Hund läuft mit (26.12.: Hühner kommen zum Dreschen, die Katze geht dem Fisch nach, das Reh sichert)
- [x] Zehn Minuten Zusehen aus 6 bis 10 m Abstand, ohne dass etwas unsinnig wirkt (26.12.: 44 Bildreihen von je 12 bis 15 s, zusammen rund zehn Minuten, zwei Bilder je Sekunde: alle vier Jahreszeiten, Morgen, Abend, Nacht und Regen, Hofarbeit, Werkstätten und Haustüren. Was auffiel, ist behoben. Frühling, Sommer und Haustüren sind mit dem letzten Stand noch einmal gefilmt, ohne Befund. In einigen Bildern steht ein Dach vor der Kamera. 27.12.: Wache auf Wehrgang und Leiter und die Kornernte sind aus 6 bis 8 m nachgefilmt. Behoben: Bogen verschwand abends im Gehen, die Garbe lag vor dem Schnitter. Offen: Die Wache watet abends durch den Bach)
- [ ] Der Auftraggeber sagt: So soll das ganze Spiel aussehen

## Etappe 4: Oberfläche mit Charme

- Überholt: „Drei gemalte Entwürfe liegen vor, einer ist ausgewählt.“ Statt der Entwürfe gelten die drei Vorlagen des Auftraggebers vom 24.12.2026
- [x] Vorschlag: Bauen läuft über eine Leiste am unteren Rand mit gemalten Gebäuden
- [x] Jeder häufige Befehl ist in höchstens zwei Klicks erreichbar (dritte Abnahme: Bauen, Abriss, Straße, Ring, Handel, Umsetzen)
- [x] Bei jedem Gebäude sieht man ohne Text, ob es wartet oder was ihm fehlt. Kein Zeichen heißt: Es läuft. Ein Zeichen über jedem arbeitenden Haus würde nur flimmern (25.12.: Sanduhr, fehlende Ware, leere Stelle, volles Lager über dem Haus; Haken nur noch unter der Maus)
- [ ] Schrift und Knöpfe sind auf 13 Zoll ohne Vorbeugen lesbar

## Etappe 5: Das Dorf wirtschaftet

Es bleibt klein: Zuerst wird Paket A mit acht Bauten zum Spiel, dann kommt Paket B dazu, noch ohne Marktplatz. Danach sind es 17 Bauten. Der Rest folgt in den Etappen 6 und 7, bis die erste Version 28 hat (siehe [Spielkonzept](SPIELKONZEPT.md#gebäude)).

- [ ] Paket A macht für sich allein eine Stunde Spaß. Erst danach beginnt Paket B
- [ ] Alle Betriebe haben die Qualität aus Etappe 3
- [x] Jede Ware verlangt etwas anderes vom Spieler: Haltbarkeit, Platz, Last oder Jahreszeit. Man erkennt sie ohne Text
- [x] Hände sind knapp: Ein neuer Betrieb lässt sichtbar woanders jemanden fehlen. Umbesetzen geht in zwei Klicks (25.12.: Klick auf die Person, auch im Feld, dann Rechtsklick auf das Haus; am Haus zeigt eine leere Hand, wo jemand fehlt)
- [x] Ein Krämer am Burgtor tauscht zu festen Preisen, damit Eisen schon vor dem Markt ins Dorf kommt (Abnahme B: Tag 3, feste Preise, der Verkauf wird getragen, 6 auf 74 Taler)
- [x] Abends wollen bis zu drei Bewohner etwas am Burgtor, und das Versprechen wird zur Aufgabe des nächsten Tages
- [x] In zwei Stunden Spiel vergehen nie mehr als drei Minuten ohne sinnvolle Entscheidung, auch nachts nicht. Belegt: 32 von 32 gespielten Tälern, die längste Lücke 135 s (Beispiel `stille 32`)
- [x] Der Ort steigt im Rang vom Weiler bis zur Stadt. Jeder Rang wird im Dorf gefeiert, es gibt kein Spielende und keine Pflicht
- [x] Jeder Haushalt braucht Essen, Wärme und Dach, mit Paket B auch Werkzeug. Was fehlt, sieht man am Haus und an den Leuten (25.12.: leerer Napf oder kalter Ofen über dem Dach, Gründe mit Zahl an der Person)
- [x] Zufriedenheit wirkt nachvollziehbar: Zuzug, Arbeitslust, Wegzug. Ein Klick auf den Bewohner nennt die Gründe
- [x] Mit dem Wachsen kommen neue Wünsche, nicht nur mehr vom selben
- [x] Jeder Engpass ist im Dorf zu sehen, bevor er in einer Zahl steht (25.12.: Zeichen am Haus, rote Zahl in der Kopfleiste mit fehlender Menge und stillstehenden Betrieben, der Vogt rät als Erstes dazu)
- [x] Es gibt mindestens drei sinnvolle Wege, ein Dorf aufzubauen
- [x] Ein Rechenlauf ohne Bild zeigt, ob die Wirtschaft im Gleichgewicht ist: `jahre`. Letzter Lauf am 25.12.2026 über 24 Täler mit je 60 Tagen: 22 werden Marktflecken, 21 Stadt, 14 Freie Stadt, kein Dorf stirbt aus, Frost nur an einem Abend, Hunger in einem Dorf an einem Wintertag. Zur Zeitvorgabe siehe Etappe 1
- [ ] 150 Bewohner halten auf dem MacBook Air 60 Bilder je Sekunde
- [x] Ein leeres Lager zu Winterbeginn kostet Leben. Wer dann richtig handelt, rettet das Dorf im Rechenlauf trotzdem
- [x] Ein ganzes Spieljahr mit Winter ohne Absturz und ohne steckengebliebene Leute, Speichern und Laden inbegriffen

## Etappe 6: Markt und Händler

Neu dazu kommen der Marktplatz und aus Paket C Taverne, Salzerei, Karrenschuppen, Braukeller, Weide, Ochsenstall, Keller und Gästekammer.

- [x] Ein Betrieb in 150 m Entfernung stockt sichtbar, ein Karren behebt es (25.12.: Zeichen „voll“ am Haus, der Vogt rät zu Karren, Fahrer oder Lager; Probe `weite_wege_brauchen_einen_karren`)
- [x] Bier und Taverne bringen Geselligkeit, und nachts ist dort etwas los
- [x] Alle vier Tage ist Wochenmarkt. Stände werden aufgebaut, Bewohner kaufen ein, abends ist der Platz leer (Abnahme B: Tag 27 ganz angesehen, 8:30 Wagen, 11:40 fünf Stände, 21:20 Tanz, 1:50 leer)
- [x] Auf dem Markt verkaufen auch die eigenen Leute: Höfe und Werkstätten bringen, was sie übrig haben (25.12.: In 28 von 30 Fällen steht jemand aus der Familie am Stand, die die Ware macht; Probe `wochenmarkt`)
- [x] Der Markttag zahlt sich aus: Marken und Bestellung mit Summe am Vorabend, nichts geht ungefragt unter Wert (Proben `zahltag::`)
- [x] Geld hat auch nach Tag 40 ein Ziel: Brunnenhaus, Glockenturm, Marktkreuz, Kirchweih (Proben `vorhaben::`)
- [x] Vorhaben kommen in Reichweite, ohne dass jemand im Geld schwimmt (26.12., je 48 Täler, 60 Tage, Stand daa7608b, `examples/geld.rs`). Vorsichtig gespielt steht das erste im Mittel an Tag 15, das zweite an Tag 29, das dritte an Tag 39 (45 von 48 Tälern), Kasse am Ende 244 Taler. Vorher stand das erste nur in 12 von 48 Tälern, ein zweites nie. Einfach gespielt: Tag 28 und 39. Noch zu lang: zehn Tage vom zweiten zum dritten
- [x] Weitere Vorhaben: Baumeister auf Zeit, Zuchtbulle, Gästehaus (Proben `gasthaus::`, `baumeister::`, `zuchtbulle::`)
- [x] Der Herbstmarkt ist ein großer Jahrmarkt mit allen Händlern und einem Fest
- [x] Mindestens drei fahrende Händler mit eigener Ware, eigenen Vorlieben und eigenem Humor (Abnahme B: Salzfuhrmann, Tuchhändlerin, Kornhändler)
- [x] Preise folgen aus Vorrat, Jahreszeit und Entfernung. Man versteht ohne Tabelle, warum etwas teuer ist (Abnahme B: Jahreszeit, Straße und Vorrat stehen beim Antippen als Gründe)
- [x] Mindestens zwei Waren gibt es nur durch Handel, zum Beispiel Salz und Tuch, und beide verändern das Dorf
- [x] Ein Dorf, das vom Handel lebt, ist genauso spielbar wie eines, das alles selbst macht. Zwölf Täler über 60 Tage, je einmal so und so: Handel 12 von 12 Städte, 206 Leute, 42 % des Essens gekauft (zweite Hälfte 51 %); Selbstversorger 12 von 12, 223 Leute, 7 %. Drei Tote in 24 Dörfern (Stand mit Vorhaben, 25.12.)

## Etappe 7: Mehr Land und seine Gefahren

Neu dazu kommen Wachturm, Stollen, Mauer und Tor.

- [x] Das Tal ist in feste Gebiete mit sichtbaren Grenzen geteilt
- [x] Neues Land bringt, was vorher fehlte: Wald, Erz, guten Boden oder eine Handelsstraße
- [x] Das Land zeigt eingefärbt, was darin liegt: vielleicht, wahrscheinlich oder sicher. Ein Schürfer bringt Gewissheit (Bodenschau färbt den Boden selbst, blass heißt vielleicht; Schürfer auch von der Karte aus)
- [x] Neues Land ist ein Moment: Rückfrage am Preis, drei Leute stecken es mit Fähnchen ab (Proben `land::`)
- [x] Jede Mine ist anders: In manchen liegt Eisen, in anderen nur Kohle. Die Landschaft gibt sichtbare Hinweise darauf
- [x] Vor dem Kauf, Besiedeln oder Erobern sieht man, was ein Stück Land wahrscheinlich hergibt (Abnahme B: Karte der Ländereien mit Zeichen für Holz, Stein, Erz, Korn, blass heißt vielleicht)
- [x] Um Land kann man handeln, es besiedeln oder darum kämpfen
- [x] Diebe und Räuber kommen aus Gründen, die man sieht: volle Lager, dunkle Wege, keine Wache (Probe `der_diebstahl_hat_gruende`)
- [x] Mauer, Tor und Turm sind mit der Maus schnell gezogen und schließen immer sauber (Ring in zwei Klicks, eine Ecke gezogen und er bleibt zu; sechs Täler, größte Lücke unter 2 cm)
- [x] Die begonnene Arbeit an den Truppen aus 0.6 (Waffen in der Hand, Kampfpaare, Treffer, Stürze) ist übernommen und nach den Regeln oben neu geprüft (`bewegung/PRUEFUNG.md`, am 25.12. im offenen Kampf Bild für Bild angesehen)
- [x] Schwert und Schild, Spieß und Bogen kämpfen als echte Paare: Schlag, Abwehr, Treffer, Sturz (Probe `wechselschlag_im_richtigen_bild`; Schwert, Keule, Axt, Spieß und Bogen aus 5 m gesehen)
- [x] Treffer sitzen im Bild genau dann, wenn die Regeln Schaden zählen (Proben `wechselschlag_im_richtigen_bild`, `pfeil_und_schaden_im_selben_schritt`)
- [x] Blut und Tote gehören dazu und lassen sich abschalten (Schalter „Blut“ im Menü)
- [x] Ein Gefallener fehlt dem Dorf: Fällt der Bäcker, bleibt der Ofen kalt, bis jemand Freies seine Schürze nimmt (Probe `faellt_der_baecker_bleibt_der_ofen_kalt`)
- [ ] Ein Überfall legt höchstens drei Betriebe lahm. Im Spiel kämpfen 8 bis 12 Wachen, 30 gegen 30 ist nur die Belastungsprobe und hält auf dem MacBook Air 60 Bilder je Sekunde. Belegt: höchstens drei Betriebe (96 Überfälle in den Randstunden: nie mehr als einer) und zwölf Wachen auf drei Türmen. Offen: 30 gegen 30 auf dem MacBook Air

## Etappe 8: Die erste Stunde

- [x] Vom Start bis zum ersten Markttag führt ein roter Faden, ohne Textwände (dritte Abnahme: von der Forsthütte bis zum Krämer an Tag 3 immer genau ein nächster Schritt)
- [x] Immer kommt nur eine neue Sache dazu, und erst dann, wenn die vorige im Dorf funktioniert. In der ersten Stunde sind es höchstens fünf Bauten. Belegt: 32 von 32 Tälern mit höchstens fünf neuen Bauten in der ersten Stunde und nie zwei im Abstand unter 90 s
- [x] Das Baumenü zeigt nur, was man schon bauen kann (dritte Abnahme, acht Tage lang in jeder Tafel)
- [x] Neues bringt immer eine Person mit einem Wunsch, nie ein Fenster mit Text. Wer sich auskennt, schickt den Helfer weg. Belegt: „Fritz will angeln“ steht mit Gesicht am Rand, Fritz geht mit dem Zeichen über dem Kopf zum Burgtor und bekommt später die Stelle. „Wendelin redet“ im Pausemenü schickt den Vogt weg
- [x] Ein Neuling ohne Vorwissen bringt das Dorf bis zur ersten Ernte. Belegt: Ein unbeteiligter Prüfer kam ohne Erklärung nur mit der Maus in drei Klicks zum ersten Haus und an Tag 9 zur Ernte. Seine 14 Funde sind in Arbeit
- [x] Alle Gespräche sind als Text da. Vertont sind höchstens der Vogt und ein paar wichtige Stellen
- [ ] Der Auftraggeber und zwei weitere Leute spielen eine Stunde und wollen danach weiterspielen
- [x] Nachschlagebuch im Spiel: jede Baute, jede Ware und jedes Verhalten kurz erklärt, Zahlen direkt aus den Regeln. Belegt: „Wendelins Hausbuch“, 125 Seiten, eine Probe verlangt einen Eintrag für jeden Bau, jede Ware und jeden Rang
- [x] Bedienung durchgesehen: Einzelheiten stecken in Aufklappern an der Maus, kein Hintergrund wirkt zu dunkel oder schmutzig. Häuserwahl, Markt, Lager, Leute, Person, Burg, Karte und Pausentafel in Bildern bei normaler und großer Schrift geprüft
- [ ] Code aufgeräumt: große Dateien geteilt, Totes und Doppeltes raus, einheitlich formatiert, ohne Warnungen
- [x] Täler wirklich gewürfelt: Seen, Felsen, Adern, Gebiete, Räuberlager und Burgplatz jedes Mal neu, jedes Tal nachweislich spielbar. Belegt: 1000 Täler ohne Mangel geprüft, bei 60 Stadtmauern kein Ring offen, nach 40 Tagen 132 Leute gegen 135 in den alten Tälern, alle werden Marktflecken. Die Burg bleibt in der Mitte der Karte, gewürfelt wird das Land um sie herum
- [x] Mehr Talcharaktere mit eigenen Stärken und Schwächen (etwa Flusstal, Moor, Hochebene). Belegt: Flusstal und Moor sind dazugekommen, die Talwahl zeigt Stärken und Schwächen als Balken. Leute nach 40 Tagen: Flusstal 147, Auental 145, Steingrund 136, Moor 120, Weiherfeld 113. Holz bleibt im Weiherfeld knapp, im dritten Jahr friert aber nur noch 1 von 24 statt 8 von 24. Eine Hochebene gibt es nicht
- [x] Zweite Meinung zu den Texten: Astra 6.3 liest alle Texte und Sprüche und schlägt Schöneres und Leichteres vor. Übernommen wird, was komischer oder verständlicher ist, jeder Vorschlag ist entschieden
- [ ] Dritte Meinung zum Spielfluss: Astra 6.3 spielt als fremder Alpha-Spieler ohne Vorwissen und schreibt auf, wo es hakt, langweilt oder freut. Jeder Fund ist behoben oder begründet abgelehnt. Stand 26.12.: gespielt bis zum ersten Winter, kein Blocker, Kaufurteil noch „nein“. Eingebaut sind der Weg zur Steinburg in der Burgtafel, Namen und nur noch eine Frist bei Bitten, die Verkaufsmenge vor dem Klick und ein Hinweis, neben welches Haus ein Anbau gehört. Offen: der Sommer hat zu wenig Geldziele, Veits Antwort nach dem Handel, Rückweg nach einer Unterbrechung, dieselbe Bitte zweimal hintereinander, Meldungen über Bauplätzen, Verteidigung und Winter ungespielt
- [ ] Alles passt zur Jahreszeit: Maibaum nur im Mai, Johannisfeuer, Erntedank mit Erntekrone, Weihnachtsmarkt ab Ende November. Eine Probe geht durch das ganze Jahr und prüft Feste, Schmuck, Tiere, Waren und Sprüche (26.12.: `ein_dorf_lebt_nach_dem_kalender` lebt in vier Tälern je zwei Jahre und prüft Feste, Schmuck, Feldarbeit, Tiere und Eis, ohne Befund. Offen: Waren und Sprüche)
- [ ] Prüfung des Codes durch Astra 6.3: Aufbau, Schreibregeln und Geschwindigkeit, damit sich das Spiel später gut weiterbauen lässt. Erst nach dem Aufräumen, jeder schwere Fund ist behoben
- [ ] Kein bekannter Fehler, der das Spielen stört
- [ ] Laden dauert auf dem MacBook Air höchstens fünf Sekunden

**Sind alle Punkte abgehakt, ist das die erste spielbare Version.**

## Was bleibt, was geht

- **Bleibt:** Regeln in Rust (werden vereinfacht), Musik, Geräusche, Bildnisse, Wendelin, Texte. Häuser und Figuren aus 0.6 dienen als Vorlage und werden übernommen, wo sie gut genug sind.
- **Geht:** Browser, iPad, die eigene Grafikmaschine, die Oberfläche aus HTML. 0.6 bekommt nichts Neues mehr und verschwindet mit Etappe 1 aus dem Repo.

## Später

**Nach der ersten Version als Nächstes:** Paket D „Erz und Feuer“ mit Kupfer, Zinn, Galmei, Silber und Gold, Köhler, Schmelzhütte, Gießer und Goldschmied. So entstehen Bronze und Messing. Danach Paket E mit Leder, Tuch, Licht, Schwein und den Stadthäusern.

Zweikampf im Netz, große Belagerungen, Nachbarn mit eigener Burg, weitere Länder, Landtag und Siegel, Linde und Zünfte, Fehden mit mehreren Häusern, Büchsen und Pulver, Wetter mit Folgen, Stimmen der Bewohner, Trailer, Steam.

**Schon gebaut, für Städte:** die Stadtkirche über ein bis zwei Jahre mit Bauhütte, Baumeister und Pilgern, danach der Rang Reichsstadt (siehe [Spielkonzept](SPIELKONZEPT.md)).

## Entschieden

- **Richtung** (23.12.2026): Aufbauen in der Mitte, Zusammenhänge wie in den alten Siedler-Spielen, Kampf als Nebensache, neu dazu Märkte und Händler
- **Technik** (23.12.2026): nur Mac und Linux, Rust, fertige Engine. Welche, entscheiden die Probeszenen. Seit 27.12.2026 auch Windows
- **Bewegungen** (23.12.2026): nur freie oder selbst gemachte
- **Zeit** (23.12.2026): ein Tag 18 Minuten, davon 6 bis 10 Minuten Nacht
- **Zielgerät** (23.12.2026): MacBook Air M2 von 2022 mit 16 GB
- **Look** (24.12.2026): leicht gezeichnet wie Siedler, hoch aufgelöst, mit Charme, nicht hyperrealistisch
- **Truppen** (24.12.2026): Die begonnene Arbeit an Waffen und Kampf wird übernommen
- **Klicks** (24.12.2026): Wirkung unter 20 ms
- **Markttag** (24.12.2026): alle vier Tage
- **Alte Fassung aus HTML** (24.12.2026): kommt weg
- **Gebäude** (24.12.2026): mehr als zwölf, nach und nach freigeschaltet
- **Klein anfangen** (24.12.2026): erst 8 Bauten, dann 18, dann 28 in der ersten Version
- **Einstieg** (24.12.2026): immer nur eine neue Sache auf einmal
- **Waren und Bauten** (24.12.2026): alles wird sichtbar getragen und gebaut
- **Bodenschätze** (24.12.2026): jede Mine anders, das Land zeigt vorher, was es wahrscheinlich hergibt
- **Metalle** (24.12.2026): verzweigte Ketten mit Bronze und Messing, Vorbild für alle anderen Ketten
- **Tempo** (24.12.2026): kein Überspringen der Nacht, nur wenig schneller
- **Ziel** (24.12.2026): Ränge des Ortes statt eines Spielendes, wie in vergleichbaren Spielen
- **Engine** (24.12.2026): Godot mit Regeln in Rust, das Tempo wird später fertig
- **Arbeit** (24.12.2026): Das Dorf besetzt freie Stellen selbst, eingreifen geht in zwei Klicks
- **Wege** (24.12.2026): Trampelpfade entstehen von selbst und lassen sich ausbauen
- **Härte** (24.12.2026): Hunger und Kälte können Bewohner töten, ein Dorf kann untergehen
- **Land** (24.12.2026): feste Gebiete, die man kauft, besiedelt oder erobert

- **Look** (24.12.2026): Maßstab sind die drei Vorlagen des Auftraggebers. Der gewisse Realismus bleibt, die Stimmung kommt aus Licht, Kontrast und warmen Kanten
