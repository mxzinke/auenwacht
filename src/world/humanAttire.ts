/** What a skinned townsperson wears: which parts of the one body mesh are
 * shown, the dyes per material slot, face shape and build. A pure function
 * of the person, so the person card and the figure always agree. */

/** Bit numbers of the part mask, as scripts/people/build.py has them. */
export const PARTS = [
  'body',
  'shirt',
  'shoes',
  'belt',
  'tunic',
  'wams',
  'smock',
  'pouch',
  'beard',
  'hair',
  'coif',
  'hood',
  'felt',
  'straw',
  'cap',
  'veil',
  'kerchief',
  'braid',
  'thighs',
  'apron',
  'gown',
  'helm',
  'gambeson',
  'skirt',
] as const
export type Part = (typeof PARTS)[number]

export interface Attire {
  female: boolean
  mask: number
  parts: Part[]
  /** rgb per slot (skin, hair, eye, cloth1, cloth2, cloth3, leather, linen,
   * hose, hat), linear multipliers of the painted atlas */
  dyes: [number, number, number][]
  /** weights of the face shapes: two faces, nose and chin, age */
  face: [number, number, number, number]
  /** girth of body and limbs: under 1 lean, over 1 stocky */
  girth: number
  age: Age
  /** size of the head against the body: children have large heads */
  head: number
  /** wears the long gown */
  gown: boolean
  /** how dark the shaved jaw: grown men, never boys */
  stubble: number
}
export type Age = 'child' | 'young' | 'grown' | 'old'
export type Role = 'soldier' | 'vogt' | 'master' | 'pilgrim' | 'bride' | 'groom' | 'champion'

/** Main colours of the townsfolk, one per look. */
const liveries = [0x9d462d, 0x346953, 0x285e85, 0xa53d45, 0x9b6227, 0x544574, 0x395b4e, 0x366973, 0x833938, 0x88713d]

function hash(n: number, k: number) {
  let h = Math.imul(n ^ 0x9e3779b9, 0x85ebca6b) ^ Math.imul(k + 0x632be5ab, 0xc2b2ae35)
  h = Math.imul(h ^ (h >>> 15), 0x2c1b3c6d)
  h = Math.imul(h ^ (h >>> 12), 0x297a2d39)
  return ((h ^ (h >>> 15)) >>> 0) / 4294967296
}
const rgb = (c: number): [number, number, number] => [
  ((c >> 16) & 255) / 255,
  ((c >> 8) & 255) / 255,
  (c & 255) / 255,
]
function hue(c: [number, number, number]) {
  const [r, g, b] = c,
    mx = Math.max(r, g, b),
    mn = Math.min(r, g, b)
  if (mx - mn < 1e-6) return 0
  const d = mx - mn
  const h = mx === r ? ((g - b) / d) % 6 : mx === g ? (b - r) / d + 2 : (r - g) / d + 4
  return (h * 60 + 360) % 360
}
/** More colour at the same brightness, as a good dye bath gives. */
function saturate(c: [number, number, number], k: number, light = 1): [number, number, number] {
  const l = 0.3 * c[0] + 0.59 * c[1] + 0.11 * c[2]
  return c.map(x => Math.max(0, Math.min(1.25, (l + (x - l) * k) * light))) as [number, number, number]
}

// Plant dyes of the time: woad, madder, weld, walnut, and their mixtures.
const accents = [
  0x2c5a8c, // woad
  0x9c2e26, // madder
  0xc89a2a, // weld
  0x5a7a2e, // woad over weld
  0x6a4428, // walnut
  0xb4583a, // madder on weld
  0x3a4a78, // strong woad
  0x7a3a5a, // madder over woad
]
const linens = [0xf6efe0, 0xefe6d2, 0xf2e8d6, 0xeae0ca]
const hosen = [0x2e2620, 0x283040, 0x40241e, 0x2e3426, 0x3a3028, 0x24242a]
const leathers = [0xb08868, 0x9c7656, 0xc09a74, 0x8a6a50]
const felts = [0x5a4632, 0x3a3634, 0x6e5a40, 0x2f3a4e, 0x5e2a22]
// Hair and complexion as the person card has them, so a villager keeps
// their looks.
const hairs = [0x5b3220, 0x6a391e, 0x9c5e2e, 0x432719, 0x907861, 0x492c1b, 0x472e26, 0xcd8341, 0x73402b, 0x693819]
const faces = [0xd78d5a, 0xe5a071, 0xca8053, 0xe1a679, 0xc17c52, 0xc68659, 0xaf6943, 0xf2bd87, 0xdaa16c, 0xcf8e5e]
const faceMean = [0, 1, 2].map(k => faces.reduce((a, c) => a + rgb(c)[k], 0) / faces.length)
const irises = [0x5a3c24, 0x40566a, 0x5a6040, 0x3a2a1c]

