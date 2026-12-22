# Handwerk und Fehde

Entwurf der Ausgabe 0.4. Er gilt für die Hirschmark (`Mode::Realm`). Die kurzen Partien und Duelle behalten ihre einfachen Regeln.

Die Zeit ist das Jahr 1404. Pech, Armbrust und Steinbüchse sind dann belegt, und eine Fehde musste drei Tage vorher mit einem Brief angesagt werden. Deshalb kündigen sich Gegner im Spiel schriftlich an.

## Waren

Die Reihenfolge ist das Format aller Warenlisten. Die ersten sieben sind alt.

| Nr. | Ware | Nr. | Ware | Nr. | Ware |
| --- | --- | --- | --- | --- | --- |
| 0 | Holz | 6 | Taler | 12 | Kupfer |
| 1 | Stein | 7 | Quader | 13 | Pech |
| 2 | Korn | 8 | Eisenerz | 14 | Pulver |
| 3 | Mehl | 9 | Kupfererz | 15 | Hellebarden |
| 4 | Speise | 10 | Silbererz | 16 | Armbrüste |
| 5 | Eisen | 11 | Holzkohle | 17 | Schwerter |
| 18 | Bretter | 21 | Trauben | 24 | Häute |
| 19 | Hopfen | 22 | Wein | 25 | Leder |
| 20 | Bier | 23 | Wolle | 26 | Tuch |

## Neue Gebäude

| `kind` | Name | Aufgabe |
| --- | --- | --- |
| `mason` | Steinmetzhütte | 2 Stein werden 1 Quader |
| `mine` | Bergwerk | fördert, was die Ader hergibt: Eisen-, Kupfer- oder Silbererz (`vein` 0, 1, 2) |
| `kiln` | Köhlerei | aus Holz wird Holzkohle oder Pech |
| `smelter` | Schmelzhütte | Erz und Holzkohle werden Eisen, Kupfer oder Taler |
| `armoury` | Waffenschmiede | Hellebarden, Armbrüste, Schwerter |
| `drill` | Übungsplatz | Ausbildung der Truppen |
| `powder` | Pulvermühle | Holzkohle und Taler (für Salpeter und Schwefel) werden Pulver |
| `minster` | Münster | Großbau in fünf Abschnitten |

### Küche, Keller und Kleider

| `kind` | Name | Aufgabe |
| --- | --- | --- |
| `sawmill` | Sägemühle | 2 Holz werden 3 Bretter, am Wasser schneller. Bretter brauchen Schenke, Kelterei, Steinburg und Münster |
| `hops` | Hopfengarten | 1, 2, 4 Hopfen im Frühling, Sommer, Herbst. Im Winter ruht er |
| `brewery` | Brauhaus | 2 Korn und 1 Hopfen werden 4 Bier, am Wasser schneller |
| `tavern` | Schenke | schenkt je Mahlzeit 1 Fass für 14 Gäste aus. Bringt Gunst und Zapfgeld. Bei reicher Kost zuerst Wein |
| `vineyard` | Weinberg | 1 Traube im Sommer, 5 im Herbst, sonst nichts. Am Südhang schneller |
| `press` | Kelterei | 3 Trauben werden 2 Wein |
| `sheepfold` | Weidehof | Wolle oder Häute, je nach Bedarf |
| `tannery` | Gerberei | 2 Häute und 1 Holz werden 2 Leder. Braucht Wasser binnen neun Schritt. Wohnhäuser näher als zehn Schritt klagen über den Gestank |
| `weaver` | Weberei | 2 Wolle werden 2 Tuch |

Reiter kosten 2 Leder, Kettenhemden 1. Ein Ballen Tuch kleidet 12 Leute je Wintermahlzeit und halbiert das Brennholz (`borough.coats`). Das Münster nimmt je Zahltag 1 Wein und gibt 3 Taler und Ansehen.

Vor dem Angriff kann man dem Feind 20 Bier oder 10 Wein ins Lager schicken (`toast`). Er kommt dann mit drei Vierteln seiner Kraft.

