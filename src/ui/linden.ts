import type { App } from '../app'
import { built, time, type Building, type Kind, type Point } from '../state'
import { action, cost, escape, iconBtn, svg, toggle } from './icons'
import { today, yearOf } from './calendar'
import { knows } from './doors'

/** The court linden. Work brings skill, skill brings leaves, leaves bring
 * rights. Six boughs, five leaves on each, six more lying in the grass. */

const OPEN = 30
// Where each bough holds its leaves, in the painting's own units (400 × 300).
const boughs: Point[] = [
  [58, 176],
  [86, 96],
  [154, 54],
  [246, 54],
  [314, 96],
  [342, 176],
]
const crown: Point = [200, 182]
/** Where each bough leaves the trunk: the outer ones lower down. */
const forks: Point[] = [
  [194, 214],
  [192, 192],
  [196, 178],
  [204, 178],
  [208, 192],
  [206, 214],
]
const along = (p: Point, q: Point, t: number): Point => [p[0] + (q[0] - p[0]) * t, p[1] + (q[1] - p[1]) * t]
const fallen: Point[] = [
  [52, 282],
  [96, 288],
  [140, 284],
  [262, 286],
  [306, 282],
  [350, 288],
]
const crests = [
  // sheaf, trowel, pick and hammer, barrel, shears, shield
  '<path d="M12 21V9M12 9 8 3M12 9l4-6M12 12 7 8M12 12l5-4M8 17h8"/>',
  '<path d="M4 20l7-7M11 13l6-9 3 3-9 6M5 5h6v4H5z"/>',
  '<path d="M5 20 15 10M11 6q5-3 9 2l-4 4M4 4l6 6M3 9l6-6"/>',
  '<path d="M7 3h10q2 9 0 18H7q-2-9 0-18ZM6 8h12M6 16h12"/>',
  '<path d="M6 4l10 12M18 4 8 16M7 20a3 3 0 1 0 0-.1M17 20a3 3 0 1 0 0-.1"/>',
  '<path d="M12 3 4 6v6q0 6 8 9 8-3 8-9V6Z"/>',
]
export const crest = (g: number) =>
  '<svg class="crest" viewBox="0 0 24 24" aria-hidden="true" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round">' +
  crests[g] +
  '</svg>'
const leafPath = 'M12 2C4 7 4 15 12 22C20 15 20 7 12 2Z'

/** Each open leaf points to the house that makes it grow. */
const helpers: (Kind | 'kitchen' | 'army' | 'houses' | null)[] = [
  'farm',
  'mill',
  'bakery',
  'fisher',
  'kitchen',
  'woodcutter',
  'quarry',
  'mason',
  'sawmill',
  'minster',
  'mine',
  'kiln',
  'smelter',
  'armoury',
  'powder',
  'hops',
  'brewery',
  'tavern',
  'press',
  'press',
  'sheepfold',
  'weaver',
  'tannery',
  'weaver',
  'stable',
  'drill',
  null,
  null,
  'army',
  'houses',
]

// The page remembers what was chosen on it.
let picked = -1
let leaf = -1

const book = (a: App) => a.catalog.march!.linden
const lindenOf = (a: App) => a.state.realm!.linden
const isOpen = (a: App, i: number) => (lindenOf(a).opened[i] ?? 0) > 0
export const leavesOn = (a: App, g: number) =>
  Array.from({ length: 5 }, (_, k) => g * 5 + k).filter(i => isOpen(a, i)).length
const charterOf = (a: App, g: number) => a.town.charters?.[g] ?? null
export const lettersAllowed = (a: App) => {
  const l = book(a).letters
  return l[Math.min(l.length - 1, a.state.realm!.standing.rank)]
}
export const lettersUsed = (a: App) => (a.town.charters ?? []).filter(c => c !== null).length
/** A guild that may ask and still has a letter left to ask for. */
export const asking = (a: App, g: number) =>
  leavesOn(a, g) >= book(a).asking && charterOf(a, g) === null && lettersUsed(a) < lettersAllowed(a)
