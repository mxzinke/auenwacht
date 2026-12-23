import { steward } from './steward'
import type { App } from '../app'
import { built, type Building } from '../state'
import { action, cost, goodIcon } from './icons'
import { bread, provisions } from './borough'
import { idleReason } from './craft'
import { knows } from './doors'
import { nextNeed } from './fief'

const COINS = 6,
  BREAD = 4

/** Room for a ware: the barns hold the goods, the treasury the coins. */
export const room = (a: App, i: number) => (i === COINS ? a.town.vault : a.town.space) ?? a.catalog.limit

/** What lies in the yard because the barns are full. */
export const heaped = (a: App, i: number) => Math.max(0, a.town.stock[i] - room(a, i))
/** Brim-full, with nothing more to fit. */
export const brim = (a: App, i: number) => a.town.stock[i] >= room(a, i)

/** One line for the storeroom: amount against room, quiet when brim-full,
 * the overflow in the yard when there is any. */
export function fill(a: App, i: number) {
  const n = a.town.stock[i],
    r = room(a, i),
    over = heaped(a, i)
  return (
    '<span class="fill' +
    (over ? ' over' : n >= r ? ' brim' : '') +
    '" aria-label="' +
    n +
    ' von ' +
    r +
    '"><i style="width:' +
    Math.min(100, Math.round((n / Math.max(1, r)) * 100)) +
    '%"></i></span>' +
    (over ? '<small class="yard">+' + over + '</small>' : '')
  )
}

/** For a tip: amount against room, and what lies outside. */
export const fillTip = (a: App, i: number) =>
  a.town.stock[i] + ' von ' + room(a, i) + (heaped(a, i) ? ' · ' + heaped(a, i) + ' im Hof gestapelt' : '')

/** Room overall, for the ledger and the storeroom head. */
export function roomLine(a: App) {
  const n = a.town.buildings.filter(b => b?.kind === 'barn' && built(b)).length
  return (
    'Je Ware ' +
    a.town.space +
    ' Platz' +
    (n ? ' mit ' + (n === 1 ? 'einem Speicher' : n + ' Speichern') : '') +
    ', in der Schatzkammer ' +
    a.town.vault +
    ' Taler.' +
    (a.town.stock.some((_, i) => heaped(a, i) > 0) ? ' Was rot ist, liegt im Hof gestapelt.' : '')
  )
}

/** How many meals the pantry still holds at the chosen fare. */
export function mealsLeft(a: App) {
  const b = a.state.realm?.borough
  if (!b || !a.catalog.march) return Infinity
  const need = bread(a)[b.next]
  return need ? Math.floor(a.town.stock[BREAD] / need) : Infinity
}

/** The words for the pantry, short. */
export function mealLine(a: App) {
  const n = mealsLeft(a)
  if (n === Infinity) return ''
  return n === 0
    ? 'Für die nächste Mahlzeit fehlt Speise.'
    : n === 1
      ? 'Reicht für eine Mahlzeit.'
      : 'Reicht für ' + n + ' Mahlzeiten.'
}

/** Good meals until the hunger is gone: each one takes two off. */
export const mealsToSated = (a: App) => Math.ceil(a.town.hunger / 2)

/** Why a house stands empty, and when its family returns. */
export function goneNote(a: App, b: Building) {
  if (!b.gone) return ''
  const n = mealsToSated(a)
  return (
    'Die Familie ist fortgezogen, weil der Ort hungerte. ' +
    (n
      ? 'Sie kommt nach ' +
        (n === 1 ? 'einer guten Mahlzeit' : n + ' guten Mahlzeiten') +
        ' zurück, wenn ein Bett frei ist.'
      : a.town.residents < a.town.homes
        ? 'Sie kommt zur nächsten Mahlzeit zurück.'
        : 'Sie kommt zurück, sobald ein Bett frei ist.')
  )
}

