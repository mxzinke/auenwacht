# Herkunft der Tafelgrafik

Die Bildmotive sind Eigenentwürfe für Auenwacht. Die Malvorlagen entstanden mit dem Bildgenerator von OpenAI. Die Einzelgrafiken wurden freigestellt, gesetzt und für die Spielgrößen geprüft.

| Gruppe | Gestaltung und Herkunft |
|---|---|
| ware | Gemalte Waren aus der [Warenliste](../../regeln/src/lib.rs), mit eigenen Formen für Säcke, Fass und Barren. |
| knopf | Gemalte Geräte und Gegenstände, dazu eigens gezeichnete Bedienzeichen mit Lichtkante. |
| rahmen | Gemalte Eiche, Pergament und blauer Anstrich, ergänzt um gezeichnete Balken und Sprechfläche. Die Schnittkanten stehen in rahmen.json. |
| bau | 32 gemalte Miniaturen von Grundhäusern, Anbauten, Befestigungen und Weg. |
| grund | Eigene gemalte Alltagssymbole, für Bier, Tuch und Fest dieselben Motive wie in den anderen Gruppen. |
| lage | Gezeichnete runde Zeichen mit eigenen Bildmotiven, Farbringen und Sperrstrichen. |
| zeit | Gemaltes Zifferblatt und Jahreszeiten, gezeichneter Zeiger mit Drehpunkt bei (128, 128). |
| rang | Fünf gemalte und einzeln maskierte Wappen mit Eichenblatt, Ähren, Haus, Waage und Burg. |
| Stadtkirche | Eigene Zeichnungen: `bau/stadtkirche`, `bau/kirche_*` für die sechs Teile, `ware/glas` und das Wappen mit dem Adler `rang/reichsstadt`. |
| Gästehaus | bau/gaestehaus: Bild des eigenen Modells mit zimmerei/schau/zeichen.py. |
| Baumeister | bau/zierde0 bis 2: Bilder der eigenen Dachzier, `cargo run --example glb -- schmuck` in zimmerei, dann schau/zeichen.py. |
| zeiger | Gemalte Handschuhe und Werkzeuge mit zusätzlicher Kontur, dazu ein gezeichnetes Verbotszeichen. Die Größen stehen als _32 und _64 im Namen. |
| Straßen | bau/kiesweg, bau/pflaster, bau/hauptstrasse, grund/strasse: das Wegbild mit den eigenen Bodenbildern aus natur/ belegt. grund/matsch, knopf/schuh, knopf/karre: per Skript gezeichnet. |
| Eiszapfen | grund/eiszapfen: per Skript gemalt (werkzeug/eiszapfen.py). |
| Truhe | knopf/truhe: per Skript gemalt (werkzeug/truhe.py), die Münzen darin sind ware/taler. |
| Wappen der Herren | grund/wappen0 bis wappen2: per Skript gemalt (werkzeug/wappen.py). |
| Wappen der Nachbarn, Rottenzeichen | keine Dateien: Das Spiel malt sie beim Laden selbst (zimmerei/src/heraldik.rs). |
| Anwendungssymbol | bild.png und bild.icns: Wappen mit Burg, Fluss und Fachwerkhaus, Malvorlage ebenfalls aus dem Bildgenerator von OpenAI. |
| gesicht | 35 gemalte Bildnisse: je acht Männer und Frauen, sechs Kinder, vier Händler, sechs Fremde, Räuber, Dieb und Wache. Kleidung und Kopfbedeckung folgen den Figuren im Dorf. |
| Zuchtbulle | gesicht/bulle, gesicht/kalb: Aufnahmen aus dem Spiel, geglättet und in den Rahmen der Bildnisse gesetzt. |
| schrift | [Alegreya](https://github.com/google/fonts/tree/main/ofl/alegreya) von The Alegreya Project Authors und [Source Sans 3](https://github.com/google/fonts/tree/main/ofl/sourcesans3) von Adobe. Vollständige variable TTF aus Google Fonts, SIL OFL 1.1. Die Lizenztexte liegen neben den Schriften. |

Aus den gemalten Rahmen abgeleitet: knopf_an (gewählt), knopf_matt (geht gerade nicht), ring_hell und ring_an (um die runden Bildnisse), griff (Messingknauf der Regler). Der Würfel (knopf/wuerfel) ist per Skript gezeichnet.

Das Buch (knopf/buch) ist eine eigene Zeichnung, Vorlage werkzeug/buch.svg.

Am 28.12.2026 mit dem Bildgenerator von OpenAI neu gemalt, damit alles aus einem Guss ist: die Kirche in allen Bauabschnitten, Glockenturm, Marktkreuz, Brunnenhaus, Gästehaus, Eckturm, Pflaster, Kiesweg, Hauptstraße und die drei Zierden (bau), strasse_weg, schuh, rechts, musik, laden und speichern (knopf), steigt, faellt, keindach, hunger, stolz und gesund (grund).

Ring, Palisade und Ausbau (knopf/ring, knopf/ausbau, bau/palisade) sind per Skript aus den vorhandenen gemalten Symbolen zusammengesetzt.

Die rote Tafel für Gefahr (rahmen/schild_rot) ist der blaue Anstrich in Rot, die Schriftrolle (knopf/nachlese) die gemalte Rolle aus knopf/wunsch mit Zeilen statt Haus.
