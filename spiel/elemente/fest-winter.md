# Weihnachtsmarkt

## Was es ist
Drei Tage lang steht auf dem Platz eine echte Tanne aus dem eigenen Wald mit Äpfeln, Strohsternen und Kerzen, daneben zwei Bretterbuden mit Glühwein und Brot, und die Marktstände tragen Tannengrün. Alles wird geholt, aufgebaut und wieder heimgetragen. Ohne Marktplatz steht dasselbe auf der Wiese um ein Feuer.
Umfasst: `Zier::{Tannenbaum, Festtanne, Bude, Budenschmuck}`, `Festding::{Tanne, Bude}`, `Festlast::Tanne`, `Festzeit::Weihnacht`, `festplatz.rs`, `festbau.rs`.

## Wo im Code
- Form: `zimmerei/src/festzeit.rs`, `tanne`, `bude`, `budenschmuck`, dazu `strohstern`, `haengestern`, `girlande`, `tannenseil`, `tannenrolle`, `sternkorb`. Die Bude deckt `dach::deckung`, die Maße des Standes gibt `markt::masse`.
- Ablauf: `regeln/src/festbau.rs`. `hole_tanne` und `festtanne_auf` (fällen, schultern), `festgriff` (wer was als Nächstes tut), `festheben` (aufrichten und umlegen), `trage_heim`. Wer kommt: `weihnachtsmarkt`, `budendienst`, `vor_der_tanne` und `feiern` in `fest.rs`.
- Wo niemand durchläuft: `festgestelle` (Theke, Zweige) und `Aufbau::bretterwaende` (Rückwand und eine Seite der Bude, die andere ist der Eingang, in der Form genauso).
- Bild: `bild/src/festplatz.rs`. `lastbild` (was in den Händen liegt), `wiegt` (Baum und Lichterketten im Wind), `kerzen_an` (wie viele brennen), `am_boden` (Zweige liegen auf). `aufbau.rs` stellt es hin, dampft und leuchtet.
- Stoff: Zweige in `baum.gdshaderinc` und `pflanze.gdshader`, dort auch der Schein der Kerzen auf den Nadeln (`liegt.z`), Flammen in `kerzen.gdshader`.

## Weitere Art hinzufügen
Neues Festding: Eintrag in `Festding`, eine Zeile in `lasten`, `muehe` und `haende` (`festbau.rs`), eine Form in `zimmerei` und die Zeile in `festplatz.rs`, die beides verbindet. Eine zweite Ware in der Bude ist ein Zweig bei `let wein = saat % 2` in `bude`. Schmuck am Baum hängt in `tanne` an denselben Zweigen wie die Äpfel.

## Ansichten
```
holen    | weih-holen | ohne; warte 5; nah 584 7 60 .3
richtet  | weih-baut  | ohne; warte 2200; sicht -46.6 -55 250 9 .3 1.5
bude     | weih-tag   | ohne; warte 60; sicht -38.7 -55.7 -34 7 .25 1.5
stand    | weih-tag   | ohne; warte 60; sicht -47.8 -46.8 60 8 .3 1.2
abend    | weih-abend | ohne; warte 60; sicht -46.4 -55.7 250 11 .3 2.5
spiel    | weih-abend | ohne; warte 60; sicht -42.6 -52.8 20 45 .8
sturm    | weih-abend | ohne; schnee .8 1; wind 2.4 60; warte 120; sicht -46.4 -55.7 250 11 .3 2.5
wiese    | weih-wiese | ohne; warte 60; sicht 3 0 20 22 .5
```
`weih-abbau` zeigt das Umlegen am Morgen danach, `weih-nacht` das Löschen der Kerzen. Alle Stände macht `festbild` (`WERKZEUGE.md`), die Befehle stehen in `briefe/staende/LIES.md`.

## Bewegung
Die Tanne fällt, wird gebunden getragen (Zweige am Stamm), liegend geschmückt und von bis zu vieren aufgerichtet. Stehend wiegt sie sich im Wind, mit ihr Äpfel, Sterne und Kerzen. Lichterketten schwingen, ihr Schein am Boden geht mit. Girlanden, Sterne und Herzen pendeln, Flammen neigen sich. Über dem Kessel steht wenig Dampf. Zwischen 22.36 und 23.24 Uhr geht eine Kerze nach der anderen aus.

## Zusammenspiel
| | Antwort | Ansicht |
|---|---|---|
| Wetter | Schnee liegt auf Zweigen, Schindeln, Girlanden und Lampen. Im Sturm und Regen bläst es einen Teil der Kerzen aus | bude, sturm |
| Wind | Baum, Ketten, Girlanden, Sterne und Flammen, alle in dieselbe Richtung | sturm |
| Jahreszeit | vom letzten Herbsttag bis zum zweiten Wintertag, sonst nie (`tests/jahreszeiten.rs`) | holen, bude |
| Uhrzeit | Kerzen und Laternen ab der Dämmerung, am Abend Tanz, nachts gelöscht | abend, spiel |
| Nachbarn | Verkäufer hinter der Theke, Kunden davor, niemand läuft durch die Bude. Der Schmuck folgt der Höhe jedes Standes. Nach dem Fest kommt die Tanne zum Holzfäller | bude, stand |

Kosten, `passe` am Abend in 2560x1664 mit Blick auf Tanne und Bude, »Chip« je Bild: alt 213,4 und 211,7 ms, neu 224,2, 214,0 und 206,6 ms, also im Rauschen. Aus Spielhöhe (nur Summe der Schritte, stark gestört): alt 135,6 und 141,0, neu 137,0, 146,8 und 144,1 ms.

## Offen
- Im Stand `weih-tag` ist die Bude bei -46.6 | -43.5 so eng umstellt, dass der Verkäufer nur hineinkommt, weil im Wegenetz Rückwand oder Seitenwand nachgeben. Dort kann also noch jemand durch Bretter laufen. Vorschlag: vor dem Aufbau eine Drehung suchen, bei der die offene Seite frei liegt.
- Das Fällen selbst ist kaum zu sehen, der Holzfäller steht dabei unter den Zweigen der Nachbarbäume. Vorschlag: `festtanne` sucht einen Baum am Waldrand.
- Ein Mann allein trägt die ganze Tanne. Vorschlag: ein zweiter an der Spitze.
- Nach dem Abbau trägt der Mann eine grüne Tanne fort, eben am Boden lag noch Schnee darauf. Der Grund ist nicht gesucht.
