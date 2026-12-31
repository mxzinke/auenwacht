# Was für die Alpha noch sitzen muss

Hier steht nur, was offen ist. Erledigtes fliegt raus. Stand: 29.12.2026, abends. Wie das Spiel gedacht ist, steht in der [Spiellogik](SPIELLOGIK.md), dort auch die Reihenfolge der nächsten Schritte.

**Die Alpha ist fertig, wenn** jemand Fremdes auf Mac oder Windows ohne Hilfe und ohne Absturz eine Stunde spielt und danach weiterspielen will.

**Was der Spieler tut:** ein Dorf planen und bauen lassen, Streit und Sorgen der Leute lösen, Steuern eintreiben, Truppen aufstellen, Land erobern. Den Alltag erledigt das Dorf selbst, niemand muss ständig Aufträge geben. Wer mag, bleibt friedlich unter sich und wehrt nur hin und wieder einen Angriff ab.

## Spielspaß

- [ ] **Vierfaches Tempo sieht und klingt gut.** Gebaut sind kurze Nacht, eigenes Wetter und 2×/4×, Bild und Ton bei 4× sind noch zu prüfen.
- [ ] **Immer etwas zu tun, aber wenige Fragen.** Fragen kommen alle drei bis fünf Minuten, dazwischen plant und baut man. Im frischen Lager gibt es noch Lücken. Im großen Land vergehen in elf von zwölf Ländern nie mehr als acht Minuten ohne etwas, das einen angeht, in einem sind es nachts neun.
- [ ] **Erste Stunde als Anfänger durchgespielt.** Drei Runden mit Prüfern sind eingearbeitet. Offen aus der letzten: Fehlen der Burg Bretter und Steine, schaut man zu lange nur auf die Zahlen. Jetzt zählt das Urteil von echten Spielern.
- [ ] **Alles hängt logisch zusammen.** Beliebtheit wirkt schon auf Steuern, Freiwillige, Arbeit, Zuzug und Wegzug. Erlasse und die Wahl zwischen streng und gütig sind da. Streits und Vergehen haben Folgen, vom geklauten Käse bis zur Bande. Offen ist die Abstimmung im Spiel.
- [ ] **Bauen fühlt sich flott an.** Ein Wohnhaus steht nach gut einer Minute statt nach fast drei, die erste Burg nach gut fünf statt acht, spätere Ausbauten nach vier bis neun. Ob das Tempo so passt, zeigt das Spielen.
- [ ] **Wein am Hang.** Reben wachsen nur an Hängen mit Sonne, nie am Nordhang. Schnitt im Frühjahr, Lese im Oktober, Kelter und Weinfest gibt es, Terrassen, Reben und Presse auch. Kommt mit Build.17, dann zeigt das Spielen, ob es sich lohnt.
- [ ] **Steuerbeutel auf der Straße angesehen.** Die Blätter „Markt“ und „Steuern und Truhe“ sind geprüft.
- [ ] **Neue Spiele beginnen im großen Land** mit zwei bis vier Nachbarherren und 1024 Metern Kantenlänge. Zu bestätigen sind Ladezeit und Bildrate auf dem MacBook Air.
- [ ] **Freigaben fühlen sich richtig an.** Gebäude hängen nur noch an der Zahl der Einwohner, nie mehr an einem Rang. Ob die Stufen passen, zeigt das Spielen.
- [ ] **Neue Musik angehört.** 15 Stücke sind dazugekommen, kein Stück kommt vor den anderen derselben Lage wieder. Ob sie gefallen, sagt der Auftraggeber.
- [ ] **Der erste Zahltag tut nicht weh.** Die Truhe legt den Lohn jetzt zurück, und wer mittags leer ausgeht, bekommt ihn abends. Bei 10 % blieb in den verglichenen Ländern kein Lohn mehr aus. Gefroren wurde nicht wegen des Lohns: Es lagen Stämme im Lager, und niemand hackte sie. Das tun die Familien jetzt selbst.
- [ ] **Die Leute reden dezent altdeutsch.** Alle gesprochenen Sätze sind umgeschrieben, die zweite Tabelle liegt beim Auftraggeber.
- [ ] **Stimmen, sobald das Spiel steht.** Vorher wird nur an Musik und Geräuschen gearbeitet. Danach nehmen wir mit ElevenLabs neu auf, gern auch mit anderen Stimmen.
- [ ] **Hunger, Winter und Angriffe neu abgestimmt,** wenn alles oben zusammen ist. Ein Jahr mit Winter und Verteidigung ist von einem Fremden durchgespielt. Wer fleißig Häuser baut, hat nach zwei Jahren über hundert Leute. Wer vorsorgt, friert nicht. Liegen wenigstens Stämme da, hacken die Familien selbst, und es wird nur ungemütlich. Wer gar kein Holz hat, kann das halbe Dorf verlieren: Die meisten ziehen weg, im Schnitt sterben vier Leute im ersten Winter. Ob das so passt, zeigt das Spielen.

