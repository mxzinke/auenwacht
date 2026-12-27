# Burg: Kern

## Was es ist
Der Burghof mit allem, was darin steht: Halle oder Palas mit Kapelle, gepflasterte Wege vom Tor zur Tür, Brunnen, Vorräte auf Lattenrosten, Unterstände, Kräuterbeete, Wäsche. Die Burg wächst in fünf Stufen (0 bis 4), aus der Holzhalle mit Strohdach wird eine Stadtburg mit Speichern an der Mauer. Mauer, Wehrgang, Tor und Türme stehen in [burg-tuerme.md](burg-tuerme.md).
Umfasst: `Art::{Burg, Palas}`, `Belag::Burghof`

## Wo im Code
- Hof: `zimmerei/src/innenhof.rs`. `DINGE` sagt, was ab welcher Stufe wo steht, `LAGER`, wo Waren liegen, `KRAEUTER`, was in den Beeten wächst. `hof()` baut Wege und Dinge, `boden()` den gestampften Boden.
- Halle, Palas, Kapelle, Speicher: `zimmerei/src/burg.rs` (`halle`, `palas`, `kapelle`, `zwickel`, `wirtschaftsbau`). `PALAS`, `KAPELLE`, `STADEL` sind ihre Plätze. `eingang()` meldet Tür, Stufen und Hofweg an `Bau.treppe` und `Bau.hof`.
- Laufweg durchs Tor zur Tür: `Gang` in `bild/src/tuer.rs`. Die Tür steht nur offen, solange jemand auf den Stufen ist.
- Welche Waren im Hof liegen: `bild/src/haeuser/waren.rs`. Auf `frei` kommt, was keinen eigenen Rost hat, der Rest liegt im Keller.
- Ebener Grund unter der Burg: `Land::burgplatz` in `regeln/src/land.rs`, gilt beim Laden auch für alte Spielstände. Ob schon eben ist, misst es nur innerhalb der Mauer, sonst hebt das erste Laden das Ufer eines nahen Baches (Tal 5052, 36 cm). Boden drumherum: `landschaft/src/boden.rs`.
- Weicher Schneerand auf gestampfter Erde: `Werk::zertreten`, `gedeckt` in `zimmerei/src/lib.rs`, `getreten` in `haus.gdshader`. Gilt auch für die zertretenen Flecken auf der Weide und das Mehl auf dem Backtisch.
- Wäsche im Wind: `Werk::haengt` und der erste Zweig im Vertex-Shader von `haus.gdshader`. Gilt für jede Wäscheleine im Spiel.
- Bogentüren: `bogen` in `burg.rs` mit den Brettern aus `fachwerk::fluegel`. Kirche, Mühle, Markt und Tor benutzen sie mit.

## Weitere Art hinzufügen
- Ein Ding im Hof: eine Zeile ans Ende von `DINGE` (Stufen, `An(Winkel, Abstand)` an der Mauer oder `Bei(x, z, Blick)`, Grundfläche, Bauer). Ans Ende, weil die Nummer die Würfel bestimmt. Der Test `hof_ist_aufgeraeumt` sagt, wenn es in etwas anderem, auf einem Weg oder unter der Treppe zum Wehrgang steht.
- Ein Kraut: eine Funktion in `KRAEUTER`. Ein Platz für Waren: eine Zeile in `LAGER`.
- Aus der Nähe darf Stufe 4 120 000 Dreiecke haben und liegt knapp darunter (Test `burg_waechst_am_selben_ort`).
- Grafikchip in Stufe 4 bei 2560x1664, `passe` je zweimal, vor dem Umbau | danach: aus 36 m 116 bis 124 | 117 bis 124 ms, aus 17 m 99 bis 104 | 102 bis 109 ms.

## Ansichten
```
s0-hof      | b1-tag6  | uhr 1 11 1; trocken; warte 12; am burg 0 4 20 17 .8
s1-hof      | stand1   | uhr 1 11 1; trocken; warte 12; am burg 0 4 20 17 .8
s2-spiel    | b1-tag26 | uhr 1 11 1; trocken; warte 12; am burg 0 0 20 36 .75
s2-hof      | b1-tag26 | uhr 1 11 1; trocken; warte 12; am burg 0 4 20 17 .8
s3-hof      | b4-tag60 | uhr 1 11 1; trocken; warte 12; am burg 0 4 20 17 .8
s4-oben     | stufe4   | uhr 1 11 1; trocken; warte 12; am burg 0 0 0 30 1.5
winter      | winter   | uhr 3 11 2; trocken; warte 40; am burg 1 4 35 17 .75
nacht       | b1-tag26 | uhr 1 23.5 1; trocken; warte 12; am burg 0 4 20 17 .8
wind        | stand1   | uhr 1 11 1; trocken; wind 2.2 0; warte 40; am burg 7.8 -3.3 20 5 .3
```

## Bewegung
- Leute kommen durchs Tor, gehen über den Hof und die Stufen zur Tür. Sie schwingt auf und fällt hinter ihnen zu.
- Wäsche: Jedes Stück schaukelt für sich, im Sturm weit hinaus. Der Schatten bleibt stehen.
- Rauch aus dem Kamin.
- Still stehen mit Absicht: Brunnenhaspel, Karren, Strohpuppe, Schleifstein. Niemand arbeitet daran.

## Zusammenspiel
| | Antwort | Ansicht |
|---|---|---|
| Wetter | Regen macht Hof und Steine dunkel. Schnee liegt auf Dächern, Rosten und Hof. Unter Traufen und Unterständen bleibt es trocken, der Rand läuft weich aus. Im Brunnen liegt keiner | winter |
| Wind | Wäsche | wind |
| Jahreszeit | Blumenkästen blühen und vergehen, Beete liegen unter Schnee | winter |
| Uhrzeit | Fenster leuchten, Laternen brennen an Halle, Kapelle und Speichern | nacht |
| Nachbarn | Der Hof liegt eben, der Hang läuft vor der Mauer aus, die Rampe am Tor trifft die Straße. Speicher und Treppen zum Wehrgang stehen sich nicht im Weg | s2-spiel, s4-oben |

## Offen
- Im Hof arbeitet niemand. Die Leute gehen nur hindurch, zum Brunnen, Schleifstein und zur Strohpuppe geht keiner. Vorschlag: eine Wache übt morgens an der Puppe, jemand schöpft am Brunnen, Plätze wie `bau.platz("hof", …)`. Das braucht Regeln.
- Schatten der Wäsche steht still. Der Schattenshader in `bild/src/formen.rs` kennt nur Fahnen. Vorschlag: `weht` und `wehe` in `fahne.gdshaderinc` um die Wäsche erweitern.
- Heuhaufen (`dorf::heuhaufen`) ist ein glatter Kegel, von nah sieht man es. Gehört zum Bauernhof.
- Links vor dem Tor liegt im Tal von `b1-tag26` ein Felsblock dicht an der Mauer (Ansicht s2-spiel). Vorschlag: `landschaft` hält um die Burg mehr Abstand.
- Offene Türen zeigen bei Tag ein schwarzes Loch wie an allen Häusern.
