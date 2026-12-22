# Grafik und Ton

## Aus der Werkstatt

Alle Gebäude, Burgen, Brücken, Mauern, Bäume, Kornfelder, Handkarren, Menschen und Ausrüstungsstücke entstehen aus Geometrie im Verzeichnis [src/world](../src/world). Die Wappenzeichnung liegt als [SVG](../public/crest.svg) vor. Spielwelt und Figuren verwenden keine importierten Modelle, Texturen oder Daten aus kommerziellen Spielen.

* [portraits.webp](../src/art/portraits.webp) ist ein Kontaktbogen der 3D-Modelle für das Baumenü. [Das Skript](../scripts/portraits.mjs) rendert ihn mit einer orthografischen Kamera.
* [aue.webp](../src/art/aue.webp) und [forst.webp](../src/art/forst.webp) sind Vorschaubilder der beiden Spielkarten aus dem [Spielrenderer](../scripts/landscapes.mjs).
* [boughs.png](../src/art/boughs.png) enthält vier eigens gezeichnete Zweige von Eiche, Buche, Birke und Tanne. Sie sitzen auf dreidimensionalen Ästen und werfen auch beim Windstoß feine Schatten.
* [atlas.png](../src/art/atlas.png) enthält 16 für Auenwacht mit OpenAI ImageGen erzeugte Symbole für Waren und Befehle. Die Ressource wird als Ganzes geladen. Die Schaltflächen wählen ihren Ausschnitt per CSS. Der genaue Auftrag folgt unten.
* Die Brustbilder in [public/portraits](../public/portraits) hat ein Bildmodell von OpenAI nach eigenen Beschreibungen gemalt: die fünf Fehdeherren, die drei Baumeister und den Fasshändler. Alle Gesichter sind erfunden.
* Die fünf Tafeln im [Buch des Burgvogts](BUCH.md) sind Aufnahmen aus der laufenden Partie. [Die Bildfolge](../scripts/chronicle.mjs) bedient die tatsächlichen Spielregeln und den freien Blick über das Tal.
* Musik, Stimmen und Geräusche haben ihre [eigene Seite weiter unten](#klang).

Die ersten drei Befehle im folgenden Block bereiten die Umgebung vor. Mit den restlichen lassen sich Vorschaubilder und App-Symbole neu erzeugen.

```sh
npm ci
npm run wasm
npx playwright install chromium
node scripts/portraits.mjs
node scripts/landscapes.mjs
node scripts/icons.mjs
node scripts/chronicle.mjs
```

Die lokalen Schriften Alegreya, Cinzel und Source Sans 3 stehen unter der SIL Open Font License. Siehe die [mitgelieferten Lizenztexte](../public/licenses) für die Schriften, Three.js, QRCodeGenerator, die Tauri-API und die Rust-Abhängigkeiten. Der eigene Code steht unter der [MIT-Lizenz](../LICENSE). Die eigenen Grafiken dürfen im selben Umfang verwendet werden, soweit Rechte daran bestehen.

## Klang

Alle Dateien liegen unter [public/voice](../public/voice), [public/music](../public/music) und [public/sound](../public/sound). Das Spiel lädt sie erst, wenn sie gebraucht werden. Bis dahin und ohne Netz springen im Browser erzeugte Klänge aus [soundings.ts](../src/soundings.ts) und [audio.ts](../src/audio.ts) ein. Die Werkzeuge dazu stehen in [scripts/audio](../scripts/audio).

### Stimmen

Die 343 gesprochenen Zeilen stammen aus dem Sprachmodell [Qwen3-TTS 1.7B](https://huggingface.co/Qwen/Qwen3-TTS-12Hz-1.7B-VoiceDesign) (Apache-2.0) und wurden auf dem eigenen Rechner erzeugt. Jede Stimme ist erfunden: [roles.json](../scripts/audio/roles.json) beschreibt sie in Worten, [voices.py](../scripts/audio/voices.py) lässt sie eine Probe sprechen und danach ihre Zeilen. Als Vorlagen dienen ausschließlich synthetische Stimmen. In [takes.json](../scripts/audio/takes.json) stehen ausgewählte Fassungen, die Satzzeichen für den Vortrag und gegebenenfalls die zweite synthetische Vorlage für den Tonfall eines Ausrufs. [finish.py](../scripts/audio/finish.py) hört jede Zeile mit einer Spracherkennung ab und gleicht Lautstärke und Länge an. Die Kommandos auf dem Übungsplatz und der Jubel beim Fest entstammen derselben Besetzung. Das Marktgemurmel kommt aus Siegburg.

### Musik

Die vierzehn Stücke in [score.py](../scripts/audio/score.py) sind für Auenwacht geschrieben und stehen unter der [MIT-Lizenz](../LICENSE). Sie erklingen auf Instrumenten aus zwei Sammlungen von Versilian Studios, beide unter CC0 1.0: der [Versilian Community Sample Library](https://github.com/sgossner/VCSL) und der [VSCO 2 Community Edition](https://github.com/sgossner/VSCO-2-CE). Von dort kommen auch das Horn vom Wachturm, die kurzen Streicherbögen, das tiefe Horn im Lager, die Glocke der Schafherde, die Trommeln der Marschkolonne und des Spielmanns und das Holz unter den Schaltflächen.

### Aufnahmen

[effects.py](../scripts/audio/effects.py) schneidet, reinigt und stimmt die folgenden Aufnahmen ab. Alle sind also bearbeitet. Zum Grillenchor kommen einzelne synthetische Zirplaute hinzu. Den Applaus erzeugt das Skript selbst. Für die Gattersäge treffen Säge und Wasserrad zusammen. Der Webstuhl besteht aus Holzanschlägen und Hobelzügen. Wasser und synthetische Blasen bilden den Braukessel, Fass und Wagen das Rollen. Der Krug klingt mit einer künstlichen Tonresonanz nach. In der Schenke mischt sich das Lachen mit Stimmen vom Markt. Beim Austreiben der Linde raschelt Laub unter der Harfe. Den Zunftbrief besiegeln zwei künstliche Wachstropfen und ein Holzschlag. Bei Hunger bleiben nur vier gedämpfte Stimmen aus der Marktaufnahme über dem Wind. Der Dachbrand kombiniert Schmiede und Lagerfeuer, der Löscheimer Uferwasser und dampfendes Eisen.

| Klang | Aufnahme | Urheber | Lizenz |
| --- | --- | --- | --- |
| Klingen | [Sword Clash (Gravity Sound)](https://commons.wikimedia.org/wiki/File:Sword_Clash_(Gravity_Sound).mp3) | Gravity Sound | CC BY 4.0 |
| Klingen | [Sword Clash 2 (Gravity Sound)](https://commons.wikimedia.org/wiki/File:Sword_Clash_2_(Gravity_Sound).mp3) | Gravity Sound | CC BY 4.0 |
| Klingen | [Sword Clash 3 (Gravity Sound)](https://commons.wikimedia.org/wiki/File:Sword_Clash_3_(Gravity_Sound).mp3) | Gravity Sound | CC BY 4.0 |
| Klingen | [Sword Clash 4 (Gravity Sound)](https://commons.wikimedia.org/wiki/File:Sword_Clash_4_(Gravity_Sound).mp3) | Gravity Sound | CC BY 4.0 |
| Klingen | [Sword Clash 5 (Gravity Sound)](https://commons.wikimedia.org/wiki/File:Sword_Clash_5_(Gravity_Sound).mp3) | Gravity Sound | CC BY 4.0 |
| Amboss, schwer | [WWS Blacksmith8217sanvil](https://commons.wikimedia.org/wiki/File:WWS_Blacksmith8217sanvil.ogg) | Work With Sounds / La Fonderie | CC BY 4.0 |
| Amboss, leicht | [WWS Smithysteelforging2](https://commons.wikimedia.org/wiki/File:WWS_Smithysteelforging2.ogg) | Work With Sounds / Museum of Municipal Engineering | CC BY 4.0 |
| Blasebalg | [WWS Smithyblacksmithbellows1](https://commons.wikimedia.org/wiki/File:WWS_Smithyblacksmithbellows1.ogg) | Work With Sounds / Museum of Municipal Engineering | CC BY 4.0 |
| Löschtrog | [WWS Waterpouredonthefireforge](https://commons.wikimedia.org/wiki/File:WWS_Waterpouredonthefireforge.ogg) | Work With Sounds / La Fonderie | CC BY 4.0 |
| Axt, Scheite | [Sněžné, Vysočina, Czech Republic - chopping wood in the shed](https://archive.org/details/aporee_47547_54025) | martinpufin | gemeinfrei (PDM 1.0) |
| Meißel | [WWS Wheelwrightwoodchiseling](https://commons.wikimedia.org/wiki/File:WWS_Wheelwrightwoodchiseling.ogg) | Work With Sounds / Museum of Municipal Engineering | CC BY 4.0 |
| Wasserrad | [WWS FloatingmillwaterwheelIslandofLove](https://commons.wikimedia.org/wiki/File:WWS_FloatingmillwaterwheelIslandofLove.ogg) | Work With Sounds / Technical Museum of Slovenia | CC BY 4.0 |
| Lachen in der Schenke | [Laughter and clearing voice](https://commons.wikimedia.org/wiki/File:Laughter_and_clearing_voice.ogg) | ezwa | gemeinfrei |
| Säge | [WWS Wheelwrightwoodsaw](https://commons.wikimedia.org/wiki/File:WWS_Wheelwrightwoodsaw.ogg) | Work With Sounds / Museum of Municipal Engineering | CC BY 4.0 |
| Hobel | [WWS Wheelwrightwoodplaning](https://commons.wikimedia.org/wiki/File:WWS_Wheelwrightwoodplaning.ogg) | Work With Sounds / Museum of Municipal Engineering | CC BY 4.0 |
| Hammer | [WWS Shoemakerhammeringwoodennails](https://commons.wikimedia.org/wiki/File:WWS_Shoemakerhammeringwoodennails.ogg) | Work With Sounds / Technical Museum of Slovenia | CC BY 4.0 |
| Klopfen, Rumpeln, dumpfer Treffer | [WWS Woodenbarrel](https://commons.wikimedia.org/wiki/File:WWS_Woodenbarrel.ogg) | Work With Sounds / La Fonderie | CC BY 4.0 |
| Rumpeln | [Closing an old door](https://commons.wikimedia.org/wiki/File:Closing_an_old_door.ogg) | ezwa | gemeinfrei |
| Knarren, Ächzen | [WWS Creakingfloors](https://commons.wikimedia.org/wiki/File:WWS_Creakingfloors.ogg) | Work With Sounds / Torsten Nilsson | CC BY 4.0 |
| Hahn | [Medium rooster crowing](https://commons.wikimedia.org/wiki/File:Medium_rooster_crowing.ogg) | alys | gemeinfrei |
| Hahn | [Small rooster crowing](https://commons.wikimedia.org/wiki/File:Small_rooster_crowing.ogg) | alys | gemeinfrei |
| Hühner | [Hen announcing shes lain an egg](https://commons.wikimedia.org/wiki/File:Hen_announcing_shes_lain_an_egg.ogg) | alys | gemeinfrei |
| Hühner | [WWS Poultryenclosure](https://commons.wikimedia.org/wiki/File:WWS_Poultryenclosure.ogg) | Work With Sounds / Museum of Municipal Engineering | CC BY 4.0 |
| Gänse | [Geese Honking (distant)](https://commons.wikimedia.org/wiki/File:Geese_Honking_(distant).ogg) | U.S. Fish and Wildlife Service | gemeinfrei |
| Schafe | [Eifelzoo, 54597, Deutschland - Soay-Schafe / Soay sheep](https://archive.org/details/aporee_28756_33123) | Matthes | gemeinfrei (PDM 1.0) |
| Schafe | [Sheep bleating](https://commons.wikimedia.org/wiki/File:Sheep_bleating.ogg) | earthcalling | gemeinfrei |
| Schafe | [WWS Cattleshed](https://commons.wikimedia.org/wiki/File:WWS_Cattleshed.ogg) | Work With Sounds / Museum of Municipal Engineering | CC BY 4.0 |
| Schafe | [Corner of a sheep field in summer](https://commons.wikimedia.org/wiki/File:Corner_of_a_sheep_field_in_summer.ogg) | earthcalling | gemeinfrei |
| Wiehern | [Stoppenberg, Essen, Deutschland - essen, bruch street, horse stable](https://archive.org/details/aporee_23393_27160) | Frank Schulte | gemeinfrei (PDM 1.0) |
| Hufe | [WWS Clatterofhorseshoesonthepavement](https://commons.wikimedia.org/wiki/File:WWS_Clatterofhorseshoesonthepavement.ogg) | Work With Sounds / Museum of Municipal Engineering | CC BY 4.0 |
| Waldkauz | [Fen Covert, Halesworth IP19 9NF, UK - Tawny owl in the darkening wood](https://archive.org/details/aporee_40802_46577) | Peter Cusack | gemeinfrei (PDM 1.0) |
| Krähen | [Ticino River Park, Pavia, Italy - approaching crows nearby the river](https://archive.org/details/aporee_15133_17657) | Giovanni Raciti | gemeinfrei (PDM 1.0) |
| Amsel | [Common Blackbird song (Turdus merula)](https://commons.wikimedia.org/wiki/File:Common_Blackbird_song_(Turdus_merula).ogg) | Diana Tudor | CC BY 4.0 |
| Singdrossel | [Song thrush and woodpecker drumming, Vogelsang, ex Soviet base, Germany - Song thrush and woodpecker drumming](https://archive.org/details/aporee_27852_32098) | Peter Cusack | gemeinfrei (PDM 1.0) |
| Nachtigall | [Moabit, Berlin, Germany - Midnight nightingale, crystal clear](https://archive.org/details/aporee_13424_15672) | Peter Cusack | gemeinfrei (PDM 1.0) |
| Specht | [Punnetts Town, UK - Great Spotted Woodpecker Drumming](https://archive.org/details/aporee_34945_40172) | rubicana | gemeinfrei (PDM 1.0) |
| ferner Donner | [Gentle wind after shower accompanied by thunders](https://commons.wikimedia.org/wiki/File:Gentle_wind_after_shower_accompanied_by_thunders.ogg) | CutSomeSlackenstein | CC BY 4.0 |
| Kirchenglocke, kleine Glocke | [WWS Bellfoundry8211firsttrialofthebell](https://commons.wikimedia.org/wiki/File:WWS_Bellfoundry8211firsttrialofthebell.ogg) | Work With Sounds / Museum of Municipal Engineering | CC BY 4.0 |
| Hieb, Pfeil | [Sword Swipe (Gravity Sound)](https://commons.wikimedia.org/wiki/File:Sword_Swipe_(Gravity_Sound).mp3) | Gravity Sound | CC BY 4.0 |
| Bach | [Heinerscheid, Luxemburg - Kalborn, Kalborn Mill, small stream](https://archive.org/details/aporee_14413_16780) | Frank Schulte | gemeinfrei (PDM 1.0) |
| Seeufer | [Rubikiai lake, Lithuania, shore sand](https://archive.org/details/aporee_54205_61969) | alas23/sala | gemeinfrei (PDM 1.0) |
| Wind | [Tandel, Luxemburg - Longsdorf, wind coming up the hill](https://archive.org/details/aporee_14378_16732) | Frank Schulte | gemeinfrei (PDM 1.0) |
| Wind im Winter | [Former rail line, Jindřichovice pod Smrkem, Czechia - wind in the forest trees](https://archive.org/details/aporee_37592_43037) | john grzinich | gemeinfrei (PDM 1.0) |
| Wald im Wind | [Vastse-Kuuste, Põlva County, Estonia - Wind in forest](https://archive.org/details/aporee_27288_31439) | Veljo Runnel | gemeinfrei (PDM 1.0) |
| Vögel am Morgen | [Dlouhý Důl 21, 407 47 Krásná Lípa, Czechia - Birds dawn chorus and wesps](https://archive.org/details/aporee_49119_55971) | Milos Vojtěchovsky | gemeinfrei (PDM 1.0) |
| Vögel am Tag | [Erlangen, Deutschland - birds at moenau forest](https://archive.org/details/aporee_17972_20879) | schnaitheim | gemeinfrei (PDM 1.0) |
| Frösche | [Night with frogs, Tartu, Estonia - Frog chorus](https://archive.org/details/aporee_17778_20664) | Veljo Runnel | gemeinfrei (PDM 1.0) |
| Regen | [Howwell wood, Hemsworth, UK - Rain in forest](https://archive.org/details/aporee_25787_29851) | RorySmith | gemeinfrei (PDM 1.0) |
| Mahlwerk | [WWS FloatingmillgrindingstonesIslandofLove](https://commons.wikimedia.org/wiki/File:WWS_FloatingmillgrindingstonesIslandofLove.ogg) | Work With Sounds / Technical Museum of Slovenia | CC BY 4.0 |
| Schmiedefeuer | [WWS Fireoftheforge](https://commons.wikimedia.org/wiki/File:WWS_Fireoftheforge.ogg) | Work With Sounds / La Fonderie | CC BY 4.0 |
| Lagerfeuer | [Dartington, Devon, UK - soundcamp2015dartington crackling fire](https://archive.org/details/aporee_27776_32009) | TonyW | gemeinfrei (PDM 1.0) |
| Erzkarren | [WWS Woodenwagon.ogg](https://commons.wikimedia.org/wiki/File:WWS_Woodenwagon.ogg) | Work With Sounds / Museum of Municipal Engineering | CC BY 4.0 |
| Teig | [WWS Bakery8211kneadingthedoughinapot1.ogg](https://commons.wikimedia.org/wiki/File:WWS_Bakery8211kneadingthedoughinapot1.ogg) | Work With Sounds / Museum of Municipal Engineering | CC BY 4.0 |
| Backofen | [WWS Bakeryputtingbreadintothebreadoven4.ogg](https://commons.wikimedia.org/wiki/File:WWS_Bakeryputtingbreadintothebreadoven4.ogg) | Work With Sounds / Museum of Municipal Engineering | CC BY 4.0 |
| Sold | [Coins dropped on wooden floor.ogg](https://commons.wikimedia.org/wiki/File:Coins_dropped_on_wooden_floor.ogg) | ezwa | gemeinfrei |
| Schwein | [Pig grunt - Erdie.ogg](https://commons.wikimedia.org/wiki/File:Pig_grunt_-_Erdie.ogg) | erdie | CC BY 3.0 |
| Ziege | [Herd of goats bleating.ogg](https://commons.wikimedia.org/wiki/File:Herd_of_goats_bleating.ogg) | stephan | gemeinfrei |
| Katze | [Meow of a pleading cat.oga](https://commons.wikimedia.org/wiki/File:Meow_of_a_pleading_cat.oga) | Heismark | gemeinfrei |
| Büchse | [01 Salute Cannon Reveille.ogg](https://commons.wikimedia.org/wiki/File:01_Salute_Cannon_Reveille.ogg) | US Military Academy, The Hellcats | gemeinfrei |
| Rinder | [Cattle Market, St Joseph, MO, USA - Cows mooing in a stockyard in St Joseph, Missouri, USA.](https://archive.org/details/aporee_38610_44123) | Felix BLUME | gemeinfrei (PDM 1.0) |
| Hund | [Colonel's House (south side), Kłodzko, Poland - 940 dog barking](https://archive.org/details/aporee_60407_69381) | Piotrek Zyla | gemeinfrei (PDM 1.0) |
| Markt | [Siegburg, Deutschland - Rundgang über den mittelalterlichen Weihnachtsmarkt / Stroll through the medieval Christmas market](https://archive.org/details/aporee_26642_30743) | Matthes | gemeinfrei (PDM 1.0) |
| Grillen | [La Coursonnière, 35140 Saint-Ouen-des-Alleux, France - Crickets Chorus near the Couesnon.](https://archive.org/details/aporee_50831_57991) | Guillaume Capsowl Voisin | gemeinfrei (PDM 1.0) |

„Work With Sounds“ ist ein Vorhaben europäischer Technikmuseen, die Klänge verschwindender Arbeit bewahren. Der Nachweis für alle Aufnahmen unter [CC BY 3.0](https://creativecommons.org/licenses/by/3.0/) und [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/) liegt dem Spiel als [Klang.txt](../public/licenses/Klang.txt) bei.

## Auftrag für das Symbolblatt

```text
Create one square game sprite atlas for a premium original medieval village building strategy game. Sixteen isolated inventory icons arranged as a perfect regular 4-by-4 grid on a completely transparent background. EXACTLY 4 even columns and 4 even rows with centers at 12.5%, 37.5%, 62.5%, 87.5% in both directions. Each object is self-contained with at least 12% empty padding on each side inside its invisible square. No labels, numbers or letters. No slot frames or UI, no floor, no borders, no visible grid. Single readable shapes. The icons will be used at 40px on dark charcoal. Hand-painted stylized semi-realistic, fine painterly strokes, crisp big silhouettes, beautiful dimensional modeling with golden warm sunlight at upper left, saturated colors, cool occlusion, thin dark outlines and glimmering edge highlights. Polished slightly exaggerated medieval illuminated game art. Keep a consistent three-quarter view and weight.
First row left to right: (1) three rough brown cut lumber logs bundled with one rope, golden ends visible. (2) small stack of angular light silver-gray stone blocks. (3) sheaf of golden wheat tied with a red ribbon. (4) round golden rustic baked bread loaf sliced on top.
Second row left to right: (1) three shiny cold steel iron ingots. (2) pile of embossed golden coins. (3) portrait bust of a friendly adult peasant man in green medieval cap. (4) a silver medieval infantry helmet with a small crimson plume.
Third row left to right: (1) large carpenter hammer crossed with a wooden saw. (2) a tiny meandering path of pale big cobblestones curving to a rustic wood direction sign with a little green grass. (3) merchant weighing scales of polished brass with two pans. (4) two sharp longswords crossed behind a blue and gold kite shield.
Last row left to right: (1) a tiny complete two-towered gray castle with cobalt blue roofs and a crimson flag. (2) an open parchment scroll with a crimson wax seal and white quill. (3) a green leather bound book with a golden leaf on the cover. (4) large stout brown medieval oak supply chest full of goods with iron straps.
All 16 are floating objects centered on their own grid cell, no spilling, no titles, no painted background. Transparent negatives.
```

## Die Vorlage für die vier Zweige

Die Malanweisung für das zweite mit OpenAI ImageGen entstandene Blatt lautete wie folgt.

```text
Create one square transparent 2 by 2 texture atlas of four original realistic yet lovingly painterly individual leafy sprays for a high-quality central European medieval 3D landscape game. Fill the image with four completely isolated cutout branch fans of equal size in an exact invisible grid of four equal SQUARE quadrants. Actual alpha transparency background in all gaps. Each quadrants' single short branch STEM starts at BOTTOM CENTER of its quadrant and spreads UPWARDS into an irregular softly triangular rounded organic fan of many small leaves or needles seen from the flat front at a slightly overhead angle. One spray is one small half-metre branch tip, NEVER an entire tree. Do not rotate. Center each in its own square cell and keep the furthest tips inside with a thin consistent margin of 3-5% of the cell width. TOP LEFT an oak branch fan with 35-45 overlapping little lobed oak leaves, warm mid forest green with light golden green edges, visible branching fine russet twigs slightly exposed near base. TOP RIGHT one slightly airier beech spray of 50-70 small overlapping elliptic medium green beech leaves mixed angular directions, interlacing delicate forked twigs. BOTTOM LEFT one delicate silver birch spray splayed outward resembling lace, 65-85 tiny serrated bright yellow green diamond leaves and fine pale brown twigs. BOTTOM RIGHT one full dark spruce fir bough, tiny rich thin forked sprays of dark blue-green and spring green needles fanning with many lateral branches. Think richly detailed semi-realistic botanical gouache on a completely transparent background, soft ambient diffuse illumination and crisp edges, no cast shadows, gentle 3D shape, high local contrast, light clearly separated from the shaded interior, no black linework. Each fan approx 60-70 percent foliage and 30-40 percent authentic negative space peeking through irregularly. The middle of each fan is fairly dense, edges are very irregular and airy. Generous scale. Absolutely no border, no labels, no trunk, no root, no lines, no squares, no shadows on background, no division, no environmental features. Transparent background.
```
