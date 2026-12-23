# Handwerk und Fehde

Entwurf der Ausgabe 0.4. Er gilt für die Hirschmark (`Mode::Realm`). Die kurzen Partien und Duelle behalten ihre einfachen Regeln.

Die Zeit ist das Jahr 1404. Pech, Armbrust und Steinbüchse sind dann belegt, und eine Fehde musste drei Tage vorher mit einem Brief angesagt werden. Deshalb kündigen sich Gegner im Spiel schriftlich an.

## Waren

Die Reihenfolge ist das Format aller Warenlisten. Die ersten sieben sind alt.

| Nr. | Ware    | Nr. | Ware      | Nr. | Ware        |
| --- | ------- | --- | --------- | --- | ----------- |
| 0   | Holz    | 6   | Taler     | 12  | Kupfer      |
| 1   | Stein   | 7   | Quader    | 13  | Pech        |
| 2   | Korn    | 8   | Eisenerz  | 14  | Pulver      |
| 3   | Mehl    | 9   | Kupfererz | 15  | Hellebarden |
| 4   | Speise  | 10  | Silbererz | 16  | Armbrüste   |
| 5   | Eisen   | 11  | Holzkohle | 17  | Schwerter   |
| 18  | Bretter | 21  | Trauben   | 24  | Häute       |
| 19  | Hopfen  | 22  | Wein      | 25  | Leder       |
| 20  | Bier    | 23  | Wolle     | 26  | Tuch        |

## Neue Gebäude

| `kind`    | Name           | Aufgabe                                                                        |
| --------- | -------------- | ------------------------------------------------------------------------------ |
| `mason`   | Steinmetzhütte | 2 Stein werden 1 Quader                                                        |
| `mine`    | Bergwerk       | fördert, was die Ader hergibt: Eisen-, Kupfer- oder Silbererz (`vein` 0, 1, 2) |
| `kiln`    | Köhlerei       | aus Holz wird Holzkohle oder Pech                                              |
| `smelter` | Schmelzhütte   | Erz und Holzkohle werden Eisen, Kupfer oder Taler                              |
| `armoury` | Waffenschmiede | Hellebarden, Armbrüste, Schwerter                                              |
| `drill`   | Übungsplatz    | Ausbildung der Truppen                                                         |
| `powder`  | Pulvermühle    | Holzkohle und Taler (für Salpeter und Schwefel) werden Pulver                  |
| `minster` | Münster        | Großbau in fünf Abschnitten                                                    |

### Küche, Keller und Kleider

| `kind`      | Name         | Aufgabe                                                                                                                          |
| ----------- | ------------ | -------------------------------------------------------------------------------------------------------------------------------- |
| `sawmill`   | Sägemühle    | 2 Holz werden 3 Bretter, am Wasser schneller. Bretter brauchen Schenke, Kelterei, Steinburg und Münster                          |
| `hops`      | Hopfengarten | 1, 2, 4 Hopfen im Frühling, Sommer, Herbst. Im Winter ruht er                                                                    |
| `brewery`   | Brauhaus     | 2 Korn und 1 Hopfen werden 4 Bier, am Wasser schneller                                                                           |
| `tavern`    | Schenke      | schenkt je Mahlzeit 1 Fass für 14 Gäste aus. Bringt Gunst und Zapfgeld. Bei reicher Kost zuerst Wein                             |
| `vineyard`  | Weinberg     | 1 Traube im Sommer, 5 im Herbst, sonst nichts. Am Südhang schneller                                                              |
| `press`     | Kelterei     | 3 Trauben werden 2 Wein                                                                                                          |
| `hunter`    | Jagdhaus     | Wildbret (Speise) oder Felle, braucht Wald binnen sechs Schritt                                                                  |
| `sheepfold` | Weidehof     | Wolle oder Häute, je nach Bedarf                                                                                                 |
| `tannery`   | Gerberei     | 2 Häute und 1 Holz werden 2 Leder. Braucht Wasser binnen neun Schritt. Wohnhäuser näher als zehn Schritt klagen über den Gestank |
| `weaver`    | Weberei      | 2 Wolle werden 2 Tuch                                                                                                            |