export const openedCount = (a: App) => lindenOf(a).opened.filter(t => t > 0).length
/** The leaf that opened last. It glows a while. */
const freshest = (a: App) => {
  const o = lindenOf(a).opened
  let best = -1
  for (let i = 0; i < o.length; i++) if (o[i] > 0 && (best < 0 || o[i] > o[best])) best = i
  return best
}
/** Something new on the tree since the page was last opened. */
export const lindenNews = (a: App) =>
  !!a.state.realm?.linden && (openedCount(a) > (a.desk.leaves ?? 0) || book(a).guilds.some((_, g) => asking(a, g)))

function defaultBough(a: App) {
  if (picked >= 0) return picked
  const ready = book(a).guilds.findIndex((_, g) => asking(a, g))
  if (ready >= 0) return ready
  const f = freshest(a)
  return f >= 0 && f < OPEN ? Math.floor(f / 5) : 0
}

/** Chosen on the tree or in the bough beside it. */
export function lindenPick(what: string, n: number) {
  if (what === 'bough') {
    picked = n
    leaf = -1
  } else {
    leaf = n
    if (n < OPEN) picked = Math.floor(n / 5)
  }
}
export function lindenSeen(a: App) {
  a.desk.leaves = openedCount(a)
}

const pct = ([x, y]: Point) => 'left:' + (x / 4).toFixed(2) + '%;top:' + (y / 3).toFixed(2) + '%'
const progress = (a: App, i: number) => {
  const need = book(a).leaves[i].need
  return i < OPEN ? Math.min(need, lindenOf(a).have[i] ?? 0) : isOpen(a, i) ? need : 0
}

function leafButton(a: App, i: number, at: Point, turn: number, big = false) {
  const l = book(a).leaves[i]
  const open = isOpen(a, i)
  const hidden = i >= OPEN
  const g = Math.floor(i / 5)
  const gold = !hidden && leavesOn(a, g) === 5
  const share = progress(a, i) / l.need
  const state = hidden && !open ? 'withered' : gold ? 'gold' : open ? 'open' : 'bud'
  const label = hidden && !open ? 'Welkes Blatt, noch verborgen' : l.name + (open ? ', offen' : ', Knospe')
  const ring =
    state === 'bud' && share > 0
      ? '<circle class="ring" cx="12" cy="12" r="10.5" pathLength="100" stroke-dasharray="' +
        Math.round(share * 100) +
        ' 100"/>'
      : ''
  return action(
    'leaf:' + i,
    label,
    '<svg viewBox="0 0 24 24" aria-hidden="true">' +
      ring +
      '<path class="blade" d="' +
      leafPath +
      '"/><path class="rib" d="M12 5V20"/>' +
      (state === 'withered' ? '<text x="12" y="16" text-anchor="middle">?</text>' : '') +
      '</svg>',
    'leaf ' + state + (i === freshest(a) ? ' fresh' : '') + (i === leaf ? ' chosen' : '') + (big ? ' big' : ''),
    false,
    ''
  ).replace('class="leaf', 'style="' + (big ? '' : pct(at) + ';') + '--turn:' + turn + 'deg" class="leaf')
}

