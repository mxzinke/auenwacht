# Der Regisseur: So meldet ein Modul etwas zu entscheiden an

Der Regisseur (`regeln/src/regisseur.rs`) zeigt dem Burgherrn immer nur so viel auf einmal, wie er überblickt: höchstens **drei** offene Fragen, höchstens **zwei** davon mit Frist. Er erfindet nichts. Ein Modul meldet an, was gerade ansteht, und der Regisseur bestimmt, wann es dran ist. Dabei zählt er die alten Vorfälle, Bitten und die Fehde mit.

In einem Kampf, bei Feuer und solange der Spieler etwas hinstellt, kommt nichts Neues, und keine Frist läuft. Angemeldetes kommt nur zwischen 5:36 und 22:24 Uhr. Nachts fragt höchstens einmal jemand, der nicht schlafen kann. Liest er gerade die Frage, steht ihre Frist ebenfalls.

Alle Fristen und Pausen zählen in **echten Sekunden** (`Welt::spielzeit()`), nie nach dem Kalender. Der läuft nachts viel schneller, und sonst wäre dann alles auf einmal fällig. Bei doppeltem Tempo vergehen auch sie doppelt so schnell.

## In vier Schritten

**1. Nummer vergeben.** `Fall` in `regeln/src/gelegenheit.rs` hat für jeden Bereich eine Reihe: `Markt(u8)`, `Winter(u8)`, `Land(u8)`, `Herrschaft(u8)`, `Einleitung(u8)`. Spielstände merken sich die Nummern, neue kommen deshalb ans Ende.

**2. Anmelden.**

```rust
use crate::gelegenheit::*;

const STANDGELD: Fall = Fall::Markt(0);

let frist = 180.; // real seconds
self.anmelden(
    Gelegenheit::neu(STANDGELD, haendler)   // who shows it
        .mit(wirtin)                        // who else it is about (optional)
        .bei(marktplatz)                    // where they meet
        .drang(Drang::Bald)
        .frist(frist)                       // leave it out if nothing hurries
        .von_bis(0., 900.)                  // real seconds from now
        .weg(Weg::neu(&[Folge::Taler(4), Folge::Dank(Seite::Er, -0.15), Folge::Ruf(Ruf::Streng)]))
        .weg(Weg::neu(&[Folge::Dank(Seite::Er, 0.2), Folge::Ruf(Ruf::Mild)]))
        .weg(Weg::neu(&[Folge::Eigen(1)]).kostet(6).gibt(Ware::Bretter, 2))
        .sonst(&[Folge::Bund(-0.2)]),
);
```

`anmelden` gibt `false` zurück, wenn dieselbe Frage bei demselben Menschen schon wartet, kein Weg angegeben ist oder es den Menschen nicht gibt. Man darf also jede Sekunde anmelden, ohne dass etwas doppelt kommt. **Nach** der Antwort prüft das Modul mit `urteil(STANDGELD)` selbst, ob und wann die Frage wieder kommen soll.

**3. Worte dazu.** In `bild/src/texte/gelegenheit.rs` kommt in `ANDERE` eine Zeile mit derselben Nummer:

```rust
(Fall::Markt(0), (
    "{n} und {a} streiten um das Standgeld",          // slip at the edge, no full stop
    "Was der erste sagt.",                             // {n} is the first one, {a} the other one
    "Was der andere sagt.",                            // "" without a second person
    &[("Knopf", "Wie es ausgegangen ist."), …],        // one pair for each way, in the same order
    "Wie es ausgeht, wenn du nichts sagst.",
)),
```

**4. Eigene Folgen**, die kein Baustein kennt: `Folge::Eigen(n)` angeben und in `Welt::eigene_folge` den Arm des Bereichs ausfüllen, zum Beispiel `Fall::Markt(_) => self.markt_folge(g, n)`.

Tafel, Zettel am Rand, Zeichen über dem Kopf, Töne, Preis- und Folgenzeichen entstehen daraus von allein.

## Die Angaben