Reiter kosten 2 Leder, Kettenhemden 1. Ein Ballen Tuch kleidet 12 Leute je Wintermahlzeit und halbiert das Brennholz (`borough.coats`). Das Münster nimmt je Zahltag 1 Wein und gibt 3 Taler und Ansehen.

Vor dem Angriff kann man dem Feind 20 Bier oder 10 Wein ins Lager schicken (`toast`). Er kommt dann mit drei Vierteln seiner Kraft.

Die Zunft der Brauer heißt nun Metzger. Ihre Wirkung bleibt gleich.

Betriebe mit mehreren Erzeugnissen entscheiden selbst nach Bedarf (`craft: null`). Der Spieler kann eines festlegen.

Es gibt eine begrenzte Zahl von Bautrupps. Ist keiner frei, wartet eine Baustelle (`waits`).

## Speicher, Hunger und Ernte

Im Keller der Burg liegen von jeder Ware 50 Stück, jeder Speicher (`barn`) gibt 50 dazu. Drei Speicher sind das Höchste (`Town.space`). Taler liegen in der Schatzkammer: 60, mit Palas 120, in der ganzen Burg 200 (`Town.vault`). Ist voll, warten die Träger, und regelmäßige Abgaben bleiben bei den Bauern. Geschenke, Beute und Erstattungen dürfen darüber liegen. Träger bringen ihre Last zu Burg, Markt oder Speicher, je nachdem, was näher ist.

Der Zähler `Town.hunger` steigt mit jeder zu kleinen Mahlzeit um eins und fällt mit jeder guten um zwei.

| Stand          | Folge                                                                                                 |
| -------------- | ----------------------------------------------------------------------------------------------------- |
| 1 bis 2, knapp | Betriebe arbeiten ein Viertel langsamer, die Gunst sinkt                                              |
| ab 3, Hunger   | niemand zieht zu, keine Rekruten, keine Genesung an der Burg, Trupps schlagen ein Viertel schwächer   |
| ab 6, Not      | keine Steuern, und mit jeder Mahlzeit zieht eine Familie fort (`gone`). In der stillen Mark bleiben alle |

Kornhof, Mühle, Backstube, Fischer und Forsthaus arbeiten immer voll weiter und bleiben bewohnt. So gibt es aus jeder Not einen Weg. Wer fortzog, kommt zurück, sobald der Zähler wieder null ist.

Im zweiten Monat jedes Frühlings lesen die Bauern das Wetter (`diet.crop`). Ein mageres Jahr bringt im Sommer und Herbst nur 2 Sack je Fuhre, ein fettes 5 und 7. Im mageren Jahr kostet Speise 2 Taler mehr. Zwei magere Jahre folgen nie aufeinander.

## Die Linde, Meister und Zunftbriefe

Ein Satz genügt: **Arbeit bringt Können, Können bringt Blätter, Blätter bringen Rechte.**

- **Meisterbetrieb.** Nach zwölf Lieferungen (`loads`) darf ein Betrieb für 4 Bretter, 2 Quader und 4 Taler sein Meisterschild aushängen. Der Umbau dauert 30 Sekunden (`refit`), danach geht die Arbeit ein Viertel schneller (`master`).
- **Die Linde.** Sechs Äste, einer je Zunft, jeder mit fünf Blättern. Jedes Blatt hat eine einzige Zahl. Die Reihenfolge ist frei. Ein voller Ast bringt 3 Ansehen. Sechs weitere Blätter zeigen sich erst, wenn sie aufgehen.
- **Zunftbrief.** Mit drei Blättern darf eine Zunft um ihren Brief bitten. Der Herr wählt eines von zwei Vorrechten, und jedes hat einen Preis. Der Titel begrenzt die Zahl der Briefe: 1, 2, 3, 5, 6. Ein Wechsel kostet 10 Taler und geht einmal im Jahr.
- **Von selbst.** Hat eine Zunft ihren Brief, kann der Herr ihr den Ausbau überlassen (`entrust`). Dann hängt sie ihre Meisterschilde selbst aus, eines nach dem anderen und nur aus dem Überfluss.

Die Namen, Bedingungen und Vorrechte stehen in `crates/engine/src/realm/linden.rs`, die Wirkung in `crates/engine/src/crafts.rs`.

## Großbauten und Baumeister