Die Zunft der Brauer heißt nun Metzger. Ihre Wirkung bleibt gleich.

Betriebe mit mehreren Erzeugnissen entscheiden selbst nach Bedarf (`craft: null`). Der Spieler kann eines festlegen.

Es gibt eine begrenzte Zahl von Bautrupps. Ist keiner frei, wartet eine Baustelle (`waits`).

## Großbauten und Baumeister

Kirche, Münster und der Ausbau einer Burg brauchen einen ernannten Baumeister. Er führt immer nur einen Bau. Jeder Bauabschnitt nimmt sein Material erst zu Beginn aus dem Lager. Fehlt etwas, ruht der Bau.

- Meister Ulrich Lot: spart Stein, braucht länger.
- Meisterin Gerlind Kranz: baut schnell, verbraucht mehr.
- Meister Anselm Fiale: seine Kirchen bringen mehr Ansehen, für Burgen fehlt ihm die Geduld.

## Truppen

Neu sind Schwertknechte (`sword`), Hellebardiere (`halberd`), Armbrustschützen (`crossbow`) und die Steinbüchse (`gun`). Jeder Trupp kann auf dem Übungsplatz eine Schule lernen (`wall` standfest, `pace` Eilmarsch, `blade` Waffenmeister) und wird durch Kämpfe erfahrener (`feats`). Alle zwei Minuten wird Sold fällig.

Am Tor hilft der Pechkessel. Jeder Guss verbraucht ein Pech.

## Fehden

Fünf Herren schreiben Fehdebriefe. Der Brief nennt Tag, Ziel und Forderung. Man zahlt oder antwortet. Danach sammelt sich das Heer sichtbar an der Straße und kann dort überfallen werden, ehe es marschiert. Wer oft genug verliert, schwört Urfehde.

| Nr. | Schlüssel | Name | Heer |
| --- | --- | --- | --- |
| 0 | `kunz` | Kunz Kahlfuß | Räuber mit Spießen |
| 1 | `wulf` | Ritter Wulf von Krähenstein | Reiter |
| 2 | `adelgund` | Gräfin Adelgund von Dornach | Armbrüste und Hellebarden |
| 3 | `pankraz` | Abt Pankraz von Fettenau | bezahlte Schwertknechte |
| 4 | `ottokar` | Herzog Ottokar der Eiserne | alles, dazu Steinbüchsen |

## Umtriebe

Nicht jeder schreibt vorher. Etwa alle drei bis fünf Minuten geschieht etwas ohne Ansage, frühestens nach dem siebten Auftrag. Es läuft immer nur ein Streich, und nie während einer Belagerung.

| `kind` | Was geschieht | Was hilft |
| --- | --- | --- |
| `thieves` | Diebe schleichen zum Betrieb mit dem vollsten Lager und rennen mit Säcken davon | Reiter holen sie ein, Fußvolk schneidet ihnen den Weg ab. Eine geschlossene Mauer hält sie fern |
| `torches` | Nachtbrenner zünden den Betrieb an, der am weitesten von jeder Wache steht | Türme und Posten sehen sie früher. Ein Trupp am Brandort löscht in Sekunden |
| `casks` | Ein Händler mit zwölf Fässern bittet um Einlass | Ein Hinweis verrät, ob er ehrlich ist. Mit einem Trupp am Tor kann man nachsehen |
| `hostage` | Räuber entführen den Baumeister, Großbauten ruhen | Zahlen, befreien oder warten: Er nörgelt so lange, bis die Räuber selbst zahlen |

Solange niemand etwas bemerkt hat (`seen: false`), meldet das Spiel nichts. Die Leute sind aber schon zu sehen.

Vor jeder Fehde rollt der Proviantzug (`convoy`) des Gegners über die Straße. Wer ihn mit einem Trupp abfängt, behält die Ladung, und das Heer kommt mit zwei Trupps weniger.

## Härte

Beim Aufbruch in ein neues Land wählt man `trial`: 0 gemächlich, 1 ritterlich, 2 eisern. Das ändert Stärke und Abstand der Angriffe sowie den Verbrauch.
