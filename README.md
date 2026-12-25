# Auenwacht

**Ein mittelalterliches Aufbauspiel in einem gemalten Tal.** Eine alte Burg, sechs Familien und ein Lager, in dem das Brennholz zur Neige geht. Daraus wird ein Hofdorf, ein Marktflecken und mit etwas Geschick eine Stadt.

![Das Dorf unter der Burg](docs/bilder/burg.jpg)

*A medieval settlement builder. The game speaks German; [the contributor guide](CONTRIBUTING.md) is in English.*

Version 0.7 ist ein Neubau und noch in Arbeit. Die alte Fassung für den Browser bleibt als [Version 0.6](https://github.com/mxzinke/auenwacht/releases/tag/v0.6.0) erhalten.

## Was hier anders ist

* **Nichts wird gezaubert.** Jeder Stamm wird gefällt, getragen, gesägt und verbaut. Fürs Brot siehst du Schnitter, Müller und Bäcker bei der Arbeit.
* **Die Leute haben ein Leben.** Sie holen Wasser, sitzen am Brunnen, feiern, trauern und werden krank. Klick jemanden an, und du weißt, wer es ist.
* **Das Dorf denkt mit.** Freie Stellen besetzt es selbst. Du bestimmst, wo gebaut wird und was wichtig ist.
* **Das Land verrät etwas.** Schon vor dem ersten Spatenstich sieht man, wo Erz liegen könnte. Ob die Ader taugt, zeigt der Schürfer.
* **Wege entstehen, wo man geht.** Aus dem Trampelpfad machst du eine Straße, wenn es sich lohnt.
* **Die Stadt bekommt ihre Mauer.** Du ziehst den Ring mit der Maus. Erst stehen Palisaden, dann Stein und Wehrgang, nachts gehen die Tore zu.
* **Ein Jahr hat Gewicht.** Der Winter braucht Holz und Vorrat, und der See friert zu. Der Markttag bringt Händler, manche Nacht bringt Räuber.

Das Spiel zeigt Kämpfe mit Blut. Im Menü lässt es sich abschalten.

| | |
|---|---|
| ![Markttag am Brunnen](docs/bilder/markt.jpg) | ![Das Dorf mit Mauer und See](docs/bilder/dorf.jpg) |
| ![Der See friert zu](docs/bilder/winter.jpg) | ![Winterabend](docs/bilder/abend.jpg) |

## Spielen

Für Mac mit Apple-Chip und Linux auf x86-64. Die Pakete stehen unter [Releases](https://github.com/mxzinke/auenwacht/releases). Gespielt wird nur mit Maus oder Trackpad.

| | |
|---|---|
| Umsehen | links ziehen oder an den Bildrand fahren |
| Näher heran | Rad, bis zu den Gesichtern |
| Drehen | rechts ziehen |
| Bauen | Bauband unten, oder auf eine freie Stelle klicken |

Mehr steht in der [Bedienung](docs/BEDIENUNG.md).

**Mac:** Das Programm ist nicht von Apple beglaubigt. Beim ersten Start gibst du es unter *Systemeinstellungen → Datenschutz & Sicherheit* frei.

## Werkstatt

Die Regeln sind reines Rust, gezeichnet wird mit Godot 4.8. Häuser, Tal und Bewegungen entstehen im Code.

* [Mitwirken](CONTRIBUTING.md) (englisch)
* [Aufbau](docs/ARCHITEKTUR.md): welche Teile es gibt und warum Godot
* [Spielkonzept](docs/SPIELKONZEPT.md): Waren, Häuser, Ränge, Zahlen
* [Fahrplan](docs/FAHRPLAN.md): was fertig ist und was fehlt
* [Herkunft](docs/ASSETS.md) aller Bilder und Klänge

Fehler und Ideen gern als [Issue](https://github.com/mxzinke/auenwacht/issues), auf Deutsch oder Englisch.
