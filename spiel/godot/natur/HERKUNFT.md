# Herkunft der Naturbilder

Die neun PNGs in diesem Ordner sind eigene, für Auenwacht entworfene Texturen mit jeweils 1024 × 1024 Pixeln. Die Skripte [pinsel.py](../../landschaft/pinsel.py) und [reisig.py](../../landschaft/reisig.py) zeichnen sie aus geometrischen Pinselstrichen und periodischen Zufallsfeldern mit festen Startwerten. Vorlagen aus dem Musterordner dienten zum Farb- und Bildvergleich. Sie sind in den Texturen nicht enthalten. Es wurden keine fremden Bilder, Modelle oder Aufnahmen übernommen.

| Datei | Inhalt |
| --- | --- |
| wiese.png | Grashalme und helle, trockene Flecken |
| erde.png | Verdichteter Weg mit eingestreuten Steinchen |
| kies.png | Kantige Steine für Ufer, Fels und Geröll |
| pflaster.png | Versetzte Steine mit abgeschrägten Kanten und Fugen |
| borke.png | Längsfasern mit dunklen Rissen |
| blatt.png | Freigestellte Kronen und Blattbüschel, Gräser, Blumen, Farne, Ähren, Schilf, Seerosen und Kohl |
| reisig.png | Buchen-, Eichen-, Birkenreisig und Nadelzweige mit Masken für Deckung, Licht und Raureif. Der Alphakanal enthält die durchbrochene Krone für den Schatten und links oben 64 × 64 Pixel kachelbares blaues Rauschen für die Kameradurchsicht und den Wechsel der Baumformen. |
| streu.png | Masken für helle Blüten, Herbstlaub mit Blattadern und zwei gegenläufige Schrittfolgen |
| windbild.png | Vier kachelbare Datenkanäle für Wolken, Materialwechsel, Wasser und feine Störungen |

Zum Neuaufbau dienen `python3 spiel/landschaft/pinsel.py` und `python3 spiel/landschaft/reisig.py` mit NumPy und Pillow. Verwendet wurden Python 3.12, NumPy 2.5.5 und Pillow 13.0.0. Die PNGs sind für den Spielbetrieb fertig. Godot liest die kleineren Bildstufen über die zugehörigen Importdateien ein.

Die Formen für Bäume, Wurzeln, Stümpfe, Feldpflanzen, Unterholz und Felsen entstehen zur Laufzeit in [form.rs](../../landschaft/src/form.rs), [wald.rs](../../landschaft/src/wald.rs) und [kraut.rs](../../landschaft/src/kraut.rs). Die Karten für Wege, Baufelder und Bodenschatten entstehen aus dem Spielstand.
