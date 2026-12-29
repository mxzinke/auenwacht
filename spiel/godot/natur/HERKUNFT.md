# Herkunft der Naturbilder

Die vierzehn PNGs in diesem Ordner sind eigene, für Auenwacht entworfene Texturen. Die Skripte [pinsel.py](../../landschaft/pinsel.py), [reisig.py](../../landschaft/reisig.py) und [eis.py](../../landschaft/eis.py) zeichnen sie aus geometrischen Pinselstrichen und periodischen Zufallsfeldern mit festen Startwerten. Vorlagen aus dem Musterordner dienten zum Farb- und Bildvergleich. Sie sind in den Texturen nicht enthalten. Es wurden keine fremden Bilder, Modelle oder Aufnahmen übernommen.

| Datei | Inhalt |
| --- | --- |
| wiese.png | Weiche, liegende Grasbüschel. Der Alphakanal enthält die Höhe der Halme. |
| erde.png | Heller, festgetretener Sand mit wenigen Steinchen |
| kies.png | Kantige Steine für Ufer, Fels und Geröll |
| pflaster.png | Große, unregelmäßige Steinplatten. Der Alphakanal enthält die Fugen. |
| pflasterlage.png | Zu jeder Steinplatte derselben Kachel ihre Mitte und ein Zufallswert, damit am Straßenrand jeder Stein ganz liegt oder gar nicht. Beide Bilder malt `landschaft/pinsel.py`. |
| gestein.png | Masken für Schichten, Risse und Flechten auf Fels |
| gesteinshang.png | Neigung der Risse und Platten, aus gestein.png gerechnet |
| feld.png | Vier kachelbare Rauschfelder für Farbwolken, ausgefranste Säume, Blütenteppiche und Wolkenschatten |
| eis.png | Eis auf dem See: Risse, Nummer der Scholle, Luftblasen, Abstand zum Schollenrand (kachelbar) |
| wellen.png | Steigung und Helligkeit kachelbarer Wellen für See, Bach und Pfützen |
| borke.png | Längsfasern mit dunklen Rissen |
| blatt.png | Sechzehn freigestellte Büschel: Laub, Birke, Busch, Fichte, Kiefer, Farn, Gräser, drei Blumen, Ähren, Schilf, Seerose und Kohl (2048 × 2048) |
| hopfen.png | Acht freigestellte Hopfenstücke: zweimal Laub, hängende Triebe, Doldenbüschel, Aprilsprosse, Ackerkraut, abgenommene Ranke und lockeres Laub (2048 × 1024). Malt `landschaft/pinsel.py`. |
| wein.png | Acht freigestellte Weinstücke in derselben Ordnung: zweimal Laub, hängende Ranken, Trauben, Aprilspitzen, Ackerkraut, Schnittholz und lockeres Laub (2048 × 1024). Malt `landschaft/pinsel.py`. |
| reisig.png | Buchen-, Eichen-, Birkenreisig und Nadelzweige mit Masken für Deckung, Licht und Raureif. Der Alphakanal enthält die durchbrochene Krone für den Schatten und links oben 64 × 64 Pixel kachelbares blaues Rauschen. |
| streu.png | Masken für helle Blüten, Herbstlaub mit Blattadern und zwei gegenläufige Schrittfolgen |
| windbild.png | Vier kachelbare Datenkanäle für Wolken, Materialwechsel, Wasser und feine Störungen |

Zum Neuaufbau dienen `python3 spiel/landschaft/pinsel.py`, `python3 spiel/landschaft/reisig.py` und `python3 spiel/landschaft/eis.py` mit NumPy und Pillow. Verwendet wurden Python 3.12, NumPy 2.5.5 und Pillow 13.0.0. Die PNGs sind für den Spielbetrieb fertig. Godot liest die kleineren Bildstufen über die zugehörigen Importdateien ein.

Die Formen für Bäume, Wurzeln, Stümpfe, Feldpflanzen, Unterholz und Felsen entstehen zur Laufzeit in [form.rs](../../landschaft/src/form.rs), [wald.rs](../../landschaft/src/wald.rs) und [kraut.rs](../../landschaft/src/kraut.rs). Die Karten für Wege, Baufelder und Bodenschatten entstehen aus dem Spielstand.