| Angabe | Bedeutung |
|---|---|
| `drang` | `Ruhig` wartet auf eine leere Minute, `Bald` kommt vor allem Ruhigen, `Jetzt` kommt, sobald ein Platz frei ist (frühestens 15 s nach der letzten Frage) |
| `ort` | Dort treffen sich die beiden, dorthin springt auch die Kamera. Waren aus `Folge::Ware` liegen danach dort |
| `frist` | Echte Sekunden bis zur Entscheidung. Ohne Frist warten die Leute acht Minuten und regeln es dann selbst |
| `von_bis(ab, bis)` | Echte Sekunden ab jetzt. Davor kommt die Frage nicht, danach nicht mehr. Ein ganzer Tag dauert 1080 s |
| `weg.taler`, `weg.ware` | Der Preis. Reicht es nicht, ist der Knopf grau |
| `sonst` | Was geschieht, wenn niemand antwortet. Bitte keinen Groll gegen den Burgherrn: Schweigen kränkt niemanden |

| Folge | Wirkung |
|---|---|
| `Taler(n)`, `Ware(w, n)` | Kommt dazu oder geht ab, als Zahl auf der Tafel sichtbar |
| `Dank(Seite, x)`, `DankAllen(x)` | Dank oder Groll des Hauses, −1 bis 1. Üblich sind 0,1 bis 0,3 |
| `Bund(x)` | Die beiden Häuser verstehen sich besser oder schlechter. Ab ±0,4 sind sie befreundet oder verfeindet |
| `Ruf(r)` | Streng/Mild, Geizig/Freigebig, Gerecht/Parteiisch. Eine Tat zieht um 0,2, ab 0,35 reden die Leute davon |
| `Spaeter(fall, tage)` | Kommt später mit denselben Leuten wieder. **Nur für `Fall::Dorf`**; andere Module nehmen `Eigen` und melden selbst mit `von_bis` an |
| `Eigen(n)` | Geht an `Welt::eigene_folge` |

## Handel und Steuern

`regeln/src/anlass.rs` rechnet weiter selbst aus, was es im Handel und bei den Steuern zu entscheiden gibt, was es kostet und was daraus wird. `regeln/src/handelsfrage.rs` macht aus jedem Eintrag von `Welt::anlaesse()` eine Frage und sucht jemanden, der sie stellt: den Händler, jemanden am Markt oder die Familie, die nicht zahlen kann. Die Frage trägt in `quelle` die Nummer des Anlasses. Ihre Wege sind dann nur noch Zeichen für die Tafel, gebucht wird allein in `anlass_antwort`. `Befehl::Urteil` und `Befehl::Anlass` führen beide dorthin, und danach ist die Frage in beiden Fällen weg.

| Nummer | Was |
|---|---|
| `Fall::Markt(0)` | Ein Händler will einen ganzen Posten loswerden |
| `Fall::Markt(1)` | Zwei Nachbarn haben Krieg, einer zahlt mehr |
| `Fall::Markt(2)` | Eine Familie kann die Steuer nicht bezahlen |

Ein neues Geschäft braucht einen Eintrag in `Geschaeft`, einen Arm in `handelsfrage` und eine Zeile Worte. Dort gibt es außer `{n}` und `{a}` auch `{w}` (Ware), `{m}` (Menge mit Ware), `{t}` (Taler) und `{f}` (der andere Nachbar).

## Nachfragen und zurücknehmen

- `urteil(fall)` gibt die letzte Entscheidung: welcher Weg (`None`, wenn niemand geantwortet hat) und wann, gemessen in `spielzeit()`.
- `frage_zurueck(fall)` nimmt eine Frage weg, die sich erledigt hat, ob sie schon gezeigt wird oder noch wartet.
- `leumund().gilt(Ruf::Geizig)`, `bund(haus_a, haus_b)` und `verbunden(haus, true)` sagen, was die Leute vom Burgherrn und voneinander halten.
- `regie_ruht()` ist wahr bei Kampf, Feuer und Hinstellen.
- `offene_fragen()` und `laufende_fristen()` zählen alles, was gerade offen ist.

## Worauf zu achten ist

- Jeder Weg hat etwas für sich. Ein Weg, der nichts kostet und allen gefällt, ist keine Entscheidung. `tests/hilfe/wert.rs::frage` prüft das an den Zahlen.
- Wer die Frage zeigt, muss leben, gesund und da sein. Stirbt er, wird krank oder zieht fort, verschwindet sie ohne Folge.
- Leute, die nicht zum Dorf gehören (Händler, Boten), stellt das Modul selbst hin. Der Regisseur ruft nur Dorfleute zusammen.
- Es warten höchstens 24 Fragen. Danach fällt die am wenigsten dringende weg.