type Head = 'hair' | 'coif' | 'hood' | 'felt' | 'straw' | 'cap' | 'veil' | 'kerchief' | 'braid'
interface Rule {
  outer?: ('tunic' | 'wams')[]
  smock?: number
  apron?: number
  heads: Head[]
}
// By workplace (building kind) or trade; the first heads are the likelier.
const men: Record<string, Rule> = {
  farm: { outer: ['wams', 'tunic'], heads: ['straw', 'hood', 'felt', 'hair'] },
  woodcutter: { outer: ['wams'], heads: ['hood', 'felt', 'hair'] },
  quarry: { outer: ['tunic'], heads: ['coif', 'hair', 'felt'] },
  mine: { outer: ['tunic'], heads: ['hood', 'coif'] },
  smithy: { outer: ['tunic'], smock: 1, heads: ['hair', 'coif'] },
  mill: { outer: ['tunic'], heads: ['coif', 'cap'] },
  bakery: { outer: ['tunic'], heads: ['coif', 'cap'] },
  stable: { outer: ['wams'], heads: ['hood', 'hair', 'felt'] },
  hunter: { outer: ['wams'], heads: ['felt', 'hood', 'cap'] },
  fisher: { outer: ['wams'], heads: ['cap', 'hood', 'felt'] },
  market: { outer: ['tunic'], heads: ['felt', 'cap', 'hood'] },
  innkeeper: { outer: ['tunic'], smock: 0.5, heads: ['hair', 'cap'] },
  wagoner: { outer: ['wams'], heads: ['felt', 'hood'] },
  church: { outer: ['tunic'], heads: ['hood'] },
  '': { outer: ['tunic', 'wams'], heads: ['hair', 'felt', 'hood', 'cap', 'straw', 'coif'] },
}
const women: Record<string, Rule> = {
  farm: { apron: 0.7, heads: ['kerchief', 'veil', 'braid'] },
  mill: { apron: 0.8, heads: ['coif', 'kerchief'] },
  bakery: { apron: 1, heads: ['coif', 'kerchief'] },
  stable: { apron: 0.5, heads: ['kerchief', 'braid'] },
  market: { apron: 0.2, heads: ['veil', 'coif'] },
  fisher: { apron: 0.6, heads: ['kerchief', 'coif'] },
  '': { apron: 0.4, heads: ['veil', 'kerchief', 'coif', 'braid'] },
}
const gentle = (n: number) => Math.pow(n, 1.6)