## Aussehen

- [ ] **Obere Leiste auf 13 Zoll bestätigt.** Sie ist dort jetzt etwa halb so hoch.
- [ ] **Durchgang durch das Jahr.** Alles passt zu Jahreszeit, Tag und Wetter, auch Waren und Sprüche.
- [ ] **Durchgang für Lücken.** Aus den rund 400 Notizen der Prüfungen sind die echten Mängel behoben, zum Beispiel Ochsenwagen an Hausecken und Tote mit offenen Augen.
- [ ] **Ruhiges Bild auf dem Mac bestätigt.** Eingebaut ist es, ob die Schärfe so passt, zeigt der nächste Build.
- [ ] **Bewegungen ohne Rutschen und Sprünge.** Arbeitsbewegungen und alle Tiere sind durchgesehen und gemessen. Offen sind der Hund beim Loslaufen und der Stab, der bei Frauen den Rock streift.
- [ ] **Gesicht und Bild passen zusammen.** Wer auf dem Bild alt und grau ist, soll auch als Figur so aussehen. Unter Haube und Hut sieht man davon bisher nichts.

## Technik

- [ ] **60 Bilder auf dem MacBook Air bleiben 60,** auch mit allen neuen Elementen, im Winter, in der großen Stadt und im Kampf.
- [ ] **Berechnete Zwischenbilder auf dem Mac**: abgeschaltet, bis ihre Shader vorgebacken sind (Gruppe ADVANCED, eigenes Godot und Backen auf dem Mac). Vorher stand der Startbildschirm auf Akku eine Minute still. Danach „Strom sparen“ prüfen.
- [ ] **Start und Ende auf dem Mac bestätigt.** Das Spiel öffnet sich gleich im Vollbild, und das Zwischenlager für Grafik, das den Absturz auslöste, ist abgeschaltet. Dafür dauert der erste Start nach jeder neuen Fassung länger.
- [ ] **Unter Windows gestartet und gespielt.** Bisher gibt es dazu keine Rückmeldung.
- [ ] **Intro und Ladebild.** Wald und Weiher im Mondlicht werden zum Zeichen von Unclutter, der Nachtwächter geht wirklich, morgens kräht der Hahn. Beim ersten Start wird dahinter alles vorbereitet, danach ruckelt nichts mehr. Auf dem Mac zu prüfen.
- [ ] **Arbeitsspeicher auf dem Mac gemessen.** Unter Linux sind es rund 40 % weniger, etwa 1,5 statt 2,7 GB in der Stadt. Auf dem Mac fehlt die Zahl.
- [ ] **Kein bekannter Fehler, der stört.** Alle Proben sind grün. Was gesagt oder entschieden wird, geschieht auch so in der Welt.
- [ ] **Code und Dokumente aufgeräumt,** danach einmal von außen geprüft.

## Abnahme

- [ ] Der Auftraggeber spielt eine Stunde und sagt, was fehlt. Dabei auch: Trackpad, Schriftgröße, Klickgefühl.
- [ ] Zwei weitere Leute spielen eine Stunde ohne Erklärung.

## Reihenfolge

1. **Nächste Fassung:** alles, was oben *In Arbeit* ist, einmal selbst durchgespielt
2. **Dann:** die weiteren Schritte aus der Spiellogik, je Schritt eine Fassung zum Spielen
3. **Zum Schluss:** Jahr und Lücken, Abstimmung, Windows, Abnahme

## Nach der Alpha

- Metalle mit Bronze und Messing, danach Leder, Tuch, Licht und Stadthäuser
- Große Belagerungen
- Weitere Stimmen, Video, Steam
