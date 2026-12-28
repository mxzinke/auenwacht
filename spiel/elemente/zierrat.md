# Zierrat

## Was es ist
Schmuck und Hausrat am Haus: Blumenkästen, Wäsche auf der Leine, Brennholz, Bänke, Kränze, Kübel, Stockrosen, Regentonne, Kräuter unter der Traufe, dazu die Banner der drei Herren.
Vieles davon sagt etwas über die Leute im Haus. Ein Kranz hängt bei guter Laune, ein Trauerflor nach einem Todesfall, Bretter vor dem Fenster bei Not, Zwiebeln vor einem harten Winter. Das Regal zeigt so viele Lagen Holz, wie wirklich da sind.
Umfasst: `Zier::{Fass, Kiste, Holzstoss, Bank, Waescheleine, Bienenkorb, Scherben, Herrenbanner, Beutebanner, Fehdebrief}`, `Zierde::{Bank, Blumen}`, `Festlast::{Waesche, Banner}`, `Zeug::{Bank, Holzstoss, Waescheleine, Bienenkorb, Fass, Kiste, Hackklotz}`, `Spur::{Kranz, Trauerflor, Kuebel, Kuerbisse, Kraeuter, Zwiebeln, Besen, Schneeschippe, Spielzeug, Vernagelt, Scherben, Holz, Leine, Hackklotz, Klotz, Regentonne, Leiter, Kisten, Koerbe, Zuber, Schubkarre, Stockrosen}`.

## Wo im Code
| Datei | Was |
|---|---|
| `zimmerei/src/blumen.rs` | Blumenkasten (`blumenkasten`), Blätter und Blüten für alles, was im Topf, Kranz oder Kübel wächst (`blaetter`, `stern`, `dolde`, `laub`). `topf` sagt dem Shader, was ein Teil ist: Blatt, Blüte oder Winterreisig |
| `zimmerei/src/waesche.rs` | Pfosten, Leine, Schnitte der Wäschestücke, drei Haushalte |
| `zimmerei/src/scheite.rs` | Brennholz im Regal, gespalten, für Hof und Wohnhaus |
| `zimmerei/src/wappen.rs` | Banner und Fehdebrief. `streifen` zerschneidet die Bemalung entlang der Falten, sonst sticht das Tuch hindurch |
| `zimmerei/src/spuren.rs` | alles andere, was am Haus steht oder hängt, eine Form je `Spur`. `Spur::ALLE` nennt jede Art einmal, daran läuft der Test für Größe und Dreiecke |
| `zimmerei/src/zier.rs` | Fass, Kiste, Bank, Bienenkorb |
| `bild/src/spuren.rs` | was wann an welchem Haus ist. `bluete` sagt, wie viele Pflanzen im Kasten stehen, unter null kümmert sich niemand darum |
| `bild/src/hof.rs` | setzt die Dinge aus `regeln/src/hof.rs` in den Hof, tauscht Leine und Regal gegen den Vorrat |
| `godot/shader/haus.gdshader` | Pflanzen nicken, wechseln Farbe, kommen und gehen (Zweig »One plant of a flower box«) |
| `godot/shader/fahne.gdshaderinc` | `schlage` bewegt Wäsche und lose Säume, für das Tuch und für seinen Schatten (`Stoffe::neu` in `bild/src/formen.rs`) |
| `regeln/src/musse.rs` | `waesche`: wann jemand auf- und abhängt |

Der Kranz hängt am Platz »kranz« aus `haus.rs`. Er liegt bei zwei Stockwerken weiter vorn, weil das obere vorkragt.

