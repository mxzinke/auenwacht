import type { App } from '../app'
import { built, dist, engine, type Building, type Kind, type Point } from '../state'
import { seasonIndex, seasons } from '../realm'
import { goods } from './icons'

/** Kitchen, cellar and wardrobe: hops and vines by the season, water and
 * sun for the workshops, the tavern of the evening and the smell of hides. */

const BEER = 20,
  WINE = 22

/** What the ground does for this house, in two words. Empty if nothing. */
export function groundNote(kind: Kind, rich: boolean) {
  switch (kind) {
    case 'sawmill':
    case 'brewery':
      return rich ? 'Am Wasser · raschere Arbeit' : 'Fern vom Wasser · gemächlich'
    case 'vineyard':
      return rich ? 'Südhang · raschere Lese' : 'Kein Südhang · langsame Lese'
    case 'tannery':
      return 'Am Wasser'
    default:
      return rich ? 'Guter Grund · raschere Arbeit' : ''
  }
}

/** Houses that would smell the hides from here. */
export const stench = (a: App, at: Point) =>
  a.town.buildings.filter(b => b && (b.kind === 'house' || b.kind === 'gable') && built(b) && dist(b.at, at) < 10)
    .length
export function stenchNote(a: App, kind: Kind, at: Point) {
  if (kind !== 'tannery') return ''
  const n = stench(a, at)
  return n ? (n === 1 ? 'Ein Wohnhaus' : n + ' Wohnhäuser') + ' zu nah · Gestank' : ''
}

const vines = (a: App, k: Kind) => {
  const m = a.catalog.march
  return m && (k === 'hops' || k === 'vineyard') ? m.seasons[k] : undefined
}
/** Hops and vines rest when there is nothing to pick. */
export function resting(a: App, b: Building) {
  const year = vines(a, b.kind)
  if (!year) return ''
  const now = seasonIndex(a.state, a.catalog.march!) % 4
  if (year[now]) return ''
  let next = (now + 1) % 4
  while (!year[next] && next !== now) next = (next + 1) % 4
  return 'Ruht bis zum ' + seasons[next]
}
/** Now and over the year, for the detail lines of the panel. */
export function pickings(a: App, b: Building, good: number) {
  const year = vines(a, b.kind)
  if (!year) return ''
  const now = seasonIndex(a.state, a.catalog.march!) % 4
  const list = year.flatMap((n, i) => (n ? [seasons[i] + ' ' + n] : []))
  return (
    '<span>Jetzt je Fuhre <b>' +
    (year[now] ? year[now] + ' ' + goods[good] : 'nichts') +
    '</b></span><span>Im Jahr <b>' +
    list.join(' · ') +
    '</b></span>'
  )
}

/** Tonight's round: what flows and how long the cellar lasts. */
export function tavernNote(a: App) {
  const r = a.state.realm,
    m = a.catalog.march
  if (!r || !m) return ''
  const guests = a.town.residents + a.state.squads.filter(u => u.side === 0 && u.hp > 0 && !engine(u.kind)).length
  const casks = Math.max(1, Math.ceil(guests / m.borough.cups))
  const round = r.borough.round
  if (!round)
    return (
      'Heute bleibt der Hahn trocken. Je Mahlzeit braucht es ' +
      casks +
      ' Fass Bier oder Wein für ' +
      guests +
      ' Gäste.'
    )
  const good = round === 1 ? BEER : WINE
  const left = Math.floor(a.town.stock[good] / casks)
  return (
    'Heute fließt ' +
    (round === 1 ? 'Bier' : 'Wein') +
    ', ' +
    casks +
    ' Fass für ' +
    guests +
    ' Gäste. ' +
    (left ? 'Reicht noch ' + left + (left === 1 ? ' Mahlzeit.' : ' Mahlzeiten.') : 'Das war das letzte Fass.')
  )
}

/** A present for the enemy camp: beer if there is enough, else wine. */
export function toastOffer(a: App) {
  const r = a.state.realm,
    m = a.catalog.march,
    f = r?.feuds.current
  if (!r || !m || !f || f.stage === 'marching' || f.tipsy) return
  const [[beer, pints], [wine, bottles]] = m.feuds.toast
  const stock = a.town.stock
  const known = r.known.some(k => k === 'brewery' || k === 'press') || stock[beer] > 0 || stock[wine] > 0
  if (!known) return
  const useWine = stock[beer] < pints && stock[wine] >= bottles
  const [good, n] = useWine ? [wine, bottles] : [beer, pints]
  const short =
    stock[beer] >= pints || stock[wine] >= bottles
      ? ''
      : 'Es fehlen ' +
        (pints - stock[beer]) +
        ' Fass ' +
        goods[beer] +
        ' oder ' +
        (bottles - stock[wine]) +
        ' Fass ' +
        goods[wine] +
        '.'
  const sober = m.feuds.sober[Math.min(2, a.state.trial)] ?? 75
  return {
    strength: sober,
    act: 'answer:toast:' + (good === wine ? 'wine' : 'beer'),
    title: n + ' Fass ' + goods[good] + ' schicken',
    line:
      'Ein Umtrunk ins Lager. Seine Leute kämpfen danach ' +
      (sober <= 75 ? 'mit drei Vierteln der Kraft.' : 'etwas wackliger.'),
    short,
  }
}
