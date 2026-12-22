import type { App } from '../app'
import { type Kind, type Point } from '../state'
import { action, cost, escape, iconBtn, svg, toggle } from './icons'
import { today, yearOf } from './calendar'
import { knows } from './doors'
import {
  leaf,
  reading,
  defaultBough,
  book,
  lindenOf,
  charterOf,
  OPEN,
  isOpen,
  freshest,
  crest,
  leavesOn,
  lettersAllowed,
  lettersUsed,
  asking,
  openedCount,
} from './linden'

// Centres of the six sprays, in percentages of the two matching paintings.
const boughs: Point[] = [
  [19, 55],
  [17, 30],
  [33, 9],
  [67, 9],
  [83, 30],
  [81, 55],
]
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
