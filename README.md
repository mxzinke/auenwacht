# Auenwacht

**Ein mittelalterliches Aufbauspiel in einem gemalten Tal.** Eine alte Burg, sechs Familien und ein Lager, in dem das Brennholz zur Neige geht. Daraus wird ein Hofdorf, ein Marktflecken und mit etwas Geschick eine Stadt mit Mauer und Kirche.

![Die Stadt unter der Burg](docs/bilder/stadt.jpg)

*A medieval settlement builder for Mac, Linux and Windows, made with Godot and Rust. The game speaks German; [the contributor guide](CONTRIBUTING.md) is in English.*

## Was hier anders ist

**Nichts wird gezaubert.** Jeder Stamm wird gefällt, getragen, gesägt und verbaut. Vor dem ersten Brot siehst du Schnitter, Müller und Bäcker bei der Arbeit. Ist das Lager leer, dann weißt du, wer gerade unterwegs ist.

![Am Bierstand](docs/bilder/arbeit.jpg)

**Die Leute haben ein Leben.** Sie holen Wasser, essen zusammen, spielen, streiten, heiraten und trauern. Klick jemanden an, und du weißt, wer es ist und was ihm fehlt. Freie Stellen besetzt das Dorf selbst. Du bestimmst, wo gebaut wird und was wichtig ist.

**Alle vier Tage ist Markt.** Händler kommen mit Ochs und Karren, bauen ihre Stände auf und reden über den Preis. Was du nicht selbst machst, bestellst du bei ihnen.

![Markttag am Brunnen](docs/bilder/markt.jpg)

**Das Land verrät etwas.** Schon vor dem ersten Spatenstich sieht man, wo Korn gern wächst und wo Erz liegen könnte. Ob die Ader taugt, zeigt der Schürfer. Wege entstehen, wo man geht, und werden zur Straße, wenn es sich lohnt. Jedes Tal entsteht neu: mit See, Fluss oder Moor.

![Der erste Tag im Flusstal](docs/bilder/tal.jpg)

**Ein Jahr hat Gewicht.** Der Winter braucht Holz und Vorrat, und der See friert zu. Wer im Herbst nur baut, zählt im Winter Scheite.

| | |
|---|---|
| ![Der See friert zu](docs/bilder/winter.jpg) | ![Abend in der Stadt](docs/bilder/abend.jpg) |

**Die Stadt bekommt ihre Mauer.** Du ziehst den Ring mit der Maus. Erst stehen Palisaden, dann Stein und Wehrgang, nachts gehen die Tore zu. Manche Nacht bringt Diebe, manche Räuber mit Leiter und Ramme. Das Spiel zeigt Kämpfe mit Blut, im Menü lässt es sich abschalten.

| | |
|---|---|
| ![Räuber rammen das Tor](docs/bilder/raeuber.jpg) | ![Die Burg](docs/bilder/burg.jpg) |

**Wendelin, der Vogt, hilft.** Er zeigt, was als Nächstes dran ist, und ein Klick auf sein Bild tut es. Wer ihn nicht braucht, stellt ihn auf „nur auf Zuruf“.

![So sieht das Spiel mit Bedienung aus](docs/bilder/bedienung.jpg)

## Stand der Dinge

Auenwacht ist eine Alpha und noch in Arbeit. Die Fassungen heißen deshalb 0.0.1-Build.1, 0.0.1-Build.2 und so weiter. Spielbar ist der Weg vom ersten Holzfäller bis zur Freien Stadt mit über dreißig Bauten, vier Jahreszeiten, Handel, Fehden und Überfällen. Offen sind vor allem die Bildrate auf schwachen Rechnern und der letzte Feinschliff. Was fertig ist und was fehlt, steht im [Fahrplan](docs/FAHRPLAN.md).

Der Code der alten Fassung für den Browser liegt weiter unter der Marke [v0.6.0](https://github.com/mxzinke/auenwacht/tree/v0.6.0).

## Spielen

Für Mac mit Apple-Chip, Linux und Windows auf x86-64. Pakete stehen unter [Releases](https://github.com/mxzinke/auenwacht/releases), sobald die erste Alpha öffentlich ist. Bis dahin baust du das Spiel [selbst](CONTRIBUTING.md#up-and-running). Gespielt wird nur mit Maus oder Trackpad.

| | |
|---|---|
| Umsehen | links ziehen oder an den Bildrand fahren |
| Näher heran | Rad, bis zu den Gesichtern |
| Drehen | rechts ziehen |
| Bauen | Bauband unten, oder auf eine freie Stelle klicken |
| Abbrechen | rechts klicken |

Mehr steht in der [Bedienung](docs/BEDIENUNG.md).

**Mac:** Das Programm ist nicht von Apple beglaubigt. Beim ersten Start gibst du es unter *Systemeinstellungen → Datenschutz & Sicherheit* frei.

## Werkstatt

Die Regeln sind reines Rust, gezeichnet wird mit Godot 4.8. Häuser, Tal und Bewegungen entstehen im Code: Jedes Haus ist Balken für Balken gezimmert, in der Reihenfolge, in der die Leute es bauen.

* [Mitwirken](CONTRIBUTING.md) (englisch)
* [Aufbau](docs/ARCHITEKTUR.md): welche Teile es gibt und warum Godot
* [Spielkonzept](docs/SPIELKONZEPT.md): Waren, Häuser, Ränge, Zahlen
* [Werkzeuge](spiel/WERKZEUGE.md) für schnelle Proben und Bilder
* [Herkunft](docs/ASSETS.md) aller Bilder und Klänge

Fehler und Ideen gern als [Issue](https://github.com/mxzinke/auenwacht/issues), auf Deutsch oder Englisch. Der Code steht unter der [MIT-Lizenz](LICENSE).