/** A steady hand: the same dabs every time the page is drawn. */
const dice = (n: number) => {
  const x = Math.sin(n * 127.1 + 311.7) * 43758.5453
  return x - Math.floor(x)
}
const f1 = (n: number) => n.toFixed(1)
/** A bough as a tapering, curving shape, thick at the trunk and thin at the tip. */
function limb(from: Point, bend: Point, to: Point, thick: number, thin: number) {
  const at = (t: number): Point => [
    (1 - t) ** 2 * from[0] + 2 * (1 - t) * t * bend[0] + t * t * to[0],
    (1 - t) ** 2 * from[1] + 2 * (1 - t) * t * bend[1] + t * t * to[1],
  ]
  const left: string[] = [],
    right: string[] = []
  for (let i = 0; i <= 12; i++) {
    const t = i / 12,
      [x, y] = at(t),
      [nx, ny] = at(Math.min(1, t + 0.02)),
      [px, py] = at(Math.max(0, t - 0.02))
    const dx = nx - px,
      dy = ny - py,
      len = Math.hypot(dx, dy) || 1
    const w = (thick + (thin - thick) * t) / 2
    left.push(f1(x - (dy / len) * w) + ' ' + f1(y + (dx / len) * w))
    right.unshift(f1(x + (dy / len) * w) + ' ' + f1(y - (dx / len) * w))
  }
  return 'M' + left.join('L') + 'L' + right.join('L') + 'Z'
}
/** Bends for each bough: the outer ones sweep low, the inner ones climb. */
const bends: Point[] = [
  [112, 150],
  [128, 126],
  [168, 100],
  [232, 100],
  [272, 126],
  [288, 150],
]
/** A point on a bough, from the trunk (0) to the leaves (1). */
const onLimb = (g: number, t: number): Point => {
  const [a, b, c] = [forks[g], bends[g], boughs[g]]
  return [
    (1 - t) ** 2 * a[0] + 2 * (1 - t) * t * b[0] + t * t * c[0],
    (1 - t) ** 2 * a[1] + 2 * (1 - t) * t * b[1] + t * t * c[1],
  ]
}
/** Two twigs per bough, leaving it at a slant and vanishing into the foliage. */
function twigs() {
  let out = ''
  boughs.forEach((_, g) => {
    for (const [t, lean] of [
      [0.45, -1],
      [0.68, 1],
    ]) {
      const from = onLimb(g, t),
        ahead = onLimb(g, t + 0.05)
      const heading = Math.atan2(ahead[1] - from[1], ahead[0] - from[0]) + lean * 0.65
      const end: Point = [from[0] + Math.cos(heading) * 34, from[1] + Math.sin(heading) * 34 - 6]
      const bend: Point = [(from[0] + end[0]) / 2, (from[1] + end[1]) / 2 - 7]
      out += '<path d="' + limb(from, bend, end, 4.6, 0.8) + '"/>'
    }
  })
  return out
}
const greens = ['#1f3d24', '#2a5130', '#36663a', '#4a7c45', '#6a9a55']
/** Foliage as dabs: darker below and to the right, lit from the upper left. */
function foliage(front = false) {
  const spots: Point[] = front
    ? boughs
    : [...boughs, [200, 96], [150, 70], [250, 70], [200, 130], [120, 132], [280, 132]]
  let out = ''
  let n = front ? 500 : 0
  for (const [cx, cy] of spots) {
    const count = front ? 7 : cx === 200 && cy === 96 ? 26 : 16
    const reach = front ? 22 : cx === 200 && cy === 96 ? 70 : 40
    for (let k = 0; k < count; k++, n++) {
      const turn = dice(n) * Math.PI * 2,
        far = Math.sqrt(dice(n + 0.5)) * reach
      const x = cx + Math.cos(turn) * far,
        y = cy + Math.sin(turn) * far * 0.8
      if (y > 222) continue
      // Light falls from the upper left.
      const lit = (200 - x) / 400 + (130 - y) / 300 + dice(n + 0.3) * 0.5
      const tone = greens[Math.max(0, Math.min(4, Math.round(lit * 3 + 0.6)))]
      const r = (front ? 6 : 9) + dice(n + 0.7) * (front ? 7 : 11)
      out +=
        '<ellipse cx="' +
        f1(x) +
        '" cy="' +
        f1(y) +
        '" rx="' +
        f1(r) +
        '" ry="' +
        f1(r * (0.62 + dice(n + 0.9) * 0.25)) +
        '" transform="rotate(' +
        Math.round(dice(n + 0.2) * 180) +
        ' ' +
        f1(x) +
        ' ' +
        f1(y) +
        ')" fill="' +
        tone +
        '"/>'
    }
  }
  return out
}
/** Tufts in the meadow, a few strokes each. */
function tufts() {
  let out = ''
  for (let i = 0; i < 34; i++) {
    const x = 8 + dice(i + 40) * 384,
      y = 262 + dice(i + 80) * 34
    const h = 4 + dice(i + 120) * 6
    out +=
      'M' +
      f1(x) +
      ' ' +
      f1(y) +
      'q-1 -' +
      f1(h * 0.6) +
      ' -3 -' +
      f1(h) +
      'M' +
      f1(x) +
      ' ' +
      f1(y) +
      'q0 -' +
      f1(h * 0.7) +
      ' 1 -' +
      f1(h * 1.2) +
      'M' +
      f1(x) +
      ' ' +
      f1(y) +
      'q1 -' +
      f1(h * 0.5) +
      ' 3.5 -' +
      f1(h * 0.8)
  }
  return '<path class="tufts" d="' + out + '"/>'
}
/** Furrows in the bark, wandering up the trunk. */
function bark() {
  let out = ''
  for (let i = 0; i < 9; i++) {
    const x = 182 + i * 4.4 + dice(i + 200) * 2
    out +=
      'M' +
      f1(x + (dice(i + 210) - 0.5) * 6) +
      ' 296' +
      'C' +
      f1(x - 3) +
      ' 262 ' +
      f1(x + 4) +
      ' 236 ' +
      f1(x + (i - 4) * 1.6) +
      ' ' +
      f1(200 + dice(i + 220) * 10)
  }
  return '<path class="furrows" d="' + out + '"/>'
}
/** Painted once: the same tree for every visit. */
let painted = ''
function painting() {
  if (painted) return painted
  const limbs = boughs
    .map(
      (tip, g) => '<path class="branch" d="' + limb(forks[g], bends[g], tip, g === 0 || g === 5 ? 15 : 13, 3) + '"/>'
    )
    .join('')
  painted =
    '<svg class="linden-wood" viewBox="0 0 400 300" aria-hidden="true" preserveAspectRatio="none">' +
    '<defs>' +
    '<linearGradient id="lw-bark" gradientUnits="userSpaceOnUse" x1="150" y1="0" x2="250" y2="0">' +
    '<stop offset="0" stop-color="#9a7350"/><stop offset=".38" stop-color="#6a4a30"/><stop offset=".75" stop-color="#3f2a1a"/><stop offset="1" stop-color="#2a1b10"/></linearGradient>' +
    '<radialGradient id="lw-glow" cx=".3" cy=".22" r=".75"><stop offset="0" stop-color="#f6e3a8" stop-opacity=".32"/><stop offset="1" stop-color="#f6e3a8" stop-opacity="0"/></radialGradient>' +
    '<linearGradient id="lw-meadow" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#557a3a"/><stop offset=".5" stop-color="#3b5c2b"/><stop offset="1" stop-color="#26401f"/></linearGradient>' +
    '<filter id="lw-rough" x="-5%" y="-5%" width="110%" height="110%"><feTurbulence type="fractalNoise" baseFrequency=".045" numOctaves="2" seed="7"/><feDisplacementMap in="SourceGraphic" scale="6"/></filter>' +
    '</defs>' +
    '<rect width="400" height="300" fill="url(#lw-glow)"/>' +
    '<path class="hills" d="M0 236Q60 214 130 226T260 220T400 230V300H0Z"/>' +
    '<path class="meadow" d="M0 258Q50 246 110 254T220 250T330 256T400 250V300H0Z" fill="url(#lw-meadow)"/>' +
    '<ellipse class="shade" cx="236" cy="284" rx="92" ry="11"/>' +
    tufts() +
    '<g class="crown" filter="url(#lw-rough)">' +
    foliage() +
    '</g>' +
    '<g class="wood" fill="url(#lw-bark)">' +
    '<path class="trunk" d="M168 300C176 290 182 276 184 256C186 236 186 214 188 196C182 190 176 186 170 180L178 176C186 182 194 184 200 182C206 184 214 182 222 176L230 180C224 186 218 190 212 196C214 214 214 236 216 256C218 276 224 290 236 300Z"/>' +
    limbs +
    twigs() +
    '</g>' +
    bark() +
    '<g class="crown front" filter="url(#lw-rough)">' +
    foliage(true) +
    '</g>' +
    '<path class="sheen" d="M186 292C189 262 189 226 191 198"/>' +
    '</svg>'
  return painted
}

