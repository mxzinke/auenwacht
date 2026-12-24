# Plätze, Tagesablauf und Waren im Dorf

Vergleich des Zweigs `plaetze` mit dem gemeinsamen Ausgangsstand `1d467c8`. Die Zahlen stammen vom geteilten Linux-Rechner. Die frühere Abnahme hatte einen anderen Spielstand und eine deutlich kleinere Bevölkerung. Beim Vergleich der Laufzeiten ist deshalb die neue Messung des Ausgangsstands maßgeblich.

## Ergebnis

- Wer sich auf den Weg macht, belegt sein Ziel schon im Plan. Bei Abbruch, Tod und Wegzug endet die Belegung mit dem Plan. Andere nutzen freie Nachbarplätze oder warten mit mindestens 72 cm Abstand vom belegten Ziel. Ein Werkzeug, eine Bank oder ein Schurplatz bleibt am festen Ort.
- Beim Gehen suchen die Leute in einem Gitter mit vier Metern Zellweite nach Nachbarn. Sie weichen im Gegenverkehr nach rechts aus und lassen Trägern von Holz, Eimern und Karren mehr Raum. Die Regeln bestimmen die Position auch für die Darstellung.
- Offene Werkstätten bleiben von außen einsehbar. Hackblock, Sägebock, Amboss und die übrigen Arbeitsstellen haben Stand- und Blickpunkte. Der Eimer wird aus 1,53 m Entfernung zur Brunnenmitte abgesenkt. Die Axt trifft beim Fällen nach 1,14 oder 2,96 Sekunden der 3,4 Sekunden langen Bewegung. Die Fallrichtung wird beim Planen und erneut beim Treffer auf Häuser geprüft.
- Nach dem Fang und der Schur folgen Tragen und Ablegen. Die Schur dauert 14 Sekunden, der Fang 2,5 Sekunden. Das Schaf steht quer zum Blick in 68 cm Abstand. Auch Feldfrüchte, Spaltholz, Stein, Erz und verarbeitete Waren gelangen erst beim Ablegen ins Lager. Überzählige Stücke warten sichtbar auf den zweiten Gang.
- Der Einkauf am Stand nimmt eine verfügbare Einheit aus dem Marktlager. Der bestellte Heimtransport zählt schon für den Haushaltsbedarf. Bei leerem Stand bleibt es beim Gespräch. Der Handel mit fahrenden Händlern ist unverändert.
- Im Nahkampf prüft die Verbindungslinie zwischen beiden Seiten auch gedrehte Zäune, Häuser und Mauern. Wachen suchen getrennte freie Punkte um den Gegner.

## Tests und Abstand

`cargo test -p regeln --release -- --test-threads=3 --nocapture` im Verzeichnis `spiel` bestand mit **39 Tests**. Dazu gehören die Freigabe am Hackblock, zwei Wachen am selben Posten, Gegenverkehr, ein gemeinsam angegriffener Räuber, Hindernisse im Nahkampf, Fisch und Vlies, ein leerer und ein bestückter Marktstand sowie der Axttreffer.

Der Tagestest protokolliert alle 15 arbeitsfähigen Erwachsenen im Startdorf von Saat 1. Bei allen erschienen Aufstehen, Weg, Arbeit, Pause, Mittag, Heimweg, Abend und Schlaf. Ein zweiter Test hält die Person über 14 Uhr hinaus bei der Arbeit und prüft das nachgeholte Mittagessen. Wachen haben eine eigene Schlafzeit. Krankheit, Flucht, Gefahr und Auszug haben Vorrang. Der Test deckt einen normalen Tag ab.

Der Jahrestest läuft mit Saat 1 über 172.800 Schritte. Der Testspieler regiert alle 20 Sekunden. Einmal täglich wird gespeichert und neu geladen. Jede Sekunde prüft der Test Bilanz und Abstände im Freien, ausgenommen Dächer, Kampf, Gespräche und Paare an der Hand.

| Größe | Ergebnis |
|---|---:|
| Messzeitpunkte | 17.280 |
| Geprüfte Paarsekunden | 9.613.318 |
| Unter 35 cm | 11 (0,00114 ‰) |
| Grenze | 0,1 ‰ |
| Unter 20 cm | 1 |
| Längster Stillstand beim Gehen oder Rennen | 1 s |

In der früheren Abnahme lagen 3.500 von 4.471.706 Paarsekunden unter 20 cm. Die neuen kurzen Annäherungen betreffen unter anderem spielende Kinder und Laufwege an Ablagen. Ein Paar kann in mehreren Messungen vorkommen.

## Wirtschaft

Jeweils Ausgangsstand → neuer Stand. `cargo run -p regeln --release --example anfang` spielt vier Stunden pro Saat. Alle drei Dörfer erreichen den Rang Dorf. Das erste Brot im Weiherfeld braucht 13,8 Minuten länger.

| Tal | Erstes Brot in min | Rang Dorf in min | Leute | Korn | Brot |
|---|---:|---:|---:|---:|---:|
| Auental | 149,5 → 149,3 | 169 → 133 | 64 → 61 | 52 → 51 | 82 → 66 |
| Weiherfeld | 147,9 → 161,7 | 169 → 133 | 57 → 55 | 57 → 56 | 74 → 56 |
| Steingrund | 148,2 → 150,5 | 169 → 169 | 65 → 74 | 46 → 53 | 86 → 72 |

`cargo run -p regeln --release --example wege -- 1 32` spielt 32 Tage im Weiherfeld. In allen sechs Läufen überlebt das Dorf ohne Tote durch Hunger, Kälte oder Kampf. Beim Bauernweg sinkt die Stimmung am Stichtag, obwohl ihr Mittel in der zweiten Hälfte steigt.