## Weitere Art hinzufügen
- Wäschestück: eine Zeile bei `LAKEN` in `waesche.rs` (Bahnen: oben, unten, Tiefe), dann in `LEINEN_VOLL` einsetzen. Die Breiten eines Haushalts zusammen unter 4,1 m.
- Blume im Kasten: eine Zeile bei `GERANIE` in `blumen.rs`, in `WAHL` zur Farbe des Ladens. Die Farben für Frühling und Herbst stehen im Shader und gelten für alle.
- Ding am Haus: Wert in `Spur`, Zeile in `ALLE`, Zweig in `baue()`, Platz in `bild/src/spuren.rs`. Nah höchstens 2600 Dreiecke, fern 420.
- Wappen: ein Zweig in `figur` in `wappen.rs`, gewölbte Stücke von hinten nach vorn.

Einzeln ansehen: `leg Bank,Waescheleine:2,Kuebel(1),Stockrosen(1-1),Holz(6)! -70 -4 20 .3 .06` im Stand »zierrat«, dazu `sicht -70 -4 20 5.5 .3`. `:2` ist die Saat, `!` die Form für die Ferne.

## Ansichten
Der Stand »zierrat« ist »wohnhaus« mit `"waesche": true` an jedem Wohnhaus und 1 bis 6 Brennholz in den Häusern 810 bis 845. »zierrat-streng« ist derselbe mit `"winter": {"streng": 4}`, »zierrat-leid« hat `"trauer": 5` in den Häusern 820, 830, 845 und `"hunger": 2` in 810 und 835. »zierrat-banner« hat `"fahne": ["Ambros", false]` unter `fehden`. Nach einem Sprung der Uhr hängt erst nach `warte 60` überall der richtige Kranz.
```
fenster   | zierrat | uhr 1 10 1; trocken; warte 12; am 845 1 3.6 0 4.2 .25 1.4
herbst    | zierrat | uhr 2 11 2; trocken; warte 60; am 820 0 3.5 20 6 .2 1.2
winter    | zierrat | uhr 3 11 2; trocken; warte 60; am 835 0 3 15 11 .25 1.6
waesche   | zierrat | uhr 1 8 1; gewitter; wind 2.2 90; warte 60; am 845 0 -5.5 180 5.2 .15 1.2
holz      | zierrat | uhr 1 10 1; trocken; warte 12; am 845 4 0 60 4.5 .3 .8
banner    | zierrat | uhr 1 10 1; trocken; wind 2.2 90; warte 12; leg Herrenbanner:0,Herrenbanner:1,Beutebanner:2,Fehdebrief -70 -4 20 .3 .06; sicht -70 -4 20 7 .1 2.4
beute     | zierrat-banner | uhr 1 10 1; trocken; wind 2.2 90; warte 60; sicht 0 -29 20 14 .5
zwiebeln  | zierrat-streng | uhr 2 11 1; warte 12; lauf 3; warte 60; am 820 0 3.5 0 6 .25 1.6
trauer    | zierrat-leid | uhr 1 10 1; trocken; warte 60; am 845 -1 3 0 5 .2 1.6
not       | zierrat-leid | uhr 1 10 1; trocken; warte 60; am 810 0 3 0 8 .25 1.4
tonne     | zierrat | uhr 1 10 1; regen; warte 12; leg Regentonne(0),Kuebel(1),Stockrosen(1-1),Kraeuter -70 -4 20 .4 .06; sicht -70 -4 20 5 .5
eng       | zierrat | uhr 1 10 1; trocken; warte 12; am 37 1.5 3 20 2.6 .4 1.3
hoch      | zierrat | uhr 1 11 1; trocken; warte 12; am 845 0 0 160 34 .6
```

## Bewegung
| Was | Wie |
|---|---|
| Wäsche | Jedes Stück schwingt für sich um die Leine, im Sturm weit hinaus. Der Schatten geht mit |
| Banner, Brief | Oben fest, der Saum schlägt nach vorn, nie durch den Mast. Bei Flaute hängen sie. Der Schatten geht mit |
| Schleife am Kranz, Trauerflor | die Enden flattern vor der Wand |
| Stockrosen, Kübel, Blumenkasten | biegen sich von der Wurzel, die Spitze am weitesten |
| Kräuter, Zwiebelzopf | pendeln schwer an ihrer Schnur |