/** A clear card while the place goes hungry, with three ways out that work. */
export function hungerCard(a: App, showSteward: boolean) {
  const r = a.state.realm,
    m = a.catalog.march
  if (!r || !m || a.net) return ''
  const h = a.town.hunger
  if (h < m.store.hunger[0]) return ''
  const dire = h >= m.store.hunger[1]
  const gone = a.town.buildings.filter(b => b?.gone).length
  const hunters = knows(a, 'hunter') && !a.town.buildings.some(b => b?.kind === 'hunter')
  const head = dire ? 'Not im Ort' : 'Hunger'
  const line = dire
    ? gone
      ? gone === 1
        ? 'Eine Familie ist schon fort. Weitere folgen.'
        : gone + ' Familien sind schon fort. Weitere folgen.'
      : 'Bald packen die ersten Familien.'
    : 'Niemand zieht zu, die Wache wird schwach.'
  return (
    '<section class="hunger-card' +
    (dire ? ' dire' : '') +
    '" role="alert" aria-label="' +
    head +
    '"><header>' +
    (showSteward ? steward('stern') : goodIcon(BREAD)) +
    '<b>' +
    head +
    '</b><small>' +
    mealsToSated(a) +
    ' Mahlzeiten bis satt</small></header><p>' +
    line +
    '</p><div class="row">' +
    action(
      'serve:fare:0',
      'Schmale Kost',
      'Schmale Kost',
      'choice',
      r.borough.next === 0,
      r.borough.next === 0 ? 'Schon angeordnet' : 'Die Speise reicht doppelt so lang'
    ) +
    provide(a) +
    action(
      'build-at:fisher',
      'Fischerhütte bauen',
      'Fischer',
      'choice',
      false,
      'Der Vogt zeigt einen Platz am Wasser'
    ) +
    (hunters
      ? action('build-at:hunter', 'Jagdhütte bauen', 'Jäger', 'choice', false, 'Der Vogt zeigt einen Platz am Wald')
      : '') +
    nextStep(a) +
    '</div></section>'
  )
}

/** The work begun before the hunger goes on, or the way out stays hidden. */
function nextStep(a: App) {
  const need = nextNeed(a)
  if (!need || need.index >= 0 || need.kind === 'fisher' || need.kind === 'hunter') return ''
  return action('suggest', need.plan.name + ' bauen', need.plan.name, 'choice', !!need.reason, need.reason)
}

/** Bread for one meal with a single tap, or the way to a market. */
function provide(a: App) {
  if (!a.town.buildings.some(b => b?.kind === 'market' && built(b)))
    return !knows(a, 'market')
      ? ''
      : action('build-at:market', 'Markt bauen', 'Markt bauen', 'choice', false, 'Ohne Markt verkauft niemand Brot')
  const p = provisions(a)
  if (!p) return ''
  const coins = (n: number) => Array.from({ length: a.town.stock.length }, (_, i) => (i === COINS ? n : 0))
  const lacks = p.coins - a.town.stock[COINS]
  return action(
    'provide',
    'Speise kaufen · ' + p.bread + ' Speise für ' + p.coins + ' Taler',
    '<span>' + goodIcon(BREAD) + p.bread + ' kaufen</span> ' + cost(coins(p.coins), a.town.stock),
    'choice primary',
    lacks > 0,
    lacks > 0 ? 'Es fehlen ' + lacks + ' Taler.' : 'Reicht für die nächste Mahlzeit'
  )
}

/** Workshops that stand still because their ware has no room left. */
export function stuck(a: App, i: number) {
  return a.town.buildings.flatMap((b, site) => {
    const plan = b && built(b) && b.on && a.catalog.plans.find(p => p.kind === b.kind)
    if (!plan || !b || (b.phase !== 'waiting' && b.phase !== 'delivering')) return []
    const makes = plan.recipes.length
      ? idleReason(a, plan, b) === 'Lager voll'
        ? (plan.recipes[b.vein ?? b.craft ?? b.doing] ?? plan.recipes[0]).output
        : -1
      : brim(a, plan.output ?? -1)
        ? plan.output
        : -1
    return makes === i ? [site] : []
  })
}

/** Barns standing or begun. */
export const barns = (a: App) => a.town.buildings.filter(b => b?.kind === 'barn').length

/** A workshop waits on a full store: two ways out. */
export function fullWay(a: App) {
  const most = a.catalog.march?.store.barns ?? 3,
    more = barns(a) < most
  return (
    '<div class="row">' +
    action(
      'build-at:barn',
      'Speicher bauen',
      'Speicher bauen',
      'choice',
      !more,
      more
        ? 'Jeder Speicher fasst ' + (a.catalog.march?.store.loft ?? 50) + ' mehr von jeder Ware'
        : 'Mehr als ' + most + ' Speicher erlaubt der Grund nicht'
    ) +
    action('panel:trade', 'Verkaufen', 'Verkaufen', 'choice', false, 'Zum Markt') +
    '</div>'
  )
}
