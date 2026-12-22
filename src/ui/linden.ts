import type { App } from '../app'
import { built, time, type Building, type Kind, type Point } from '../state'
import { action, cost, escape, iconBtn, svg, toggle } from './icons'
import { today, yearOf } from './calendar'
import { knows } from './doors'

/** The court linden. Work brings skill, skill brings leaves, leaves bring
 * rights. Six boughs, five leaves on each, six more lying in the grass. */

const OPEN = 30
// Centres of the six sprays, in percentages of the two matching paintings.
const boughs: Point[] = [
  [19, 55],
  [17, 30],
  [33, 9],
  [67, 9],
  [83, 30],
  [81, 55],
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

const progress = (a: App, i: number) => {
  const need = book(a).leaves[i].need
  return i < OPEN ? Math.min(need, lindenOf(a).have[i] ?? 0) : isOpen(a, i) ? need : 0
}

const picture = (name: string) => '<img draggable="false" alt="" src="./linden/' + name + '.webp">'

/** Start on the bud closest to opening, or the last leaf on a completed bough. */
function currentLeaf(a: App, g: number) {
  if (leaf >= OPEN || (leaf >= 0 && Math.floor(leaf / 5) === g)) return leaf
  const indices = Array.from({ length: 5 }, (_, k) => g * 5 + k)
  const buds = indices.filter(i => !isOpen(a, i))
  const share = (i: number) => progress(a, i) / book(a).leaves[i].need
  if (buds.length) return buds.sort((i, j) => share(j) - share(i))[0]
  const opened = lindenOf(a).opened
  return indices.sort((i, j) => opened[j] - opened[i])[0]
}

function leafButton(a: App, i: number, chosen: number, big = false) {
  const l = book(a).leaves[i]
  const open = isOpen(a, i)
  const hidden = i >= OPEN
  const gold = !hidden && leavesOn(a, Math.floor(i / 5)) === 5
  const share = progress(a, i) / l.need
  const state = hidden && !open ? 'withered' : gold ? 'gold' : open ? 'open' : 'bud'
  const label = hidden && !open ? 'Welkes Blatt, noch verborgen' : l.name + (open ? ', offen' : ', Knospe')
  const ring =
    state === 'bud' && share > 0
      ? '<svg viewBox="0 0 24 24" aria-hidden="true"><circle cx="12" cy="12" r="10.5" pathLength="100" stroke-dasharray="' +
        Math.round(share * 100) +
        ' 100"/></svg>'
      : ''
  return action(
    'leaf:' + i,
    label,
    picture(state) + ring + (state === 'withered' ? '<span aria-hidden="true">?</span>' : ''),
    'leaf ' + state + (i === freshest(a) ? ' fresh' : '') + (i === chosen ? ' chosen' : '') + (big ? ' big' : ''),
    false,
    ''
  )
}

/** Reveal the summer canopy locally. Both endpoints need just one painting. */
function painting(a: App) {
  const growth = boughs.map((_, g) => leavesOn(a, g))
  if (growth.every(n => n === 5)) return picture('summer')
  const masks = boughs.flatMap(([x, y], g) => {
    const n = growth[g]
    if (!n) return []
    const width = 9 + n * 5
    return [
      'radial-gradient(ellipse ' + width + '% ' + (width + 2) + '% at ' + x + '% ' + y + '%, black 67%, transparent)',
    ]
  })
  return (
    picture('spring') +
    (masks.length ? '<div style="mask-image:' + masks.join(',') + '">' + picture('summer') + '</div>' : '')
  )
}

function tree(a: App, g: number, chosen: number) {
  const branches = boughs
    .map(([x, y], guild) => {
      const name = book(a).guilds[guild].name
      const n = leavesOn(a, guild)
      const held = charterOf(a, guild) !== null
      const title = action(
        'bough:' + guild,
        name + ' · ' + n + ' von 5 Blättern',
        escape(name),
        'bough' + (guild === g ? ' chosen' : '') + (n === 5 ? ' gold' : ''),
        false,
        ''
      )
      const seal =
        n < book(a).asking
          ? ''
          : action(
              'charter:' + guild,
              (held ? 'Zunftbrief ansehen: ' : 'Zunftbrief wählen: ') + name,
              picture(held ? 'sealed' : 'wax'),
              'seal' + (held ? ' held' : asking(a, guild) ? ' ready' : ''),
              false,
              ''
            )
      const leaves = Array.from({ length: 5 }, (_, k) => leafButton(a, guild * 5 + k, chosen)).join('')
      return (
        '<div class="spray' +
        (guild < 3 ? ' west' : ' east') +
        '" style="--x:' +
        x +
        '%;--y:' +
        y +
        '%"><div class="shoot">' +
        picture('twig') +
        leaves +
        '</div><div class="guild-name">' +
        title +
        seal +
        '</div></div>'
      )
    })
    .join('')
  const grass = Array.from({ length: 6 }, (_, k) => leafButton(a, OPEN + k, chosen)).join('')
  return (
    '<div class="linden-tree"><div class="linden-wood" aria-hidden="true">' +
    painting(a) +
    '</div>' +
    branches +
    '<div class="grass">' +
    grass +
    '</div>' +
    '<div class="plaque">' +
    escape(a.state.realm!.standing.name) +
    '</div></div>'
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
function bough(a: App, g: number, chosen: number) {
  const guild = book(a).guilds[g],
    n = leavesOn(a, g),
    need = book(a).asking
  const held = charterOf(a, g)
  // The keyboard starts on the large leaves, not somewhere in the crown.
  const list = Array.from({ length: 5 }, (_, k) => leafButton(a, g * 5 + k, chosen, true))
    .join('')
    .replace('<button ', '<button data-focus ')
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
            picture('wax') + (asking(a, g) ? 'Zunftbrief wählen' : 'Zunftbriefe ansehen'),
            asking(a, g) ? 'choice primary' : 'choice',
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
    card(a, chosen) +
    '<footer>' +
    letter +
    '</footer></aside>'
  )
}

export function lindenPage(a: App) {
  if (!a.state.realm?.linden || !a.catalog.march?.linden) return ''
  const g = defaultBough(a)
  const chosen = currentLeaf(a, g)
  return (
    '<div class="linden"><header class="dialog-top"><div><h2>Die Linde</h2><small>Blätter ' +
    openedCount(a) +
    ' / ' +
    book(a).leaves.length +
    ' · Zunftbriefe ' +
    lettersUsed(a) +
    ' / ' +
    lettersAllowed(a) +
    '</small></div>' +
    iconBtn('dismiss', 'Schließen', 'close', 'tiny') +
    '</header>' +
    tree(a, g, chosen) +
    bough(a, g, chosen) +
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