Kirche, Münster und der Ausbau einer Burg brauchen einen ernannten Baumeister. Er führt immer nur einen Bau. Jeder Bauabschnitt nimmt sein Material erst zu Beginn aus dem Lager. Fehlt etwas, ruht der Bau.

- Meister Ulrich Lot: spart Stein, braucht länger.
- Meisterin Gerlind Kranz: baut schnell, verbraucht mehr.
- Meister Anselm Fiale: seine Kirchen bringen mehr Ansehen, für Burgen fehlt ihm die Geduld.

## Truppen

Rund um ein Jagdhaus sinkt mit jeder Beute der Wildbestand (`catch`, 20 bis 100). Je weniger Wild, desto länger dauert die Jagd. Der Wald erholt sich, im Winter langsam, und nahe Jagdhäuser teilen ihn sich. In schneereichen Wintern kommen Wölfe (`realm.wild.pack`) zu Weidehof oder Kornhof. Ein Trupp vertreibt sie überall, ein Jagdhaus oder Wachturm binnen 16 Schritt um den Hof ebenfalls, und hinter einem geschlossenen Mauerring bleibt der Hof verschont. Sonst fehlen Wolle oder Korn und Speise, und der Hof steht eine Minute still. Im ersten Winter kommen sie nur auf der Stufe Eisern.

Neu sind Schwertknechte (`sword`), Hellebardiere (`halberd`), Armbrustschützen (`crossbow`) und die Steinbüchse (`gun`). Jeder Trupp kann auf dem Übungsplatz eine Schule lernen (`wall` standfest, `pace` Eilmarsch, `blade` Waffenmeister) und wird durch Kämpfe erfahrener (`feats`). Alle zwei Minuten wird Sold fällig.

Am Tor hilft der Pechkessel. Jeder Guss verbraucht ein Pech.

## Fehden

Fünf Herren schreiben Fehdebriefe. Der Brief nennt Tag, Ziel und Forderung. Man zahlt oder antwortet. Danach sammelt sich das Heer sichtbar an der Straße und kann dort überfallen werden, ehe es marschiert. Wer oft genug verliert, schwört Urfehde.

Im Brief stehen Heer und eigene Wache untereinander. Neben Zahlen gibt es zwei Aufträge an den Vogt: `gate` sammelt alle freien Trupps am Tor, sobald das Heer losmarschiert, `train` schickt vorher genug Trupps gegen den Proviantzug. Wer beides ausschlägt, führt selbst. Nach der Schlacht nennt der Brief die erste Bresche mit Ort und Zeit, die Verluste beider Seiten, den Raub und einen Rat (`Toll` in `realm/feud.rs`).

| Nr. | Schlüssel  | Name                        | Heer                      |
| --- | ---------- | --------------------------- | ------------------------- |
| 0   | `kunz`     | Kunz Kahlfuß                | Räuber mit Spießen        |
| 1   | `wulf`     | Ritter Wulf von Krähenstein | Reiter                    |
| 2   | `adelgund` | Gräfin Adelgund von Dornach | Armbrüste und Hellebarden |
| 3   | `pankraz`  | Abt Pankraz von Fettenau    | bezahlte Schwertknechte   |
| 4   | `ottokar`  | Herzog Ottokar der Eiserne  | alles, dazu Steinbüchsen  |

## Umtriebe

Nicht jeder schreibt vorher. Etwa alle drei bis fünf Minuten geschieht etwas ohne Ansage, frühestens nach dem siebten Auftrag. Es läuft immer nur ein Streich, und nie während einer Belagerung.

| `kind`    | Was geschieht                                                                   | Was hilft                                                                                       |
| --------- | ------------------------------------------------------------------------------- | ----------------------------------------------------------------------------------------------- |
| `thieves` | Diebe schleichen zum Betrieb mit dem vollsten Lager und rennen mit Säcken davon | Reiter holen sie ein, Fußvolk schneidet ihnen den Weg ab. Eine geschlossene Mauer hält sie fern |
| `torches` | Nachtbrenner zünden den Betrieb an, der am weitesten von jeder Wache steht      | Türme und Posten sehen sie früher. Ein Trupp am Brandort löscht in Sekunden                     |
| `casks`   | Ein Händler mit zwölf Fässern bittet um Einlass                                 | Ein Hinweis verrät, ob er ehrlich ist. Mit einem Trupp am Tor kann man nachsehen                |
| `hostage` | Räuber entführen den Baumeister, Großbauten ruhen                               | Zahlen, befreien oder warten: Er nörgelt so lange, bis die Räuber selbst zahlen                 |

