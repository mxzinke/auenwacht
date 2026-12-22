import type { App } from '../app'
import { built, time, type Building, type Kind } from '../state'
import { action, cost, escape, svg, hint, stat } from './icons'

/** The court linden. Work brings skill, skill brings leaves, leaves bring
 * rights. Six boughs, five leaves on each, six more lying in the grass. */

export const OPEN = 30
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

// The page remembers what was chosen on it.
let picked = -1
export let leaf = -1

export const book = (a: App) => a.catalog.march!.linden
export const lindenOf = (a: App) => a.state.realm!.linden
export const isOpen = (a: App, i: number) => (lindenOf(a).opened[i] ?? 0) > 0
export const leavesOn = (a: App, g: number) =>
  Array.from({ length: 5 }, (_, k) => g * 5 + k).filter(i => isOpen(a, i)).length
export const charterOf = (a: App, g: number) => a.town.charters?.[g] ?? null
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
export const freshest = (a: App) => {
  const o = lindenOf(a).opened
  let best = -1
  for (let i = 0; i < o.length; i++) if (o[i] > 0 && (best < 0 || o[i] > o[best])) best = i
  return best
}
/** Something new on the tree since the page was last opened. */
export const lindenNews = (a: App) =>
  !!a.state.realm?.linden && (openedCount(a) > (a.desk.leaves ?? 0) || book(a).guilds.some((_, g) => asking(a, g)))

export function defaultBough(a: App) {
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

// The letter that is being read.
export let reading = 0
export const readCharter = (g: number) => (reading = g)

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
  return action(
    'refine:' + site,
    'Meisterschild aushängen',
    '<span>Meisterschild</span>' + cost(lb.sign, a.town.stock) + stat('time', 'Umbau', time(lb.refit)),
    'choice master-sign-button',
    lb.sign.some((n, i) => n > a.town.stock[i]) || b.disruption > 0,
    'Danach geht die Arbeit ein Fünftel schneller. Der Umbau dauert ' +
      time(lb.refit) +
      '.' +
      (trusted ? ' Die Zunft hängt es selbst aus, sobald genug übrig ist.' : '')
  )
}
/** The small shield beside the name of a master's house. */
export const masterSign = (b: Building) =>
  b.master
    ? ' <span class="master-sign" ' +
      hint('Meisterbetrieb') +
      '><svg viewBox="0 0 24 24" aria-hidden="true"><path d="M12 3 4 6v6q0 6 8 9 8-3 8-9V6Z"/><path d="m8.500 12 2.500 2.500 4.500-5"/></svg></span>'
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