/** The painting: trunk, six boughs and the grass below. */
function tree(a: App) {
  const r = a.state.realm!
  const wood = painting()
  const leaves = boughs
    .map(([x, y], g) => {
      const out = Math.atan2(y - crown[1], x - crown[0])
      return Array.from({ length: 5 }, (_, k) => {
        const angle = out + (k - 2) * 0.62
        const at: Point = [x + Math.cos(angle) * 27, y + Math.sin(angle) * 27]
        return leafButton(a, g * 5 + k, at, Math.round((angle * 180) / Math.PI) + 90)
      }).join('')
    })
    .join('')
  const names = boughs
    .map(([x, y], g) => {
      const guild = book(a).guilds[g]
      // The name hangs on the branch, a little inside the leaves.
      const at = along([x, y], forks[g], 0.36)
      // The two upper names would touch in the middle.
      if (g === 2 || g === 3) at[0] += g === 2 ? -16 : 16
      const n = leavesOn(a, g)
      return action(
        'bough:' + g,
        guild.name + ' · ' + n + ' von 5 Blättern',
        crest(g) + '<span>' + escape(guild.name) + '</span>',
        'bough' + (g === defaultBough(a) ? ' chosen' : '') + (n === 5 ? ' gold' : ''),
        false,
        ''
      ).replace('class="bough', 'style="' + pct(at) + '" class="bough')
    })
    .join('')
  const seals = boughs
    .map(([x, y], g) => {
      if (leavesOn(a, g) < book(a).asking) return ''
      const held = charterOf(a, g) !== null
      const at = along(forks[g], [x, y], 0.3)
      return action(
        'charter:' + g,
        (held ? 'Zunftbrief ansehen: ' : 'Zunftbrief wählen: ') + book(a).guilds[g].name,
        '<i aria-hidden="true"></i>',
        'seal' + (held ? ' held' : asking(a, g) ? ' ready' : ''),
        false,
        ''
      ).replace('class="seal', 'style="' + pct(at) + '" class="seal')
    })
    .join('')
  const grass = fallen.map((at, k) => leafButton(a, OPEN + k, at, k * 47 - 110)).join('')
  return (
    '<div class="linden-tree">' +
    wood +
    leaves +
    names +
    seals +
    grass +
    '<div class="plaque" style="' +
    pct([200, 238]) +
    '"><small>Gerichtslinde</small><b>' +
    escape(r.standing.name) +
    '</b></div></div>'
  )
}

