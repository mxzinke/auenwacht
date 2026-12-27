# Salzerei

## Was es ist
Eine offene Halle mit einem Salztisch, einem Laketrog und einem Balken, an dem gesalzene Fische am Strick trocknen. Der Salzer trägt einen Korb Fisch an den Tisch, reibt Fisch um Fisch mit Salz ein, wirft ihn in die Lake und schöpft daraus drei Fässchen voll. Gekocht wird hier nichts, darum gibt es weder Rauch noch Dampf.
Umfasst: `Art::Salzerei`, `Spur::Salzkorb`, der Clip `salzen`.

## Wo im Code
| Datei | Was |
|---|---|
| `zimmerei/src/land.rs` | Zweig `Salzerei`: Halle, Tisch, Schale, Balken. `laketonne` (Trog, Platz `lake`), `fisch` (gesalzener Fisch, hängend und im Trog) |
| `zimmerei/src/spuren.rs` | `Salzkorb`: zwei zugebundene Körbe an der Traufe |
| `regeln/src/werk.rs` | `griffe`: der ganze Ablauf. `werkplatz`, `LAKE`, `FAESSCHEN`: wo er steht, `fertig_bei`: wo die Fässchen stehen, wenn er sie wegträgt |
| `bild/src/gewerk.rs` | `Salztisch`: Korb, sieben Fische, drei Fässchen im Takt der Arbeit. `halb` trennt das Fässchen vom Inhalt, `platscht` sagt, wann es spritzt |
| `bild/src/hausrat.rs` | drei Anordnungen von Kisten, Körben, Fässern, reihum je Salzerei im Tal. Die zweite Zahl ist die Höhe des tiefsten Punktes, auch bei Liegendem |
| `bild/src/leute/haltung.rs`, `handgriffe.rs`, `geraete.rs` | welcher Clip, der Korb in den Armen, Salz statt Bier an der Kelle |

Gemeinsam genutzt:
- `Werk::pendel(nr, …)`: Jede Nummer schwingt für sich (`haus.gdshader`). Das Kranseil am Lager hat die 0 und schwingt wie zuvor.
- `Waren::zeige`: Was im Haus am Boden liegt, steht auf dem Hausboden und bleibt trocken. Gilt für Salzerei, Braukeller und Schmiede.

## Weitere Art hinzufügen
- Noch ein Fisch am Balken: eine Zahl mehr in der Liste der Plätze (x). Rechts zwischen 0 und 1,2 bleibt frei, dort geht der Salzer mit dem Kopf durch.
- Andere Zahl von Fischen je Korb: `Salztisch::fische` und die Zeit in `griffe` zusammen, ein Fisch dauert `FISCHZEIT` = zweimal den Clip `salzen`.
- Noch eine Anordnung: eine Liste mehr in `anordnungen`. Danach `ordnung` ansehen, der Trog steht bei -1,28 | 0,4 und die Fässchen um -0,93 | -0,18.

## Ansichten
```
halle     | salzerei      | uhr 1 11 1; trocken; warte 12; am 814 0 0 0 7 .25 1
hinten    | salzerei      | uhr 1 11 1; trocken; warte 12; am 814 0 0 200 5 .35 .7
korb      | salzerei      | warte 420; am 814 -0.6 0.5 145 2.9 .3 .8
salzen    | salzerei      | warte 1120; am 814 -0.7 -0.2 160 1.8 .6 .4
schoepfen | salzerei      | warte 1570; am 814 -0.3 -0.6 160 3 .5 .5
ordnung   | salzerei-drei | uhr 1 11 1; trocken; warte 60; am 902 1.4 -1.7 200 2.6 .25 .2
sturm     | salzerei      | uhr 1 8 1; gewitter; wind 2.2 90; warte 60; am 814 -0.3 -0.2 160 4.5 .35 .7
schnee    | salzerei      | uhr 3 8 1; schneefall; warte 60; am 814 -0.3 -0.2 160 4.5 .35 .7
```

Der Stand `salzerei` ist `hand` mit einer besetzten, belieferten Werkstatt jeder Art, `salzerei-drei` hat daneben zwei mehr für die anderen Anordnungen. So entstehen sie, `S` ist der Ordner der Stände:
```
cargo run --profile schnell -p regeln --example werkstaetten -- $S/hand.json $S/salzerei.json
python3 -c "
import json,copy,sys; S=sys.argv[1]; w=json.load(open(S+'/salzerei.json')); a=[b for b in w['bauten'] if b['id']==814][0]
for i,x in ((901,-19.5),(902,-4.5)):
    b=copy.deepcopy(a); b.update(id=i,ort=[x,60.],revier=[x,60.]); b['lager']=[4*v for v in b['lager']]; w['bauten'].append(b)
w['naechste']=1000; json.dump(w,open(S+'/salzerei-drei.json','w'))" $S
```

## Bewegung
- Ein Durchgang dauert mit Wegen gut eine Minute: Korb heben, an den Tisch, sieben Fische salzen, am Trog 15 s schöpfen, zwei Gänge mit den Fässchen.
- Beim Wurf fliegt der Fisch über die Schale in den Trog, es spritzt. Mit jeder Kelle wird der Trog leerer und ein Fässchen voller.
- Die Fische am Balken schwingen im Wind, jeder für sich. Bei Flaute hängen sie fast still.
- Still mit Absicht: die Lake, der Tisch, die Fische, die schon im Trog liegen.

Kosten: 17 kleine Netze je Salzerei, nur bis 70 m und nur solange gearbeitet wird. Kein Licht, kein Schatten, kein Durchgang mehr.

## Zusammenspiel
| | Antwort | Ansicht |
|---|---|---|
| Wetter | Unter dem Dach bleiben Ware, Tisch und Fässchen trocken und ohne Schnee. Die Körbe an der Traufe sind zugebunden, auf dem Leinen liegt Schnee | sturm, schnee |
| Wind | Die Fische am Balken schwingen stärker und hängen schräg | sturm |
| Jahreszeit | keine eigene, gesalzen wird das ganze Jahr | zustaende |
| Uhrzeit | Abends brennt die Laterne am vorderen Pfosten, nachts ruht die Arbeit | zustaende |
| Nachbarn | Fisch und Salz bringen die Träger nach vorn rechts, Salzfisch holen sie hinten rechts | halle, hinten |

## Offen
- Fässchen und Korb: Die leeren Fässchen stehen mit Beginn der Arbeit neben dem Trog, der leere Korb ist nach dem Schöpfen vom Tisch weg. Niemand bringt oder holt sie. Vorschlag: zwei Handgriffe mehr in `griffe`, die Arbeitszeit dafür kürzen.
- Körbe am Boden: Ein Korb wird getragen, die beiden anderen des Rezepts verschwinden erst mit dem fertigen Salzfisch. Vorschlag: für jeden Korb ein Gang.
- Drittes Fässchen: Der Clip `abfuellen` gießt nur links und rechts, das vordere Fässchen füllt sich, ohne dass die Kelle genau darüber ist. Vorschlag: ein eigener Clip in `spiel/bewegung`.
- Kelle: Nach dem Schöpfen hängt sie ihm am Gürtel, bis er das nächste Gerät nimmt. Das ist bei allen Berufen so.
- Tisch und Trog stehen nicht in der Karte der Wege (`regeln::hof`). Gesehen habe ich niemanden, der hindurchgeht.
- Umfüllen: Aus der Kelle fallen alle fünf Fische eines Fässchens zugleich und schon in ihrer Ordnung, in einer Viertelsekunde. In Zeitlupe sieht man es. Vorschlag: zwei Fische je Kelle.
