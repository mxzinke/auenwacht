# Erntedank

## Was es ist
An einem Pfosten mit Arm hängt am Seil die Erntekrone aus Ähren, mit Dahlien, Äpfeln und acht Bändern, darunter liegen Garben, Kürbisse, Kohl, Rüben, Äpfel und Brot. Dazu Fasstische mit Krügen, Brot und Käse, Laternen an Pfosten und auf dem Markt drei Lichterketten. Gefeiert wird an den ersten drei Herbsttagen (Tag 9 bis 11).
Umfasst: `Festding::{Krone, Gaben, Tisch, Laterne, Kette}`, `Zier::{Erntekrone, Erntekranz, Erntegaben, Fasstisch, Lichterkette, Kettenseil, Kettenkorb}`

## Wo im Code
- Form: `erntekrone()` (Pfosten, Rollen, Seil), `erntekranz()` (die Krone, wie sie am Boden steht) und `erntegaben()` in `zimmerei/src/festzeit.rs`, Maße dort als `KRONEN…`. Fasstisch und Kette in `fest.rs`, `kuerbis()` in `spuren.rs`, zitternde Ähren `Werk::wiegend`.
- Was dabei liegt: `GABEN` und `ERNTETAFEL` in `bild/src/aufbau.rs`, Dinge aus `geraete.glb`. Jede zweite Gabe ist gespiegelt.
- Bewegung: `krone()`, `gebunden()`, `teil()` in `bild/src/festplatz.rs`. Was die Leute in der Hand haben: `zur_hand()` dort, das Zugseil als `krone` in `godot/leute/seil.gd`.
- Regeln: Plätze in `festplan` (`fest.rs`) und `marktbau`, Arbeitsschritte und Standorte in `regeln/src/festbau.rs` (`HUB`, `hochgezogen`, `festplatz_fuer`, `ablage`). Wer davor stehen bleibt: `vor_der_tanne` in `fest.rs`.

## Weitere Art hinzufügen
Andere Gabe: eine Zeile in `GABEN`, Name aus `geraete.glb`, in der Reihenfolge, in der sie hingelegt wird. Anderes Essen auf dem Tisch: eine Zeile in `ERNTETAFEL`. Andere Blumen: `DAHLIE`. Danach `gaben` und `tisch` ansehen.

## Ansichten
Stände: `cargo run -p regeln --example festbild b1-tag26.json 10 18.2 ernte-markt.json`, ebenso 12.3 (`-markt-bau`), 21 (`-markt-nacht`), 7.1 (`ernte-abbau`), und aus `hof.json` 13.7, 16.4 und 18.2 (`ernte-wiese-bau`, `-tag`, `ernte-wiese`).
```
krone      | ernte-wiese-tag  | trocken; warte 12; sicht 7.6 -16.4 20 4 .15 2
gaben      | ernte-wiese-tag  | trocken; warte 12; sicht 7 -17 20 9 .3 1.2
tisch      | ernte-markt      | trocken; warte 12; sicht 52.3 17.7 300 4 .5 .8
spiel      | ernte-wiese      | warte 12; sicht 1.9 -15 20 22 .55
markt      | ernte-markt      | trocken; warte 12; sicht 49.75 11 40 14 .5 1.5
nacht      | ernte-markt-nacht | warte 12; sicht 48.4 14.8 200 40 .6
sturm      | ernte-markt      | trocken; wind 2.2 90; warte 12; sicht 49.75 10.1 30 7 .3 1.7
pfosten    | ernte-wiese-bau  | warte 2; sicht 7.6 -16.3 340 7 .3 1.5
hoch       | ernte-markt-bau  | warte 60; sicht 49.75 9.8 30 7 .3 1.5
abbau      | ernte-abbau      | warte 2; sicht 49.75 9.8 30 7 .3 1.5
```

## Bewegung
Einer keilt den Pfosten kniend fest, dann wird die Krone darunter am Boden gebunden und am Seil über zwei Rollen hochgezogen. Erst oben fallen die Bänder. Am Morgen danach geht es rückwärts. Im Wind lehnt sie sich weg, pendelt um die Rolle und dreht sich langsam, Ähren zittern, Bänder wehen. Das kleine Stück Seil über ihr schwingt mit. Pfosten, Tische und Gaben stehen still.

## Zusammenspiel
| | Antwort | Ansicht |
|---|---|---|
| Wetter | Regen macht Stroh, Tisch und Essen nass | spiel |
| Wind | Krone pendelt, bei Sturm deutlich, bis etwa 10 Grad | sturm |
| Jahreszeit | nur im Herbst. Der Fasstisch steht bei allen Festen, gedeckt ist er nur zu Erntedank | tisch |
| Uhrzeit | Laternen und Ketten gehen in der Dämmerung an | nacht |
| Nachbarn | Auf dem Markt frei von Bühne, Bank, Marktkreuz und Brotstand. Kinder bleiben vor der Krone stehen und staunen | markt |

Gemeinsames, das sich mit ändert: Kürbisse vor den Türen (`spuren`), Krüge und Plätze der Ketten bei allen Festen, das Keilen kniend an Laterne, Fähnchen und Kranzpfahl.

## Offen
- Die Lichterkette hängt im Sturm still. `wiegt()` in element/fest-winter lässt sie schwingen, das kommt mit dem Einfügen.
- Das Ende einer Kette auf dem Markt hängt im Laub der Linde. Vorschlag: die Kette kürzer bauen, heute ist ihre Länge fest.
- In den Zubern auf dem Markt blühen im Herbst Tulpen (`zuber(.., true)` in `zimmerei/src/platz.rs`). Vorschlag: Astern, wie bei den Zubern an der Straße nach der Jahreszeit.
- An der Bühne hämmert man noch an einer Werkbank, die aus dem Nichts kommt (`Haemmern`). Vorschlag: `Pflastern` oder `Klopfen`.
- Die Bänder hängen bis auf Kopfhöhe, kleine Kinder stehen am Rand mit dem Kopf dazwischen.
- Weil jetzt Leute vor der Krone stehen, wird an diesem Abend etwas weniger getanzt, gemessen über 24 Täler 13 von 100.
- Ganz nah sind Blätter und Äpfel an der Krone kantig.