/** Fly to the house, or open the drawer where it is built. */
function help(a: App, i: number) {
  const h = helpers[i]
  if (!h) return ''
  if (h === 'kitchen') return action('panel:ledger', 'Zur Küche', 'Zur Küche' + svg('right'), 'choice', false, '')
  if (h === 'army') return action('panel:army', 'Zur Wache', 'Zur Wache' + svg('right'), 'choice', false, '')
  if (h === 'houses')
    return action('book:houses', 'Zu den Häusern', 'Zu den Häusern' + svg('right'), 'choice', false, '')
  const site = a.town.buildings.findIndex(b => b?.kind === h)
  if (site >= 0) return action('site:' + site, 'Zum Haus', 'Zum Haus' + svg('right'), 'choice', false, '')
  if (!knows(a, h)) return ''
  return action('build-at:' + h, 'Bauen', 'Bauen' + svg('right'), 'choice', false, '')
}

function card(a: App, i: number) {
  const l = book(a).leaves[i]
  const open = isOpen(a, i)
  if (i >= OPEN && !open)
    return '<div class="leaf-card"><h3>Ein welkes Blatt</h3><p>Was es braucht, verrät es erst, wenn es aufgeht.</p></div>'
  const have = progress(a, i)
  const when = open ? today(lindenOf(a).opened[i], yearOf(a)).text : ''
  return (
    '<div class="leaf-card' +
    (open ? ' open' : '') +
    '"><h3>' +
    escape(l.name) +
    '</h3><p>' +
    escape(l.text) +
    (i < OPEN ? ' · <b>' + have + ' von ' + l.need + '</b>' : '') +
    '</p>' +
    (open
      ? '<small>Aufgegangen am ' + when + '</small>'
      : '<span class="meter"><i style="width:' + Math.round((have / l.need) * 100) + '%"></i></span>') +
    (open ? '' : help(a, i)) +
    '</div>'
  )
}

