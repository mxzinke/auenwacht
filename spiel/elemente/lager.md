# Lager und Lagerplätze

## Was es ist
Eine offene Halle auf einem Steinboden, links und rechts Regale voller Ware, in der Mitte der Stapel Stämme, in beiden Giebeln eine blaue Luke, vorn mit Kranbalken und schwingendem Seil. Dazu alle Haufen im Freien: am Markt, vor Betrieben und an Baustellen, bei Regen und Schnee unter Planen. Der Keller ist das zweite Lager: ein Gewölbe unter Rasen.
Umfasst: `Art::{Lager, Keller}`, alle Haufen aus `Ware::*`, planen.rs. Die Formen der einzelnen Waren gehören zu geraete-waren.

## Wo im Code
| Datei | Was |
|---|---|
| `zimmerei/src/hof.rs` | `hof` (Halle), `lager` (Regale, Boden, Leiter), `luke` und `kran` in den Giebeln |
| `zimmerei/src/fachwerk.rs` | `bretterwand` (nur Bretter), `brettergiebel` (dazu Fenster und Blumen) |
| `zimmerei/src/werk.rs` | `Werk::pendel`: Was darin gebaut wird, hängt an einem Punkt und schwingt |
| `zimmerei/src/wehr.rs` | Keller: `baue`, Rasen `boeschung` |
| `bild/src/haeuser/waren.rs` | `Waren::zeige` legt jede Ware hin, `eingeraeumt`, `fachhoehe`, `im_fach` füllen die Regale, `in_reihe`, `haufenhoehe` die Haufen |
| `bild/src/haeuser/planen.rs` | `empfindlich` (Tabelle), `tuch` (Form), `ueber` (Maß nach dem Haufen) |
| `regeln/src/bauen/art.rs`, `setzen.rs` | `Art::planiert`, `Welt::ebne`: Boden unter Markt und Lager wird eben gegraben |
| `regeln/src/bauen.rs` | `stapel`, `REIHE`: wo auf dem Markt welche Ware liegt. Langes ans Ende, neben die Bretter nichts mit Plane |
| `regeln/src/platz.rs` | `RAMPE`, `an_die_rampe`: wo die Träger absetzen |

Gemeinsam genutzt: `Werk::pendel` belegt im Hausshader `UV.x` 1900 bis 1950. Wer dort eine Marke ab 1800 abfragt, muss den Zweig des Pendels davor lassen. `Art::planiert` gilt auch beim Laden, alte Lager am Hang stehen danach eben. `Welt::ebne` gräbt nie tiefer als 0,65 m über den See.

## Weitere Art hinzufügen
- Neue Ware: Form in `warenbild`, Menge je Fach in `fachhoehe`, Heimatregal in `eingeraeumt` (`heim`), Lage in `in_reihe`.
- Verdirbt sie im Nassen: ein Wort mehr in `empfindlich`, die Plane misst sich selbst.
- Noch etwas, das am Seil hängt: `w.pendel(aufhaengepunkt, |w| …)`, alles darin aus `Tuch`.
- Noch ein Haus mit offenem Steinboden: ein Wort in `Art::planiert`.

## Ansichten
```
spiel     | lager-voll | uhr 1 11 1; trocken; warte 5; am 1773 0 0 20 40 .7
vorn      | lager-voll | uhr 1 11 1; trocken; warte 5; am 1773 0 2 25 11 .2 2.5
regale    | lager-voll | uhr 1 14 1; trocken; warte 5; am 1773 0 -5 170 7 .3 1
hang      | stand3     | uhr 1 11 1; trocken; warte 5; am 2 0 5 0 9 .25 2
flaute    | b4-tag60   | uhr 1 14 1; trocken; wind .1 90; warte 5; am 1773 0 4.5 30 8 .2 3.4
sturm     | b4-tag60   | uhr 1 14 1; trocken; wind 2.2 90; warte 5; am 1773 0 4.5 30 8 .2 3.4
nacht     | b4-tag60   | uhr 1 22.5 1; trocken; warte 8; am 1773 0 2 25 14 .25 2
trocken   | lager-voll | uhr 1 8 1; trocken; warte 5; am 471 10.5 6 60 5 .7
regen     | lager-voll | uhr 1 8 1; regen; warte 8; am 471 10.5 6 60 5 .7
schnee    | lager-voll | uhr 3 14 1; schneefall; warte 8; am 471 3 9.8 -160 4 .8
keller    | b4-tag60   | uhr 1 14 1; trocken; warte 5; am 797 0 0 -40 10 .3 1
bogen     | stand3     | uhr 1 14 1; trocken; warte 5; am 562 0 0 0 5 .3 1
```