export function attire(
  look: number,
  female: boolean,
  craft = '',
  key = 0,
  age: Age = 'grown',
  role?: Role,
  livery?: number
): Attire {
  const seed = key ? (key % 2147483647) ^ (look * 7919) : look * 7919
  const r = (k: number) => hash(seed, k)
  const i = look % 10
  const parts: Part[] = ['body', 'shirt', 'shoes', 'belt']
  let head: Head
  const child = age === 'child',
    old = age === 'old'
  if (role === 'champion') {
    // the padded coat in his colours; the great helm (headwear.ts) hides the head
    parts.push('gambeson', 'thighs')
    head = 'hair'
  } else if (role === 'soldier') {
    // padded coat in the colour of the side, an iron hat
    parts.push('gambeson', 'thighs', 'helm')
    head = 'hair'
    if (r(3) < 0.5) parts.push('beard')
  } else if (role === 'pilgrim') {
    // a long travelling coat over the tunic, the scrip, a wide felt hat or a hood
    parts.push('tunic', 'gown', 'pouch')
    if (!female) parts.push('thighs')
    head = female ? (r(2) < 0.5 ? 'veil' : 'hood') : r(2) < 0.67 ? 'felt' : 'hood'
    parts.push(head)
    if (head === 'felt') parts.push('hair')
    if (!female && r(3) < 0.7) parts.push('beard')
  } else if (role === 'bride') {
    // a light dress and the maiden's open hair under the wreath
    parts.push('tunic', 'hair', 'braid')
    head = 'braid'
  } else if (role === 'groom') {
    // his best coat to the ankles, bare-headed for the wreath
    parts.push('tunic', 'gown', 'pouch', 'thighs', 'hair')
    head = 'hair'
    if (r(3) < 0.4) parts.push('beard')
  } else if (role && female) {
    // a mistress of the works: a good dress and a veil
    parts.push('tunic')
    head = r(2) < 0.5 ? 'veil' : 'coif'
    parts.push(head)
  } else if (role) {
    // the Vogt and the guild masters: the long gown over the tunic
    parts.push('tunic', 'gown', 'pouch', 'thighs')
    head = role === 'vogt' || r(2) < 0.5 ? 'cap' : 'felt'
    parts.push(head, 'hair')
    if (r(3) < 0.6) parts.push('beard')
  } else if (child) {
    // children: a plain smock or dress, their own hair
    parts.push('tunic', 'hair')
    head = 'hair'
    if (female && r(2) < 0.6) parts.push('braid')
    else if (female && r(2) < 0.8) parts.splice(parts.indexOf('hair'), 1, 'kerchief')
  } else if (old) {
    // the old: covered heads, beards and aprons
    parts.push('tunic')
    head = (female ? ['veil', 'coif', 'kerchief'] : ['hood', 'felt', 'coif', 'cap'])[
      Math.floor(gentle(r(2)) * 4) % (female ? 3 : 4)
    ] as Head
    parts.push(head)
    if (head === 'felt' || head === 'cap') parts.push('hair')
    if (female && r(1) < 0.4) parts.push('apron')
    if (!female && r(3) < 0.75) parts.push('beard')
    if (!female && r(5) < 0.5) parts.push('pouch')
  } else if (female) {
    const rule = women[craft] ?? women['']
    parts.push('tunic')
    if (r(1) < (rule.apron ?? 0)) parts.push('apron')
    head = rule.heads[Math.floor(gentle(r(2)) * rule.heads.length)]
    if (head === 'braid') parts.push('hair', 'braid')
    else parts.push(head)
    if (head === 'kerchief' && r(3) < 0.5) parts.push('braid')
  } else {
    const rule = men[craft] ?? men['']
    const outer = rule.outer ?? ['tunic']
    const coat = outer[Math.floor(r(1) * outer.length)]
    parts.push(coat)
    if (coat === 'wams') parts.push('thighs')
    if (r(4) < (rule.smock ?? 0)) parts.push('smock')
    if (r(5) < 0.45) parts.push('pouch')
    head = rule.heads[Math.floor(gentle(r(2)) * rule.heads.length)]
    parts.push(head)
    if (head === 'felt' || head === 'straw' || head === 'cap') parts.push('hair')
    if (r(3) < 0.5) parts.push('beard')
  }
  // the knee-long skirt of the tunic, not under the gown
  if (parts.includes('tunic') && !parts.includes('gown')) parts.push('skirt')
  let mask = 0
  for (const p of parts) mask |= 1 << PARTS.indexOf(p)

  // Dyes: the livery as the main colour, a little richer, and a second dye
  // of another hue for bands, hoods and kerchiefs.
  const own = rgb(livery ?? liveries[look % liveries.length])
  // plant dyes, duller than the liveries; the side of a soldier still
  // shows, and every piece of cloth is a little lighter or darker
  const cloth = 0.93 + 0.14 * r(22)
  const main =
    role === 'bride'
      ? ([1.04, 1.0, 0.92] as [number, number, number])
      : role === 'pilgrim'
        ? saturate(own, 0.45, 0.95 * cloth)
        : saturate(own, role === 'soldier' || role === 'champion' ? 0.92 : 0.72, 1.06 * cloth)
  const h0 = hue(own)
  const others = accents.map(rgb).filter(c => {
    const d = Math.abs(hue(c) - h0)
    return Math.min(d, 360 - d) > 50
  })
  // undyed wool on the road, a good madder or woad band on the wedding clothes
  const second = saturate(
    others[Math.floor(r(6) * others.length)],
    role === 'pilgrim' ? 0.35 : 0.78,
    (role === 'pilgrim' ? 0.85 : 1.06) * (0.93 + 0.14 * r(23))
  )
  const third = rgb(r(7) < 0.7 ? linens[Math.floor(r(8) * linens.length)] : 0xe6d29a)
  const skin = rgb(faces[i]).map((c, k) => Math.max(0.86, Math.min(1.12, c / faceMean[k]))) as [
    number,
    number,
    number,
  ]
  // grey: the old and about one grown-up in eight
  const grey = old || (!child && age !== 'young' && r(19) < 0.125)
  const hairC = rgb(grey ? 0xd9d3c6 : hairs[i]).map(c => Math.min(1.5, c * 1.6)) as [number, number, number]
  const hat =
    role === 'soldier' || role === 'champion'
      ? ([0.82, 0.85, 0.9] as [number, number, number])
      : head === 'cap' && (r(9) < 0.6 || role)
        ? saturate(rgb(accents[Math.floor(r(10) * accents.length)]), 0.8, 1.2)
        : (rgb(felts[Math.floor(r(10) * felts.length)]).map(c => c * 1.25) as [number, number, number])
  const dyes: [number, number, number][] = [
    skin,
    hairC,
    rgb(irises[Math.floor(r(11) * irises.length)]).map(c => 0.55 + c) as [number, number, number],
    main,
    second,
    third,
    rgb(leathers[Math.floor(r(12) * leathers.length)]),
    rgb(linens[Math.floor(r(13) * linens.length)]).map(c => c * 1.06) as [number, number, number],
    rgb(hosen[Math.floor(r(14) * hosen.length)]).map(c => c * 1.3) as [number, number, number],
    hat,
  ]
  // Three faces and everything between; build lean, middling or stocky.
  const f = r(15)
  const two: [number, number] =
    f < 0.34
      ? [0.15 + 0.6 * r(16), -0.1 * r(17)]
      : f < 0.67
        ? [-0.1 * r(17), 0.2 + 0.6 * r(16)]
        : [0.3 * r(16), 0.3 * r(17)]
  // nose and chin either way; age from the years, a little for everyone
  const years = child ? -0.3 : age === 'young' ? 0 : old ? 1 : 0.25 + 0.35 * r(21)
  const face: [number, number, number, number] = [...two, 1.6 * r(20) - 0.6, years]
  const b = r(18)
  const girth = child ? 0.95 : b < 0.25 ? 0.9 : b > 0.72 ? 1.12 : 1
  return {
    female,
    mask,
    parts,
    dyes,
    face,
    girth,
    age,
    head: child ? 1.3 : 1,
    gown: parts.includes('gown'),
    stubble: female || child ? 0 : age === 'young' ? 0.5 : 1,
  }
}

const HOOD = 1 << PARTS.indexOf('hood'),
  GOWN = 1 << PARTS.indexOf('gown'),
  SKIRT = 1 << PARTS.indexOf('skirt'),
  // everything a hood goes over or replaces
  HATS = ['felt', 'straw', 'cap', 'coif', 'veil', 'kerchief', 'braid'].reduce(
    (m, p) => m | (1 << PARTS.indexOf(p as Part)),
    0
  )

/** The same person against the weather: a hood over the shoulders in rain,
 * in a hard winter also the long coat. Iron hats stay. A pure function, so
 * cache it with the person. */
export function weathered(a: Attire, coat: boolean, hood: boolean): Attire {
  if (!coat && !hood) return a
  if (a.mask & (1 << PARTS.indexOf('helm'))) return a
  let mask = a.mask | HOOD
  if (!a.parts.includes('hood')) mask &= ~HATS
  if (coat && a.age !== 'child') mask = (mask | GOWN) & ~SKIRT
  if (mask === a.mask) return a
  return { ...a, mask, parts: PARTS.filter((_, i) => mask & (1 << i)), gown: !!(mask & GOWN) }
}