/** The chosen bough, its leaves large enough for a thumb. */
function bough(a: App) {
  const g = defaultBough(a),
    guild = book(a).guilds[g],
    n = leavesOn(a, g),
    need = book(a).asking
  const held = charterOf(a, g)
  // The keyboard starts on the large leaves, not somewhere in the crown.
  const list = Array.from({ length: 5 }, (_, k) => leafButton(a, g * 5 + k, [0, 0], 0, true))
    .join('')
    .replace('<button ', '<button data-focus ')
  const chosen = leaf >= 0 && (leaf >= OPEN || Math.floor(leaf / 5) === g) ? leaf : -1
  const letter =
    held !== null
      ? '<p class="letter-line">Zunftbrief: <b>' +
        escape(guild.rights[held].name) +
        '</b></p>' +
        action('charter:' + g, 'Brief ansehen', 'Brief ansehen', 'choice', false, '') +
        (g < 5
          ? toggle(
              'trust:' + g,
              'Meisterschilder der Zunft überlassen',
              'Sie baut selbst aus, ein Haus nach dem anderen, nur aus dem Überfluss.',
              !!lindenOf(a).trusted[g]
            )
          : '')
      : n >= need
        ? action(
            'charter:' + g,
            'Zunftbrief wählen',
            '<i class="wax" aria-hidden="true"></i>Zunftbrief wählen',
            'choice primary',
            false,
            ''
          )
        : '<p class="letter-line">Noch ' +
          (need - n) +
          (need - n === 1 ? ' Blatt' : ' Blätter') +
          ' bis zum Zunftbrief.</p>'
  return (
    '<aside class="linden-bough"><header>' +
    crest(g) +
    '<div><h3>' +
    escape(guild.name) +
    '</h3><small>' +
    (n === 5 ? 'Voller Ast · ' + book(a).crown + ' Ansehen' : n + ' von 5 Blättern') +
    '</small></div></header><div class="big-leaves">' +
    list +
    '</div>' +
    (chosen >= 0 ? card(a, chosen) : '<p class="hint">Tippt auf ein Blatt.</p>') +
    letter +
    '</aside>'
  )
}

export function lindenPage(a: App) {
  if (!a.state.realm?.linden || !a.catalog.march?.linden) return ''
  return (
    '<header class="dialog-top"><span></span><h2>Die Linde</h2>' +
    iconBtn('dismiss', 'Schließen', 'close', 'tiny') +
    '</header><p class="linden-motto">Arbeit bringt Können, Können bringt Blätter, Blätter bringen Rechte.</p>' +
    '<div class="linden">' +
    tree(a) +
    bough(a) +
    '</div>'
  )
}

