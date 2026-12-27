# Backstube

## Was es ist
Ein gemauerter Kuppelofen im Freien, davor ein Ziegeldach auf Pfosten für den Bäcker, darunter Tisch, Mehlsäcke und Brotkörbe. Er holt den Sack an den Tisch, formt drei Laibe, schießt sie mit dem Schieber ein, wartet, holt sie braun heraus und kippt sie in die Körbe.
Umfasst: `Art::Backstube`, `Haltung::{Kneten, Einschiessen, Ausbacken, Aufnehmen, Abschieben}`, `Geraet::{schieber, schieberbrot, teig, teiglinge, laib_roh}`.

## Wo im Code
| Datei | Was |
|---|---|
| `zimmerei/src/gewerbe.rs` | `backstube` mit den Teilen `kuppel` (Steinlagen, Ziegelband, Kappe), `backofen` (Gewölbe, Boden, Stirnwand), `ofenbogen` (Keilsteine, Schlussstein, Ruß), `ofengeraet` (was an der Kuppel lehnt). Plätze: `mehl`, `tisch`, `ofen`, `brot`, `schieber` |
| `regeln/src/werk.rs` | `griffe`: der ganze Ablauf. `MEHLPLATZ`, `BACKGANG`: wo er steht. `ertrag`: das Brot liegt in den Körben, danach geht der Schieber an den Pfosten zurück |
| `bild/src/gewerk.rs` | `Backwerk`: Teig, Laibe auf Tisch und Ofenboden, leere Körbe, fallende Brote, Glut. `entnommen`: wann der Sack vom Stapel ist |
| `bild/src/leute/handgriffe.rs` | was er in den Händen hat, `am_schieber`, `nur_bis` (wie tief er sich mit einer Last bückt) |
| `bild/src/wirkung.rs` | Funken im Ofen, Mehlstaub am Tisch |
| `bewegung/arbeit.py` | die Clips `formen`, `aufnehmen`, `einschiessen`, `ausbacken`, `abschieben` |

Gemeinsam genutzt:
- `haus.gdshader`: Bruchstein in `Werk::geschuettet` bleibt schneefrei, weil er warm ist. Das trifft nur die Kuppel, sonst schüttet niemand Bruchstein.
- `ding.gdshader`, `gebacken`: von Teig über Stroh zu brauner Kruste. Nur die Laibe hier.
- `nur_bis` und `AUF_DEN_TISCH`: gelten auch für den Korb des Salzers und den Stamm auf dem Sägebock (dessen Wert ist der alte).
- `fleck` in `platz.rs` nimmt die Schwelle, ab der er beim Bauen da ist. Nur Mehl und Asche hier nutzen ihn.
- `gestelle_pruefen` in `regeln/src/wunsch.rs`: Die Festbühne trägt erst, wenn niemand mehr auf ihrem Platz steht. Gefunden, weil der Bäcker jetzt anders läuft und beim Fest einer beim letzten Nagel aufs Podest sprang.

## Weitere Art hinzufügen
- Neues am Ofen bekommt eine Schwelle nach dem, worauf es liegt: Kuppel 0,45, Gewölbe 0,705, Bogen danach, Hausrat ab 0,93. Sonst schwebt es beim Bauen.
- Noch ein Gerät am Ofen: eine Zeile in `OFENGERAET` (Seite, Länge, was), für eine neue Form dazu ein Zweig in `ofengeraet`.
- Andere Zahl von Laiben: `LAIBE` in `handgriffe.rs`, `Backwerk` und die Clips in `bewegung/arbeit.py` zusammen.
- Nach jeder Änderung an `griffe` die Zeit in `dauer - 32.` nachziehen, sonst backt er mehr oder weniger als vorher.