Solange niemand etwas bemerkt hat (`seen: false`), meldet das Spiel nichts. Die Leute sind aber schon zu sehen.

Vor jeder Fehde rollt der Proviantzug (`convoy`) des Gegners über die Straße. Wer ihn mit einem Trupp abfängt, behält die Ladung, und das Heer kommt mit zwei Trupps weniger.

## Wetter

Zustand in `realm.sky`, Regeln in `sky.rs`, Zahlen für die Anzeige im Katalog unter `march.sky`. Stürme, Gewitter und Schneestürme stehen 40 Sekunden vorher als `ahead` fest. `snow` zählt den liegenden Schnee von 0 bis 100. Was mindestens liegt, würfelt jedes Jahr der Landessamen (`COVER`), ab `DEEP` bremst er die Träger. Die ersten 300 Sekunden bleiben klar. Blitze liegen mit Ort und Zeit in `bolts`. Ab Kapitel 7 können sie zünden, außer im Umkreis von zehn Schritt um Turm, Kirche oder Münster.

## Stadtmauer

Regeln in `ring.rs`, Bauplan der Maurer in `Town.survey`.

| Befehl                | Wirkung                                                                                                                               |
| --------------------- | ------------------------------------------------------------------------------------------------------------------------------------- |
| `ring {points, kind}` | steckt einen geschlossenen Ring ab. Ohne `points` schlägt der Baumeister ihn vor. `preview` liefert dazu `stakes` und den Gesamtpreis |
| `petrify`             | baut alle Palisaden nach und nach in Stein                                                                                            |
| `halt`                | verwirft, was noch nicht steht                                                                                                        |
| `raze {id}`           | trägt eine zusammenhängende Mauer ab, die Hälfte des Materials kommt zurück                                                           |

Der Vorschlag umschließt alle Häuser bis 46 Schritt um die Stammburg. Ist dafür kein Platz, bleiben die äußersten als Vorstadt draußen. Straßen, Trägerpfade und Pflaster bekommen ein Tor. Vorhandene Mauern nutzt er weiter, innere Reste (`survey.old`) fallen, wenn der neue Ring geschlossen ist. Auf abgesteckter Linie darf kein Haus gebaut werden.

Für den Titel Burgherr zählt nicht mehr der Ausbau der Burg, sondern `girded`: Vom Burgtor aus darf niemand hinausfinden, und zwei Drittel der Häuser müssen innen stehen. Die Burg hat die Stufen Wohnturm, Palas und Steinburg.

## Härte

Niemand stellt sie ein. `realm.tide.heat` (0 bis 120) sagt jederzeit, wie rau es gerade zugeht, berechnet in `tide.rs`:

| Anteil    | Woher                                                                                                      |
| --------- | ---------------------------------------------------------------------------------------------------------- |
| `skill`   | 0 bis 100. Bewegt sich mit Siegen, Verlusten, Diebstahl, Brand und Hunger, mit jeder Jahreszeit zur Mitte   |
| Atem      | ± 16 über anderthalb Jahre                                                                                 |
| `streak`  | 3 je gewonnener Fehde in Folge, höchstens 18                                                               |
| `loss`    | nach gebrochenem Tor 26 weniger, im Lauf eines halben Jahres verblassend                                   |

Im ersten Jahr endet die Skala bei 50. Alle Regeln fragen `Tide::of([ruhig, üblich, hart])`: Größe und Kraft der Heere, Abstand der Briefe, Räuber, Diebe, Wölfe, Blitz und magere Jahre. Verbrauch und Sold hängen nicht davon ab, damit man damit rechnen kann. Ob die Zahlen stimmen, zeigt ein Probespieler: `cargo test --release --test balance table -- --ignored --nocapture`, mit `LAZY=1` ohne eigene Führung.

`calm` macht daraus eine stille Mark (`Deed::Ease`): `heat` bleibt 0, Fehden und Überfälle kommen halb so oft und klein, niemand legt Feuer, halber Sold, fünf statt vier Leute je Portion. Alte Chroniken mit `trial` 0 werden still, die anderen beginnen bei einem passenden `skill`.