Still stehen Kranz, Holz, Fässer, Bänke und alles Gerät.

## Zusammenspiel
| | Antwort | Ansicht |
|---|---|---|
| Wetter | Fällt Regen, holt jemand die Wäsche herein. Holz, Bank und Tonne werden nass und tragen Schnee, was unter der Traufe hängt, bleibt frei. In der Regentonne macht Regen Ringe | winter, tonne |
| Wind | siehe Bewegung | waesche, banner |
| Jahreszeit | Kasten: im Frühling Primeln und Veilchen, im Sommer je nach Laden Geranien, Nelken, Kresse oder Veilchen, im Herbst Astern und Heide, danach Tanne mit Beeren bis zum Frühling. Bei Not bleibt er leer, und Bretter sind vor dem Fenster (»not«). Kranz: Blüten, Stroh, Tanne. Kübel und Stockrosen ebenso nach der Zeit, im Winter fort | fenster, herbst, winter |
| Uhrzeit | Wäsche hängt am Vormittag auf und ist ab halb vier wieder drin | |
| Nachbarn | Kram steht nur, wo daneben Platz ist und kein Weg läuft | hoch |

Aufwand: Wohnhaus nah 29336 Dreiecke, fern 3273 (vorher 28659 und 3267). Volle Leine 1588 und 132, Holzregal bis 1976 und 60, Banner 884 und 196. Nicht in Millisekunden gemessen. Keine Lampe, kein Durchgang dazu.

Was hier geändert wurde und andere mit trifft:
- `blumen.rs`: Jeder Blumenkasten im Spiel, auch an Gasthof, Handwerkerhaus und Burg. `laub` zeichnet weiter die Kränze der Feste, die Blütenblätter sind dort jetzt breiter.
- `fahne.gdshaderinc`: `schlage` gilt auch für Markisen und Röcke der Vogelscheuchen. Ihre Bewegung ist dieselbe wie vorher, neu ist der Schatten.
- `rohschatten` in `formen.rs`: Efeu und alles, was pendelt, wirft auch im Winter Schatten. Vorher zählte es als Blume.
- `waesche.rs`: auch die Leinen im Burghof.
- `blatt4` in `blumen.rs`: Blätter vor einer Wand (`Seite::Vorn`) haben weiche Normalen nach oben und vorn, sonst sind die abgewandten schwarz.
- `fenster` in `fachwerk.rs`: Läden und Kasten im Erdgeschoss gibt `Bau::schmiege` nicht nach. Sonst reißt es sie auf 1,6 m Höhe entzwei, wo ein Nachbar nah steht (»eng«).
- `hofplatz` in `regeln/src/fehde.rs`: Banner und Fehdebrief stehen nicht mehr unter dem Dach eines offenen Schuppens.
- `godot/vorrat.sh` muss neu gerechnet werden, sonst rechnet das Spiel die Häuser beim Start selbst.

## Offen
- Zwiebelzopf an Häusern mit einem Stockwerk: Er hängt vor dem offenen Fensterladen. Vorschlag: in `bild/src/spuren.rs` neben die Tür.
- Leiter an der Seitenwand: Sie kann vor einem Fenster lehnen (Haus 835 links). Vorschlag: in `kram()` die Fenster der Seitenwand meiden.
- Steinwand zweistöckiger Häuser (gehört zu `haus.rs`): Der schmale Absatz über dem Sockel ist als heller Strich zu sehen, etwa an 830 rechts. Vorschlag: denselben Ton wie die Wand.
- Aufhängen: Die ganze Leine ist auf einmal voll, und der Mensch trägt einen Korb. Vorschlag: Stück für Stück über `fortschritt`.
- Schatten von Kräutern, Zwiebeln, Stockrosen und Kübeln steht still. Er bewegt sich höchstens wenige Zentimeter.
