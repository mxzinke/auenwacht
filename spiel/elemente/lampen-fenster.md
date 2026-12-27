# Lampen und Fenster

## Was es ist
Eiserne Laternen mit Hornscheiben und einer Kerze darin, an Straßen, Höfen, Toren und in der Hand der Wache, dazu die Fenster, hinter denen abends Licht brennt, die Lichterketten und die Kerzen am Weihnachtsbaum. Offenes Feuer (Fackel, Feuerkorb, Lagerfeuer, Herd) gehört zum Element Feuer und Rauch.
Umfasst: `Zierde::{Laterne, Kette}`, `Zier::{Laterne, Lichterkette, Kettenseil, Kettenkorb}`, `Zeug::Laterne`, `Geraet::laterne`, `Staub::Falter`, `lampen.rs`, `glas.gdshader`, `schein.gdshader`, `kerzen.gdshader`.

## Wo im Code
- Form: `lampe()` und `laternenkorb()` in `zimmerei/src/dorf.rs`, die Straßenlaterne am Haken in `zimmerei/src/zier.rs`. `lampe()` steht in `eigen`, sonst drückt `schmiege` sie in engen Gassen flach in die Wand. Dasselbe gilt für das steinerne Erdgeschoss des Wirtshauses mit seinen Bogenfenstern.
- Scheibe, Kerze, Fensterglas: `glas.gdshader`. `licht` ist das Fenster, `laterne` die Laterne am selben Haus.
- Schimmer: `schein.rs` und `schein.gdshader`, ein Fleck je Fenster und je Laterne.
- Licht auf Boden und Wand: `lampen.rs` sammelt alle Lampen und macht daraus die Lichtkarte. `melde` für jede, `kerze` lässt sie zittern und lockt Falter an, `haengt` lässt sie schaukeln.
- Wann: je Haus die Tabelle `(wach, laterne)` in `haeuser.rs`, Straße in `aufbau.rs`, Hof in `hof.rs`, Wache in `leute/laternen.rs`. Wer zuerst dran ist, sagt `angezuendet`.
- Falter: `wirkung.rs`, Flug in `flug.gdshader`, Gestalt in `stieben.gdshader`.
- Regeln: `nacht.rs` sagt den Dieben, welche Häuser hell sind. Nachts dunkle Werkstätten dürfen auch im Bild keine Laterne haben.

## Weitere Art hinzufügen
Wie hell ein Haus nachts bleibt: eine Zeile in `(wach, laterne)`. Eine neue Laterne: `laternenkorb(w, p)` in die Form, `formen::laterne(knoten, ort, flamme, weit)` für ihr Licht, `lampen::haengt`, wenn sie am Haken hängt. Danach `nah`, `nacht` und `sturm` ansehen.

## Ansichten
```
nah        | strasse | uhr 1 22 1; trocken; warte 12; sicht 24.5 -48 265 4 .1 1.5; zeichne 1; warte 40
daemmerung | strasse | uhr 1 19.3 1; trocken; warte 12; sicht 0 0 200 75 .62
nacht      | strasse | uhr 1 1 1; trocken; warte 12; sicht 0 0 200 75 .62
regen      | strasse | regen abend; uhr heute 19; warte 14; sicht 24.5 -48 265 6 .2 1.2; zeichne 1; warte 4
schnee     | strasse | uhr 3 18 2; trocken; warte 14; sicht 24.5 -48 265 4 .5 1.2
wache      | strasse | uhr 1 22 1; trocken; warte 12; nah 199 6 30 .3
tor        | ring | uhr 1 22 1; trocken; warte 12; am 1012 0 0 15 11 .25
wirtshaus  | marktag | uhr 1 22 1; trocken; warte 12; am taverne 0 6 20 14 .2 2.5
markt      | feuer-weih | warte 12; sicht -34.6 33.5 200 14 .3 2.5
```
`regen abend` ist der Regen, der bis nach dem Essen bleibt. Reihen fürs Flackern: `zeichne 1; warte 4; foto …`, sonst stehen die Falter. Den Burgbrunnen mit seiner Laterne zeigt nur ein frisches Tal: `tal 1; uhr 1 22 1; trocken; warte 12; sicht 0.5 -4 100 8 .35 1.5`.

## Bewegung
- Die Kerze zittert in Scheibe und Lichtfleck, jede Laterne für sich. Fenster stehen still.
- Laternen am Haken schaukeln: bei Windstille kaum, im Sturm weit und schief. Laternen an Wand, Tor und Pfosten sind fest.
- Falter kreisen um Laternen bis 39 m vor der Kamera, jeder biegt anders ab.

## Zusammenspiel
| | Antwort | Ansicht |
|---|---|---|
| Wetter | Horn hält Regen ab, die Kerze brennt weiter. Schnee liegt auf Dach und Haken. Falter bleiben bei Regen weg | regen, schnee |
| Wind | Hängende Laternen schaukeln, ab 1,1 fliegen keine Falter | regen |
| Jahreszeit | An mit der Dämmerung, im Winter also früher. Falter nur, solange es Mücken gibt. Baum und Ketten zum Weihnachtsmarkt | schnee, markt |
| Uhrzeit | In der Dämmerung ein Licht nach dem anderen, eine Straßenlaterne auch, sobald jemand vorbeigeht. Ab halb zehn gehen die Fenster aus, um eins brennen nur noch wenige, dazu Tor, Burg, Wirtshaus und Wachen | daemmerung, nacht |
| Nachbarn | Licht fällt auf Boden, Wand und Leute. Unter einem dunklen Fenster liegt kein Lichtfleck | wache, nacht |

Kosten, `passe` auf dem Stand strasse um 22 Uhr, Chip je Bild: vorher 79 ms, nachher 76 bis 77 ms, nah und aus Spielhöhe gleich.

## Offen
- Herz in der Tür der Gästekammer: seit dem Umbau der Laternen nicht angesehen, kein Stand hat ein Gästehaus.
- Alle Lampen: kein Schatten, darum scheint eine Laterne durch Palisade und Giebel. Mehr Schatten kosten zu viel. Vorschlag: im Haus eine Seite je Lampe merken, hinter der die Lichtkarte leer bleibt.
- Hängende Laternen: Schimmer und Lichtfleck bleiben beim Schaukeln stehen. Von nah fällt es im Sturm auf. Vorschlag: `schaukelt` auch in `schein.gdshader`.
- Straßenlaternen: wer vorbeigeht, zündet an, ohne die Hand zu heben. Vorschlag: eine Haltung mit Span, zusammen mit dem Element Haltungen.
- Lichterketten hängen im Sturm still.
- `nacht.rs`: Straßenlaternen und die Laterne am Lager halten keine Diebe ab. Das ist eine Spielregel, darum hier nicht geändert.
- Titelbild: zeigt noch die alten Laternen und lauter helle Fenster. Vorschlag: `werkzeug/titelbild` nach dem Einfügen.