| Weg | Leute | Froh | Froh in der zweiten Hälfte | Müßig | Korn | Taler |
|---|---:|---:|---:|---:|---:|---:|
| Bauern | 80 → 79 | 70 → 35 % | 55 → 65 % | 20,7 → 18,1 % | 139 → 161 | 5 → 3 |
| Bergbau | 82 → 78 | 25 → 40 % | 60 → 60 % | 14,6 → 10,4 % | 52 → 54 | 50 → 22 |
| Handel | 76 → 83 | 5 → 15 % | 61 → 70 % | 19,5 → 15,4 % | 0 → 0 | 0 → 2 |

## Zehn Jahre

**Das Ziel von 60 Sekunden bleibt offen.** Mit `cargo run -p regeln --release --example lauf -- 161 1 leise` und Bilanz in jedem Schritt brauchte der Ausgangsstand 89,8 Sekunden und die neue Fassung 95,2 Sekunden. Die CPU-Zeiten im Benutzermodus betrugen 77,6 und 91,5 Sekunden. Ein weiterer Lauf vor der letzten Korrektur am Weidetor dauerte 93,9 Sekunden und endete mit denselben Beständen. Die frühere Abnahme maß 21,3 Sekunden mit 45 Menschen am Ende. Die Anzahl der Menschen und damit die Rechenarbeit unterscheiden sich erheblich.

| Tag 160 | Ausgangsstand | Neuer Stand |
|---|---:|---:|
| Rang | Stadt | Stadt |
| Leute / Haushalte | 156 / 41 | 171 / 40 |
| Gebäude | 82 | 80 |
| Hunger / Kälte | 0 / 0 | 0 / 0 |
| Froh / müßig | 49 % / 25 % | 38 % / 19 % |
| Taler | 162 | 45 |
| Brennholz / Korn / Brot | 286 / 103 / 66 | 215 / 38 / 55 |
| Fisch / Salzfisch | 91 / 164 | 87 / 163 |

Die Stadt bleibt versorgt, hat aber deutlich weniger Taler und Korn in Reserve. Ein einzelner Verlauf belegt keine allgemeine wirtschaftliche Stabilität.

## Nahaufnahmen aus Godot 4.8

Die Bilder liegen lokal im Arbeitsverzeichnis unter `.local/abnahme/plaetze/`. Ausgangspunkt waren die Spielstände der Abnahme. Für diese Aufnahmen enthielt eine lokale Kopie des Spiels zusätzlich die unveränderten Modelle und Clips aus `bewegung` bei `af8d604`. Die Schritte bis zur jeweiligen Tätigkeit wurden in den Regeln gespielt. Die Aufnahmen entstanden mit `spiel.sh` und Spur für die Weide sowie `bild.sh` für die übrigen Szenen. Kamerawerte stehen in `orte`, die Spur in `spielspur.txt`. Alle zehn Bilder wurden einzeln angesehen.

| Dateien | Sichtprüfung |
|---|---|
| Holzplatz.png | Axt am Hackklotz, Stand auf dem Boden der Hütte |
| Schmiede.png | Zange, Hammer und Funken am Amboss, Eisen daneben |
| Steg.png, Fisch.png | Zwei getrennte Angelplätze, Fang und Gang mit Fisch zum Korb |
| Weide.png, Vlies.png | Schaf quer vor der knienden Person, Vlies auf dem Rückweg |
| Brunnen.png | Eimer innerhalb der Brunnenöffnung |
| Taverne.png | Getrennte Plätze in der trinkenden Runde |
| Markt.png, Einkauf.png | Einkauf am Bierstand und Heimweg mit Fass |

Die Verkaufsbewegung zeigt am Bierstand noch den allgemeinen Apfel. Das eingekaufte Fass ist auf dem anschließenden Heimweg sichtbar. Das Vlies sitzt im Einzelbild etwas hoch an den Handgelenken. Die Bilder belegen weder ein Rutschmaß von höchstens 2 cm noch einen zehnminütigen ununterbrochenen Sichttest.

Die lokalen Protokolle heißen `gesamt.log`, `basis.log`, `lauf.log`, `anfang.log`, `wege.log`, `modell.log` und `altmodell.log`. Die vorigen Vergleichsläufe für Anfang und Wege liegen eine Ebene höher in `vor-anfang` und `vor-wege32`.

## Zusammenführen

`./bauen.sh --schnell` baut die Erweiterung. `cargo test --profile schnell -p bild --test werk` prüft den Angelplatz samt Blickrichtung, die Standpunkte und die Ablagen an den Modellen. Auf `plaetze` mit der bisherigen Zimmerei schlägt der Werkstückvergleich genau für Hackblock, Sägebock und Amboss fehl. Mit der Zimmerei aus `bewegung` bei `af8d604` bestehen beide Tests. Beim Wechsel der Modelle sollte man getrennte Cargo-Ausgabeverzeichnisse verwenden, da Cargo bei gleichnamigen lokalen Paketen sonst ein altes Modell wiederverwenden kann.

Für den Abgleich mit `rechnen` ist wichtig, dass `Welt::weitergehen` hier über `Weg` Zugriff auf Nachbarn vor und hinter dem gerade bewegten Menschen hat. Die dortige Zwischenspeicherung der Routen lässt sich mit `karte.laufweg` außerhalb des direkten Wegs im Betrieb verbinden. Die Steigung kommt hier aus `Karte::steigung`. Diese Kombination ist noch nicht gemessen.