// The letter that is being read.
let reading = 0
export const readCharter = (g: number) => (reading = g)

/** Two parchments side by side: gain in green, price in red. */
export function charterPage(a: App) {
  const r = a.state.realm
  if (!r?.linden || !a.catalog.march?.linden) return ''
  const m = a.catalog.march,
    lb = m.linden,
    g = reading,
    guild = lb.guilds[g]
  const held = charterOf(a, g)
  const used = lettersUsed(a),
    allowed = lettersAllowed(a)
  const since = r.linden.sealed[g] ?? 0
  const change = since + m.year
  const ready = leavesOn(a, g) >= lb.asking
  const dry = g === 1 ? a.town.buildings.filter(b => b?.kind === 'sawmill' && !b.rich).length : 0
  const sheet = (o: number) => {
    const right = guild.rights[o]
    const mine = held === o
    let button: string
    if (mine) button = '<p class="sealed">Gilt seit ' + today(since, yearOf(a)).text + '</p>'
    else if (!ready) button = '<p class="sealed">Erst mit ' + lb.asking + ' Blättern</p>'
    else if (held !== null && a.state.tick < change)
      button = '<p class="sealed">Wechsel ab ' + today(change, yearOf(a)).text + '</p>'
    else if (held === null && used >= allowed)
      button = '<p class="sealed">Euer Titel erlaubt keinen weiteren Brief.</p>'
    else
      button = action(
        'bestow:' + g + ':' + o,
        held === null ? 'Siegeln: ' + right.name : 'Wechseln zu ' + right.name,
        held === null ? 'Siegeln' : 'Wechseln ' + cost(lb.renewal, a.town.stock),
        'choice primary',
        held !== null && lb.renewal.some((n, i) => n > a.town.stock[i]),
        ''
      )
    const warn =
      g === 1 && o === 1 && dry
        ? '<p class="warn">' +
          (dry === 1 ? 'Eine Eurer Sägemühlen steht' : dry + ' Eurer Sägemühlen stehen') +
          ' ohne Wasser und bräuchte doppelt so lange.</p>'
        : ''
    return (
      '<article class="parchment' +
      (mine ? ' held' : '') +
      '"><h3>' +
      escape(right.name) +
      '</h3><p class="gain">' +
      escape(right.gain) +
      '</p><p class="price">' +
      escape(right.cost) +
      '</p>' +
      warn +
      button +
      '</article>'
    )
  }
  return (
    '<header class="dialog-top">' +
    action('dialog:linden', 'Zur Linde', svg('left'), 'icon-button tiny', false, 'Zur Linde') +
    '<h2>Zunftbrief · ' +
    escape(guild.name) +
    '</h2>' +
    iconBtn('dismiss', 'Schließen', 'close', 'tiny') +
    '</header><p class="charter-rule">' +
    used +
    ' von ' +
    allowed +
    ' Briefen vergeben, mehr erlaubt Euer Titel nicht. Ein Wechsel geht frühestens ein Jahr nach dem Siegel und kostet ' +
    lb.renewal[6] +
    ' Taler.</p><div class="parchments">' +
    sheet(0) +
    sheet(1) +
    '</div>'
  )
}

/** The recipes as the guild's letter has rewritten them. */
export function lawful<R extends { input: number[]; batch: number }>(
  a: App,
  kind: Kind,
  index: number,
  recipe: R
): R {
  const lb = a.catalog.march?.linden
  if (!lb || !a.state.realm) return recipe
  const g = lb.guilds.findIndex(x => x.kinds.includes(kind))
  const held = g >= 0 ? charterOf(a, g) : null
  if (held === null) return recipe
  const change = lb.guilds[g].rights[held].recipes.find(x => x.kind === kind && x.index === index)
  return change ? { ...recipe, input: change.input, batch: change.batch } : recipe
}

