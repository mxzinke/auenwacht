// The things of the valley at their true size. Every model is built alone
// and measured in metres, beside a grown-up and the size it has in life.
// node scripts/dinge.mjs [root] [old]  (root: another checkout, for a before;
// old: fruit and doors at the sizes the old call sites passed)
import { createServer } from 'vite'
import { resolve } from 'node:path'

const root = resolve(process.argv[2] || '.')
// Sizes the call sites pass: fruit as the stalls lay it out, the cottage door.
const site =
  process.argv[3] === 'old'
    ? { apple: 0.036, cabbage: 0.074, door: [0.63, 1.09] }
    : { apple: 0.021, cabbage: 0.05, door: [0.54, 1.0] }
// Figures are 0.85 units from sole to crown, a grown-up is 1.7 m.
const metre = 0.5
const server = await createServer({
  root,
  configFile: false,
  logLevel: 'error',
  appType: 'custom',
  server: { middlewareMode: true, hmr: false },
  optimizeDeps: { noDiscovery: true },
  // Private builders are measured too: every top-level function is exported.
  plugins: [
    {
      name: 'open',
      transform(code, id) {
        if (!id.includes('/src/world/')) return
        return code.replace(/^function (\w+)/gm, 'export function $1')
      },
    },
  ],
})
const load = name => server.ssrLoadModule('/src/world/' + name + '.ts')
try {
  const { Kit } = await load('kit')
  const { HouseKit } = await load('details')
  const [props, details, houses, caravan, landmarks, fair, cellar, stable, seat, trades, crafts] = await Promise.all(
    [
      'props',
      'details',
      'houses',
      'caravan',
      'landmarks',
      'fair',
      'cellar',
      'stable',
      'seat',
      'trades',
      'crafts',
    ].map(load)
  )
  const fn = (mod, name) => mod[name] ?? (() => {})
  /** label, builder, what it is in life */
  const things = [
    ['Erwachsener (Figur mann.bin × 0,966)', null, '1,7 m'],
    ['Fass', m => props.barrel(m, 0, 0, 0), 'H 0,9, Ø 0,6'],
    ['Kiste', m => props.crate(m, 0, 0, 0), '0,6–0,8 × 0,4–0,5'],
    ['Sack, voll', m => props.sack(m, 0, 0, 0), 'H 0,7–0,8, B 0,45'],
    ['Sack, offen', m => props.sack(m, 0, 0, 0, 1, { open: 0xd9b870 }), 'H 0,6, Ø 0,45'],
    ['Korb', m => props.basket(m, 0, 0, 0), 'Ø 0,4–0,5, H 0,3 (+Henkel)'],
    ['Eimer', m => props.bucket(m, 0, 0, 0), 'Ø 0,3, H 0,3'],
    ['Leiter 2 m', m => props.ladder(m, [0, 0, 0], [0, 1.0, 0.25]), 'B 0,4–0,45, Sprosse 0,3'],
    ['Schaufel 1,3 m', m => props.implement(m, 'shovel', [0, 0, 0], [0, 0.6, 0.1]), 'L 1,3, Blatt 0,25'],
    ['Stamm', m => props.log(m, [0, 0.1, -0.6], [0, 0.1, 0.6], 0.1), 'Ø 0,3–0,5'],
    ['Brennholzstapel', m => props.firewood(m, 0, 0, 0, 0.9, 0.6), 'Scheit 0,33 lang'],
    ['Heuschober', m => props.haystack(m, 0, 0, 0, 0.5, 0.98), 'Ø 3, H 3–4'],
    ['Hocke (Garben)', m => props.stook(m, 0, 0, 0), 'H 1,1–1,3'],
    ['Bienenkorb (Strohstülper)', m => props.skep(m, 0, 0, 0), 'Ø 0,4, H 0,4'],
    ['Apfel (Steige, Festtafel)', m => props.apple(m, 0, 0, 0, site.apple, 0xa92c1d), 'Ø 0,08'],
    ['Kohlkopf (Steige)', m => props.cabbageHead(m, 0, 0, 0, site.cabbage), 'Ø 0,2–0,25'],
    ['Kürbis', m => props.pumpkin(m, 0, 0, 0, 0.085), 'Ø 0,3–0,4'],
    ['Rübe', m => props.turnip(m, 0, 0, 0, 0.04), 'Ø 0,08–0,12'],
    ['Zwiebel', m => props.onion(m, 0, 0, 0, 0.034), 'Ø 0,06–0,08'],
    ['Brotlaib (Marktstand, s 0,8)', m => props.loaf(m, 0, 0, 0, 0.8), 'L 0,3, H 0,12'],
    ['Käselaib', m => props.cheese(m, 0, 0, 0, 0.085), 'Ø 0,3–0,4, H 0,1'],
    ['Stoffballen (Marktstand)', m => props.bolt(m, 0, 0, 0, 0.062, 0.36, 0x3f5f86), 'L 0,6–0,7, Ø 0,15'],
    ['Steige mit Äpfeln', m => props.tray(m, 0, 0, 0, 0.335, 0.52, 'apple'), '0,4 × 0,6, H 0,15'],
    ['Wagenrad (Karren)', m => details.wheel(m, 0, 0.3, 0, 0.3), 'Ø 1,1–1,3'],
    ['Karren mit Säcken', m => details.cart(m, 0, 0, 0, 0, 'sacks'), 'Kasten 2–2,5 × 1,2, Deichsel ~2'],
    ['Karren mit Heu', m => details.cart(m, 0, 0, 0, 0, 'hay'), 'wie oben'],
    ['Händlerwagen (caravan, Kasten)', m => m.copy?.(caravan.wagonBed(0xa93a28).cart), 'Kasten 2,4 × 1,3, Rad Ø 1,3'],
    ['Holzstoß (timber 3)', m => details.timber(m, 0, 0, 0), 'Stämme 2,5–3 lang'],
    ['Laterne', m => details.lantern(m, 0, 0, 0), 'H 0,35–0,45'],
    ['Brunnen', m => details.well(m), 'Kranz Ø 1,8–2,2, H 0,8, Dach ~3'],
    ['Zaun 2,4 m', m => details.fence(m, [0, 0, 0], [1.2, 0, 0]), 'H 1,1–1,2'],
    ['Tür (Wohnhaus)', m => details.door(m, 0, 0, 0, ...site.door), 'B 0,9–1,1, H 1,9–2,1'],
    ['Schornstein (h 1,6)', m => details.chimney(m, 0, 0, 0, 1.6, false), 'Kopf 0,5–0,7'],
    ['Pflanzkasten', m => details.planter(m, 0, 0, 0), 'L 0,9–1,2, H 0,2'],
    ['Markisendach (awning 1,92)', m => houses.awning(m, 0, 1.43, 0, 1.92, 0.93, 0xa93a28), ''],
    ['Marktstand (Markt, houses.ts)', m => houses.stall(m, 0, 0), 'B 2–2,5, Tisch 0,85, Dach 2,1–2,3'],
    ['Marktstand (Weiler, landmarks.ts)', m => landmarks.stall(m, 0, 0, 0, 0xa93a28, 1.32, true, true), 'wie oben'],
    ['Festtafel (fair.ts)', m => fair.table(m, 0, 0, 0, 0xa93a28, true), 'Tisch 0,75, Bank 0,45'],
    ['Wirtshaustisch (cellar.ts)', m => cellar.table(m, 0, 0, 0, 3), 'Tisch 0,75, Bank 0,45'],
    ['Bottich (Brauerei)', m => cellar.tub(m, 0, 0, 0.3, 0.5, 0x6a4a2a), 'Ø 1–1,5, H 0,8–1'],
    ['Strohballen (Stall)', m => stable.bale(m, 0, 0, 0, 0), '0,9 × 0,45 × 0,35'],
    ['Tränke (Stall)', m => stable.trough(m, 0, 0), 'L 1,5–2, H 0,5–0,6'],
    ['Hackklotz mit Axt', m => seat.choppingBlock(m, 0, 0), 'Klotz Ø 0,4–0,5, H 0,5'],
    ['Wäscheleine', m => seat.laundry(m, [-0.8, 0.9, 0], [0.8, 0.9, 0]), 'Leine 1,7–1,9 hoch'],
    ['Bienenstand (trades.ts)', m => trades.beehive(m, 0, 0), 'Bank 0,4, Korb 0,4'],
    ['Fässchen (Pulvermühle)', m => crafts.keg(m, 0, 0, 0, false), 'H 0,5'],
  ]
  const rows = []
  for (const [label, build, life] of things) {
    if (!build) {
      rows.push([label, '0,85 u', '1,70', '', '', '', life])
      continue
    }
    const m = new HouseKit()
    if (label.startsWith('Händlerwagen')) {
      const cart = caravan.wagonBed(0xa93a28).cart
      const { lo, hi } = cart.extent()
      const tris = cart.mark().i / 3
      rows.push([label, '', ...[0, 1, 2].map(a => ((hi[a] - lo[a]) / metre).toFixed(2)), String(tris), life])
      continue
    }
    try {
      build(m)
    } catch (e) {
      rows.push([label, 'Fehler: ' + e.message, '', '', '', '', life])
      continue
    }
    const { lo, hi } = m.extent()
    const coarse = m.mark().i / 3
    const fine = new Kit()
    for (const job of m.work) job(fine, true)
    const tris = coarse + fine.mark().i / 3
    rows.push([
      label,
      '',
      ...[0, 1, 2].map(a => ((hi[a] - lo[a]) / metre).toFixed(2)),
      tris + (fine.mark().i ? ' (' + coarse + ')' : ''),
      life,
    ])
  }
  console.log('| Ding | | Breite m | Höhe m | Tiefe m | Dreiecke (grob) | Soll |')
  console.log('| --- | --- | ---: | ---: | ---: | ---: | --- |')
  for (const r of rows) console.log('| ' + r.join(' | ') + ' |')
} finally {
  await server.close()
}
