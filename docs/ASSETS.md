# Grafik und Ton

## Aus der Werkstatt

Alle Gebäude, Burgen, Brücken, Mauern, Bäume, Kornfelder, Handkarren, Menschen und Ausrüstungsstücke entstehen aus Geometrie im Verzeichnis [src/world](../src/world). Die Wappenzeichnung liegt als [SVG](../public/crest.svg) vor. Spielwelt und Figuren verwenden keine importierten Modelle, Texturen oder Daten aus kommerziellen Spielen.

* [portraits.webp](../src/art/portraits.webp) ist ein Kontaktbogen der 3D-Modelle für das Baumenü. [Das Skript](../scripts/portraits.mjs) rendert ihn mit einer orthografischen Kamera.
* [aue.webp](../src/art/aue.webp) und [forst.webp](../src/art/forst.webp) sind Vorschaubilder der beiden Spielkarten aus dem [Spielrenderer](../scripts/landscapes.mjs).
* [atlas.png](../src/art/atlas.png) enthält 16 für Auenwacht mit OpenAI ImageGen erzeugte Symbole für Waren und Befehle. Die Ressource wird als Ganzes geladen. Die Schaltflächen wählen ihren Ausschnitt per CSS. Der genaue Auftrag folgt unten.
* Die fünf Tafeln im [Buch des Burgvogts](BUCH.md) sind Aufnahmen aus der laufenden Partie. [Die Bildfolge](../scripts/chronicle.mjs) bedient die tatsächlichen Spielregeln und den freien Blick über das Tal.
* Die [Klanglandschaft](../src/audio.ts) kombiniert gefiltertes Rauschen, synthetisierte Instrumente und kurze Signale. Vom Spiel werden keine Audiodateien heruntergeladen.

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

## Auftrag für das Symbolblatt

```text
Create one square game sprite atlas for a premium original medieval village building strategy game. Sixteen isolated inventory icons arranged as a perfect regular 4-by-4 grid on a completely transparent background. EXACTLY 4 even columns and 4 even rows with centers at 12.5%, 37.5%, 62.5%, 87.5% in both directions. Each object is self-contained with at least 12% empty padding on each side inside its invisible square. No labels, numbers or letters. No slot frames or UI, no floor, no borders, no visible grid. Single readable shapes. The icons will be used at 40px on dark charcoal. Hand-painted stylized semi-realistic, fine painterly strokes, crisp big silhouettes, beautiful dimensional modeling with golden warm sunlight at upper left, saturated colors, cool occlusion, thin dark outlines and glimmering edge highlights. Polished slightly exaggerated medieval illuminated game art. Keep a consistent three-quarter view and weight.
First row left to right: (1) three rough brown cut lumber logs bundled with one rope, golden ends visible. (2) small stack of angular light silver-gray stone blocks. (3) sheaf of golden wheat tied with a red ribbon. (4) round golden rustic baked bread loaf sliced on top.
Second row left to right: (1) three shiny cold steel iron ingots. (2) pile of embossed golden coins. (3) portrait bust of a friendly adult peasant man in green medieval cap. (4) a silver medieval infantry helmet with a small crimson plume.
Third row left to right: (1) large carpenter hammer crossed with a wooden saw. (2) a tiny meandering path of pale big cobblestones curving to a rustic wood direction sign with a little green grass. (3) merchant weighing scales of polished brass with two pans. (4) two sharp longswords crossed behind a blue and gold kite shield.
Last row left to right: (1) a tiny complete two-towered gray castle with cobalt blue roofs and a crimson flag. (2) an open parchment scroll with a crimson wax seal and white quill. (3) a green leather bound book with a golden leaf on the cover. (4) large stout brown medieval oak supply chest full of goods with iron straps.
All 16 are floating objects centered on their own grid cell, no spilling, no titles, no painted background. Transparent negatives.
```