Der Stand `lager-voll` hat jede Ware im Lager 1773 und auf dem Markt 471. So entsteht er, im Ordner der Stände:
```
python3 -c "
import json; w=json.load(open('b4-tag60.json')); b={x['id']:x for x in w['bauten']}
b[471]['lager']=[6]*4+[4]*15; b[1318]['lager']=[30,30,30,40]+[0]*15
b[1773]['lager']=[10,8,8,12,8,8,6,6,6,8,8,6,6,6,8,8,6,8,6]; json.dump(w,open('lager-voll.json','w'))"
```

## Bewegung
- Seil mit Block und Haken: schwingt im Wind um das Rad und stellt sich schräg, bei Flaute hängt es fast still. Rechnet der Hausshader.
- Planen: Wenn Regen oder Schnee fällt, zieht sich über jeden Haufen eine, von einer Seite zur anderen, einer nach dem anderen in rund vier Sekunden. Danach gehen sie ebenso wieder ab. Springt die Uhr (Laden, `regen`, `trocken`), liegen sie gleich fertig da. Der Saum schlägt im Wind, wo kein Stein liegt.
- Regale und Haufen: füllen und leeren sich Stück für Stück, jede Ware behält ihr Fach.
- Still mit Absicht: Luke und Rad. Niemand zieht am Kran.

Kosten auf dem vollen Markt bei Regen: 8 160 Dreiecke und 2 Aufrufe mehr im Bild (von 115 000 in Waren). Trocken sind die Planen unsichtbar. Die Zweige in beiden Shadern kosten nichts Messbares: Markt bei Regen in 2560x1664, Chip 164,0 und 163,7 ms gegen 167,9 ms mit den alten Shadern.

## Zusammenspiel
| | Antwort | Ansicht |
|---|---|---|
| Wetter | Unter Dach bleibt alles trocken. Im Freien liegen Korn, Mehl, Brot, Salz, Tuch, Wolle, Werkzeug und Waffen unter Planen, die nass und weiß werden. Holz, Stein, Fässer und Fisch werden selbst nass und weiß | regen, schnee |
| Wind | Seil und Saum der Planen | flaute, sturm |
| Jahreszeit | Garben und Kohl liegen nur im Herbst auf dem Markt, sonst Säcke und Fässer. Schnee auf Dach und Kranbalken | schnee |
| Uhrzeit | Die Laterne am vorderen Pfosten brennt abends hell und nachts halb | nacht |
| Nachbarn | Der Boden wird eben gegraben, vier Meter weit läuft er aus, nie unter ein Nachbarhaus | hang |

## Offen
- Rampe des Lagers: Der Träger setzt seine Last 1,7 m vor der Halle ab, dort verschwindet sie und liegt im selben Augenblick im Regal. Vorschlag: ein Weg durch die Halle bis ans Fach. Dafür müssen die Regale in die Wegekarte.
- Planen ziehen sich von selbst auf. Vorschlag: Wer gerade nichts trägt und nahe ist, greift nach dem Saum.
- Verlorenes auf dem Weg, die Beute der Banden und die Ware für den Herrn vor der Burg bekommen keine Plane.
- Keller im Schnee: Rund um den Luftschacht bleibt der Rasen in eckigen Zacken grün, weil »unter Dach« je Ecke der Form gilt (`vorrat::gedeckt`). Vorschlag: den Rasen davon ausnehmen.
- Rasen des Kellers: aus drei Metern sieht man die Dreiecke im Gegenlicht.
- `auch_kennern_raet_er_eins_nach_dem_andern` (`bild/src/folgsam.rs`) gilt nicht in jedem Tal: vor dieser Änderung wichen von zwölf Tälern 5, 6 und 11 ab, jetzt 1, 3, 4, 6 und 9. Die Probe spielt deshalb Tal 2 statt 3. Vorschlag: im Rat die Ursache suchen.
