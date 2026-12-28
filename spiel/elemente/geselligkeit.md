# Geselligkeit

## Was es ist
Leute reden, lachen, stoßen an, tanzen, sitzen auf der Bank, essen, trauern und schlafen, und wer das mit jemandem tut, sieht ihn dabei an.
Umfasst: `Haltung::{Reden, Lachen, Zeigen, Sitzen, Hinsetzen, Aufstehen, Trinken, Anstossen, Essen, Tanzen, Musizieren, Singen, OhrenZu, Jonglieren, Jubeln, Winken, Rufen, Verbeugen, Umarmen, Weinen, Trauern, Staunen, Aufschrecken, Frieren, Strecken, Liegen, Nickerchen}`, `gegenueber.rs`.

## Wo im Code
- Gegenüber: `regeln/src/leute/gegenueber.rs`. `redet_mit` sucht vor dem ersten Satz einen Zuhörer (bis 2,8 m) oder ein Publikum (bis 6 m), der hört zu und antwortet. `stoesst_an` hebt beide Krüge im selben Augenblick. Aufgerufen aus `schritt.rs`, sobald jemand eine Haltung ohne Wirkung beginnt.
- Runde vor dem Gasthof: `schankplatz` in `regeln/src/not.rs`, sieben Plätze im Kreis (der mit den wenigsten Büschen, und darin zuerst die freien), reihum trinken, reden, anstoßen, lachen. Feste: `fest.rs`, `johanni.rs`.
- Sitzen: `schritt.rs` steht erst auf, wenn der nächste Punkt im Plan etwas anderes ist.
- Körper: `waehle` in `bild/src/leute/haltung.rs` nimmt den Clip, `auf_der_bank` die Seite, auf der der Nachbar sitzt, `hat_krug` sagt, ob der Krug in der Hand bleibt. Der hängt sonst am Gurt (`am_gurt` in `geraete.rs`).
- Kopf: `bild/src/leute/blick.rs`. Wer zuhört, sieht den Redner an. Solange Krug oder Hand am Mund ist (`am_mund`), hält der Kopf still.
- Clips: `bewegung/`, zusammengesetzte (Krug in der rechten Hand, gespiegelt) in der Tabelle `MIT_WAFFE` in `bild/src/leute/vorlagen.rs`.

## Weitere Art hinzufügen
- Eine Haltung, die ein Gegenüber braucht: ein Zweig in `gegenueber_sucht`. Danach `gesellig` (unten) laufen lassen.
- Dieselbe Haltung mit etwas in der Hand oder zur anderen Seite: eine Zeile in `MIT_WAFFE`, kein neuer Clip. `~` vor dem Körper spiegelt.
- Ein Clip, den auch Kinder können: Name in `AUCH_KIND` in `bewegung/folgen.py`, dann `werkzeug/figuren`. Fehlt er dort, steht das Kind starr.

Ob jemand ins Leere redet, zählt `regeln/examples/gesellig.rs`:
```
werkzeug/fern cargo build --release -p regeln --example gesellig
target/release/examples/gesellig STAND.json 24                         Anteil mit Gegenüber, Anteil angesehen
target/release/examples/gesellig STAND.json 24 Reden                   dazu jeder Fall ohne
target/release/examples/gesellig STAND.json 48 Anstossen NEU.json      Stand, vier Sekunden vor dem ersten guten Fall
```