/** The guild of a house, if it has one. */
export const guildOf = (a: App, kind: Kind) =>
  a.catalog.march?.linden?.guilds.findIndex(x => x.kinds.includes(kind)) ?? -1

/** The small door to the tree, with a dot when something new hangs on it. */
export function lindenDoor(a: App) {
  if (!a.state.realm?.linden || !a.catalog.march?.linden || a.net) return ''
  const news = lindenNews(a)
  return action(
    'dialog:linden',
    'Die Linde' + (news ? ' · Neues' : ''),
    '<svg viewBox="0 0 24 24" aria-hidden="true" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linejoin="round"><path d="' +
      leafPath +
      '"/><path d="M12 5V20"/></svg>' +
      (news ? '<i class="news" aria-hidden="true"></i>' : ''),
    'icon-button linden-door',
    false,
    'Die Linde · ' + openedCount(a) + ' Blätter'
  )
}

/** Twelve deliveries make a master: a thin bar, then the sign, then a small shield by the name. */
export function masterLine(a: App, b: Building, site: number) {
  const lb = a.catalog.march?.linden
  if (!lb || !a.state.realm || !built(b) || b.gone) return ''
  const g = guildOf(a, b.kind)
  if (g < 0 || b.master) return ''
  // The time stands beside the state above. Here only how far the joiners are.
  if (b.refit > 0)
    return '<span class="meter"><i style="width:' + Math.round((1 - b.refit / lb.refit) * 100) + '%"></i></span>'
  const left = lb.proof - b.loads
  if (left > 0)
    return (
      '<div class="master-way"><small>Noch ' +
      left +
      (left === 1 ? ' Lieferung' : ' Lieferungen') +
      ' bis zum Meister</small><span class="meter thin"><i style="width:' +
      Math.round((b.loads / lb.proof) * 100) +
      '%"></i></span></div>'
    )
  const trusted = !!a.state.realm.linden.trusted[g]
  return (
    action(
      'refine:' + site,
      'Meisterschild aushängen',
      '<span>Meisterschild aushängen</span>' + cost(lb.sign, a.town.stock),
      'choice master-sign-button',
      lb.sign.some((n, i) => n > a.town.stock[i]) || b.disruption > 0,
      'Danach geht die Arbeit ein Fünftel schneller. Der Umbau dauert ' + time(lb.refit) + '.'
    ) + (trusted ? '<p class="hint">Die Zunft hängt es auch selbst aus, sobald genug übrig ist.</p>' : '')
  )
}
/** The small shield beside the name of a master's house. */
export const masterSign = (b: Building) =>
  b.master
    ? ' <span class="master-sign" title="Meisterbetrieb" aria-label="Meisterbetrieb"><svg viewBox="0 0 24 24" aria-hidden="true"><path d="M12 3 4 6v6q0 6 8 9 8-3 8-9V6Z"/><path d="m8.500 12 2.500 2.500 4.500-5"/></svg></span>'
    : ''

/** A leaf has just opened: one short line with its sign, leading to the tree. */
export function leafLine(a: App) {
  if (!a.state.realm?.linden || !a.catalog.march?.linden || a.net || a.modal) return ''
  const f = freshest(a)
  if (f < 0 || openedCount(a) <= (a.desk.leaves ?? 0)) return ''
  if (a.state.tick - lindenOf(a).opened[f] > 300) return ''
  const name = book(a).leaves[f].name
  return action(
    'dialog:linden',
    'Neues Blatt an der Linde: ' + name,
    '<svg viewBox="0 0 24 24" aria-hidden="true"><path d="' +
      leafPath +
      '"/><path d="M12 5V20"/></svg><span>Neues Blatt · <b>' +
      escape(name) +
      '</b></span>' +
      svg('right'),
    'leaf-line',
    false,
    'Zur Linde'
  )
}