## Ansichten
```
ofen      | salzerei | uhr 1 11 1; trocken; warte 12; am 810 0 1.2 0 3 .15 1.4
platz     | salzerei | uhr 1 11 1; trocken; warte 12; am 810 0 1 20 9 .35 1.2
hinten    | salzerei | uhr 1 11 1; trocken; warte 12; am 810 0.3 -1.3 170 4.5 .5 3
hoehe     | salzerei | uhr 1 11 1; trocken; warte 12; am 810 0 0 20 35 .7
nacht     | salzerei | uhr 3 3 2; trocken; bis jemand Einschiessen 900; uhr 3 14.5 2; trocken; bis jemand Abschieben 400; lauf 170; warte 160; am 810 0 1 30 12 .4 1.4
frueh     | stadt    | uhr 1 23 1; trocken; bis jemand Einschiessen 500; warte 40; am 419 0 1 30 11 .4 1.4
schnee    | salzerei | uhr 3 8 1; schneefall; warte 60; bis jemand Einschiessen 900; zeichne 1; warte 200; am 810 0 0 200 10 .45 2
regen     | salzerei | uhr 1 8 1; regen; warte 60; zeichne 1; warte 100; am 810 0.3 -1.3 170 6 .6 3
```

Den Ablauf zeigt `live 'stand salzerei; ohne; trocken; warte 2; werkstatt 810 56 .4 4.6 .42 PFAD 12 0.3 2.9'` als Bildreihe, ein Durchgang vom Mehlsack bis zum Schieber am Pfosten. Den Sack sieht man mit `… werkstatt 810 3.6 .1 3.6 .4 PFAD 42 -1.1 2.6`.

## Bewegung
- Ein Durchgang dauert rund 55 s: Sack heben und auf den Tisch 3, formen 17, um den Tisch und aufladen 7, einschießen 4, backen 6, herausholen 4, abkippen 4, Schieber zurück und wieder zum Mehl.
- Im Ofen gehen die Laibe auf und werden braun. Solange gebacken wird, brennt die Flamme, danach sinkt sie zu Glut und ist nach einigen Minuten aus.
- Funken steigen im Ofen, aus dem Kamin zieht Rauch mit dem Wind. Beim Leeren des Sacks staubt Mehl.
- Still mit Absicht: Brennholz, Geräte an der Kuppel, leere Körbe.

Kosten: 11998 Dreiecke nah (vorher 9987, die Schmiede hat 13291), 1009 fern (949). Kein Durchgang, kein Schatten und kein Knoten mehr. Mit `passe` nicht gemessen.

Brot über 200000 Schritte in sechs Ständen (fett, hand, kirche-fertig, salzerei, stadt, winter): 36, 38, 196, 130, 156, 54, vorher 32, 44, 174, 130, 146, 54. Bei immer vollem Mehl dauert ein Durchgang 1 bis 3 s länger als vorher.

## Zusammenspiel
| | Antwort | Ansicht |
|---|---|---|
| Wetter | Die warme Kuppel bleibt schneefrei, nur auf Ziegelband und Kamin liegt Schnee. Tisch, Holz und Körbe stehen trocken unter dem Dach | schnee, regen |
| Wind | Der Rauch folgt ihm wie jeder andere, das Schild schwingt | schnee |
| Jahreszeit | keine eigene, gebacken wird das ganze Jahr | zustaende |
| Uhrzeit | Nachts leuchtet die Glut Bogen, Boden und Holz an, die Laterne am rechten Pfosten brennt | nacht |
| Nachbarn | Mehl bringen die Träger nach hinten links, Brot holen sie vorn rechts | platz |

## Offen
- Körbe: Drei Brote fallen in zwei Körbe, danach sind beide randvoll. Das kommt vom Rezept (2 Körbe Brot). Vorschlag: vier Laibe mehr auf dem Schieber oder ein zweiter Schub, dafür neue Clips.
- Brennholz: Niemand legt nach, die Flamme kommt von selbst. Vorschlag: ein Handgriff vor dem Kneten, die Knetzeit dafür kürzen.
- Ofentür: Es gibt keine, nachts steht das Loch offen.
- Mehlstaub: im Standbild gesehen, seinen Verlauf in bewegtem Bild nicht. `live` lässt kurze Teilchen verblassen, bevor es knipst.
- Vorplatz: Der Ochsenkarren hält zum Teil auf der steinernen Einfassung. Das liegt an den Halteplätzen der Fuhren, nicht an der Backstube.
- Erstes Brot: In den gemessenen Ständen stand der Bäcker gegen 6 Uhr am Ofen, nicht ab 4.
- Die Fernstufe wurde nur aus Spielhöhe angesehen.