## Ansichten
```
anstossen | gesellig-anstossen-gasthof | bis jemand Anstossen 20; warte 2.4; tempo 0; sicht -41.5 5.3 90 5 .35
runde     | gesellig-anstossen-gasthof | bis jemand Anstossen 20; warte 12.7; sicht -41.5 5.3 60 9 .5
herbst    | gasthof | uhr 2 18.6 2; trocken; warte 12; bis paar Trinken 700; warte 2; sicht -40.9 6.4 0 6 .6 1
bank      | gasthof | uhr 1 14 1; trocken; warte 3; tu 494 Sitzen 60 -70 -4 0; tu 271 Sitzen 60 -69.06 -4 0; warte 11; sicht -69.5 -4 0 3.6 .25
krug      | gasthof | uhr 1 18 1; trocken; warte 3; tu 494 Sitzen 60 -70 -4 0; tu 271 Sitzen 60 -69.06 -4 0; warte 4; sicht -69.5 -4 0 3.6 .25
selten    | gasthof | uhr 1 14 1; trocken; warte 3; tu 494 Weinen 40 -70 -4 0; tu 271 Trauern 40 -69 -4 0; tu 34 Essen 40 -68 -4 0; tu 27 Lachen 40 -67 -4 0; tu 30 Singen 40 -66.2 -4 0; warte 3; sicht -68.2 -4 0 5.5 .25
regen     | gasthof | uhr 1 14 1; regen; warte 3; tu 494 Umarmen 40 -69 -4 90; tu 271 Umarmen 40 -68.4 -4 270; tu 27 Reden 40 -67 -4 90; tu 34 Stehen 40 -65.8 -4 270; warte 3; sicht -67.6 -4 0 4.5 .25
winter    | gasthof | uhr 3 20 2; schneefall; warte 3; tu 494 Reden 40 -69 -4 90; tu 271 Lachen 40 -67.8 -4 270; tu 27 Frieren 40 -66.6 -4 0; warte 3; sicht -67.8 -4 0 4.5 .25
```
In »bank« und »krug« sitzt das Paar mitten auf der Wiese, die Bank fehlt dort mit Absicht: `tu` stellt sie so hin, dass nichts davorsteht. Zwei auf einer echten Bank zeigt »herbst« rechts am Tisch. Die Stände `gesellig-…` macht `gesellig` aus `gasthof.json`, siehe oben.

## Bewegung
Hände, Kopf und Oberkörper, je nach Clip. Wer redet, dreht sich vorher mit den Füßen zum anderen, der Kopf folgt danach mit. Zwischen zwei Schlucken sinkt der Krug vor den Bauch und bleibt dort. Lachen dauert eine Clip-Länge, dann holt man Luft. Wendelins Mund bewegt sich absichtlich nie, Händler drehen ihrem Stand nicht den Rücken zu, und wer in einer Geschichte steckt (Vorfall, Fehde), sucht sich niemanden.

## Zusammenspiel
| | Antwort | Ansicht |
|---|---|---|
| Wetter | Im Regen redet man weiter, wo man gerade steht (`regen`). Atem sieht man nur bei Kälte, nachts grau | regen, winter |
| Wind | Röcke, Haare und Umhänge, siehe Kleidung. Die Haltung bleibt gleich | keine |
| Jahreszeit | Im Winter trinkt man drinnen, das Bier dampft nur dann. Kinder reiben sich die Arme | winter |
| Uhrzeit | Ab dem Feierabend sitzt man mit dem Krug auf der Bank, tagsüber ohne | krug, bank |
| Nachbarn | Der Kreis meidet Gärten und Büsche. Wer an der Wand steht, dreht sich zum Zuhörer und nicht zur Wand. Vor dem Johannisfeuer treten auch Lachende und Rennende zurück | runde, herbst |

Anteil mit Gegenüber, 24 Stunden, vorher und jetzt: Anstoßen im selben Augenblick 10 und 100 % (`gasthof`), 3 und 90 % (`b1-tag26`). Reden vor jemandem 74 und 94 % (`gasthof`), 72 und 94 % (`strasse`). Lachen 72 und 95 % (`gasthof`). In `strasse` und `stadt` sind es beim Lachen nur 56 und 67 %: Dort lacht jemand mit Absicht allein, weil seine Geschichte es so will (`tun` in `klein.rs`, etwa der Traum vom Vogt).

## Offen
- Am Kapellchen betet niemand. Vorschlag: eine eigene Haltung mit gefalteten Händen und eigene Gedanken dazu, die von `Trauern` reden von Toten.
- Haushalte, die Streit haben (`zank`), sieht man nicht streiten. Vorschlag: ein Clip mit Fuchteln, dafür ein Zweig in `gegenueber_sucht`.
- Beim Fest tanzen rund 70 % allein, Paare finden sich nur zufällig. Vorschlag: `stoesst_an` als Vorlage für einen Partner.
- Beim Essen kommt die Hand leer aus der Schüssel. Vorschlag: ein Löffel als Gerät.
- Ein Erwachsener und ein Kind umarmen sich nur in der Mitte des Clips genau, beim Hinein und Hinaus sind die Hände des Erwachsenen vor dem Gesicht des Kindes.
- Der erste Griff zum Krug: Er fliegt in 0,28 s vom Gurt in die Hand, ohne dass die Hand nach ihm greift, wie bei jedem Gerät (`geraetewechsel`). Vorschlag: für den Krug beim Anstoßen den Griff in den Clip legen.
